//! Gmail example using Axum.
//!
//! Run with `cargo run --example axum_gmail_example --features gmail`, then authorize at
//! <http://localhost:8080/api/v1/google/auth>. See `examples/common/mod.rs` for the setup.
//!
//! Routes (all under `/api/v1/google`):
//! - `GET  /gmail/profile`                                  mailbox profile
//! - `GET  /gmail/messages?q=is:unread&page_token=...`      list or search messages
//! - `GET  /gmail/messages/{id}`                            message metadata (From, To, Subject)
//! - `POST /gmail/messages/send`                            send an email (JSON body)
//! - `POST /gmail/messages/{id}/read`                       mark a message as read
//! - `POST /gmail/messages/{id}/trash`                      move a message to the trash
//! - `GET  /gmail/messages/{id}/attachments/{attachment_id}` download an attachment
//! - `GET  /gmail/drafts`                                   list drafts
//! - `POST /gmail/drafts`                                   create a draft (JSON body)
//! - `POST /gmail/drafts/{id}/send`                         send an existing draft
//! - `GET  /gmail/labels`                                   list labels
//! - `POST /gmail/labels?name=...`                          create a label
//! - `GET  /gmail/threads?q=...`                            list threads
//! - `GET  /gmail/history?start_history_id=...`             changes since a history id
mod common;

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use common::{AppError, AppResult, AppState};
use google_workspace_apis::{auth::scopes::Scope, gmail::prelude::*};
use serde::Deserialize;

/// All requests in this example act on the authorized user's own mailbox.
const ME: &str = "me";

#[tokio::main]
async fn main() {
    let routes = Router::new()
        .route("/gmail/profile", get(profile))
        .route("/gmail/messages", get(list_messages))
        .route("/gmail/messages/send", post(send_message))
        .route("/gmail/messages/{id}", get(get_message))
        .route("/gmail/messages/{id}/read", post(mark_as_read))
        .route("/gmail/messages/{id}/trash", post(trash_message))
        .route(
            "/gmail/messages/{id}/attachments/{attachment_id}",
            get(download_attachment),
        )
        .route("/gmail/drafts", get(list_drafts).post(create_draft))
        .route("/gmail/drafts/{id}/send", post(send_draft))
        .route("/gmail/labels", get(list_labels).post(create_label))
        .route("/gmail/threads", get(list_threads))
        .route("/gmail/history", get(list_history));
    // MailModify covers reading, sending, drafts, labels and trashing.
    // Permanently deleting messages requires Scope::Mail.
    common::serve(routes, || vec![Scope::MailModify]).await;
}

async fn profile(State(state): State<AppState>) -> AppResult<Json<Profile>> {
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .get_profile(ME)
        .request()
        .await?;
    Ok(Json(res.result))
}

#[derive(Deserialize)]
struct SearchParams {
    /// Gmail search syntax, for example `from:someone@example.com is:unread`.
    q: Option<String>,
    page_token: Option<String>,
}

async fn list_messages(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> AppResult<Json<MessageList>> {
    let mut client = state.client().await?;
    let mut builder = GmailClient::new(&mut client).get_emails(ME).max_results(20);
    if let Some(q) = &params.q {
        builder = builder.query(q);
    }
    if let Some(token) = &params.page_token {
        builder = builder.page_token(token);
    }
    Ok(Json(builder.request().await?.result))
}

async fn get_message(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<HashMap<String, String>>> {
    let mut client = state.client().await?;
    let message = GmailClient::new(&mut client)
        .get_email(ME, &id)
        .format(MessageFormat::Metadata)
        .metadata_headers("From")
        .metadata_headers("To")
        .metadata_headers("Subject")
        .request()
        .await?
        .result;

    let mut summary: HashMap<String, String> = message
        .payload
        .map(|payload| {
            payload
                .headers
                .into_iter()
                .map(|header| (header.name, header.value))
                .collect()
        })
        .unwrap_or_default();
    summary.insert("Snippet".into(), message.snippet);
    Ok(Json(summary))
}

/// JSON body used to send an email or create a draft.
#[derive(Deserialize)]
struct Compose {
    to: String,
    subject: String,
    body: String,
}

impl Compose {
    fn into_message(self, from: String) -> MessageInput {
        MessageInput {
            from,
            to: self.to,
            subject: self.subject,
            body: self.body,
            // Add files with EmailAttachment::new(filename, content_type, data)
            attachments: Vec::new(),
        }
    }
}

/// Looks up the authorized user's address to use as the sender.
async fn sender(
    client: &mut google_workspace_apis::auth::client::GoogleClient,
) -> AppResult<String> {
    let profile = GmailClient::new(client)
        .get_profile(ME)
        .request()
        .await?
        .result;
    Ok(profile.email_address.unwrap_or_default())
}

async fn send_message(
    State(state): State<AppState>,
    Json(input): Json<Compose>,
) -> AppResult<Json<Message>> {
    let mut client = state.client().await?;
    let from = sender(&mut client).await?;
    let res = GmailClient::new(&mut client)
        .create_and_send_email(ME, input.into_message(from))
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn mark_as_read(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Message>> {
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .modify_email(
            ME,
            &id,
            ModifyMessageRequest {
                remove_label_ids: vec!["UNREAD".into()],
                ..Default::default()
            },
        )
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn trash_message(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Message>> {
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .trash_email(ME, &id)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn download_attachment(
    State(state): State<AppState>,
    Path((id, attachment_id)): Path<(String, String)>,
) -> AppResult<Vec<u8>> {
    let mut client = state.client().await?;
    let body = GmailClient::new(&mut client)
        .get_attachment(ME, &id, &attachment_id)
        .request()
        .await?
        .result;
    body.decode_data()
        .map_err(|e| AppError::BadRequest(format!("Invalid attachment data: {e}")))
}

async fn list_drafts(State(state): State<AppState>) -> AppResult<Json<DraftList>> {
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .list_drafts(ME)
        .max_results(20)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn create_draft(
    State(state): State<AppState>,
    Json(input): Json<Compose>,
) -> AppResult<Json<Draft>> {
    let mut client = state.client().await?;
    let from = sender(&mut client).await?;
    let res = GmailClient::new(&mut client)
        .create_draft(ME, input.into_message(from))
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn send_draft(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Message>> {
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .send_draft_by_id(ME, &id)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn list_labels(State(state): State<AppState>) -> AppResult<Json<ListLabelsResponse>> {
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .list_labels(ME)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn create_label(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Label>> {
    let name = params
        .get("name")
        .ok_or_else(|| AppError::BadRequest("Missing name".into()))?;
    let mut client = state.client().await?;
    let res = GmailClient::new(&mut client)
        .create_label(
            ME,
            Label {
                name: Some(name.clone()),
                ..Default::default()
            },
        )
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn list_threads(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> AppResult<Json<ListThreadsResponse>> {
    let mut client = state.client().await?;
    let mut builder = GmailClient::new(&mut client)
        .list_threads(ME)
        .max_results(20);
    if let Some(q) = &params.q {
        builder = builder.query(q);
    }
    if let Some(token) = &params.page_token {
        builder = builder.page_token(token);
    }
    Ok(Json(builder.request().await?.result))
}

/// Returns changes since `start_history_id`. Without it, the current history id from the
/// profile is used, so only changes made after this request are returned on the next call.
async fn list_history(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<ListHistoryResponse>> {
    let mut client = state.client().await?;
    let start = match params.get("start_history_id") {
        Some(id) => id.clone(),
        None => GmailClient::new(&mut client)
            .get_profile(ME)
            .request()
            .await?
            .result
            .history_id
            .map(|id| id.to_string())
            .ok_or_else(|| AppError::BadRequest("Profile has no history id".into()))?,
    };
    let res = GmailClient::new(&mut client)
        .list_history(ME, &start)
        .history_types(HistoryType::MessageAdded)
        .history_types(HistoryType::LabelAdded)
        .request()
        .await?;
    Ok(Json(res.result))
}
