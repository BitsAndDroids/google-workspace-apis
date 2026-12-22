//! Google Keep example using Axum.
//!
//! The Keep API is only available for Google Workspace (enterprise) accounts and must be enabled
//! in the Google Cloud console.
//!
//! Run with `cargo run --example axum_keep_example --features keep`, then authorize at
//! <http://localhost:8080/api/v1/google/auth>. See `examples/common/mod.rs` for the setup.
//!
//! Routes (all under `/api/v1/google`):
//! - `GET    /keep/notes?trashed=true&page_token=...`  list notes
//! - `POST   /keep/notes`                              create a text note or checklist (JSON body)
//! - `GET    /keep/notes/{id}`                         get a note
//! - `DELETE /keep/notes/{id}`                         delete a note
//! - `POST   /keep/notes/{id}/share?email=...`         give a user write access
//! - `DELETE /keep/notes/{id}/share/{permission_id}`   remove a permission
//! - `GET    /keep/notes/{id}/attachments/{attachment_id}?mime_type=image/png`
//!   download an attachment
mod common;

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::header,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use common::{AppError, AppResult, AppState};
use google_workspace_apis::{auth::scopes::Scope, keep::prelude::*};
use serde::Deserialize;

#[tokio::main]
async fn main() {
    let routes = Router::new()
        .route("/keep/notes", get(list_notes).post(create_note))
        .route("/keep/notes/{id}", get(get_note).delete(delete_note))
        .route("/keep/notes/{id}/share", post(share_note))
        .route(
            "/keep/notes/{id}/share/{permission_id}",
            delete(unshare_note),
        )
        .route(
            "/keep/notes/{id}/attachments/{attachment_id}",
            get(download_attachment),
        );
    common::serve(routes, || vec![Scope::Keep]).await;
}

/// Keep resource names have the form `notes/{id}`.
fn note_name(id: &str) -> String {
    format!("notes/{id}")
}

#[derive(Deserialize)]
struct ListParams {
    trashed: Option<bool>,
    page_token: Option<String>,
}

async fn list_notes(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> AppResult<Json<ListNotesResponse>> {
    let mut client = state.client().await?;
    let mut builder = KeepClient::new(&mut client).list_notes().page_size(20);
    // Filters use AIP-160 syntax; without a filter, only notes that aren't trashed are returned.
    if params.trashed.unwrap_or(false) {
        builder = builder.filter("trashed = true");
    }
    if let Some(token) = &params.page_token {
        builder = builder.page_token(token);
    }
    Ok(Json(builder.request().await?.result))
}

/// Request body for creating a note. Provide either `text` or `items` (a checklist).
#[derive(Deserialize)]
struct NewNote {
    title: String,
    text: Option<String>,
    items: Option<Vec<String>>,
}

async fn create_note(
    State(state): State<AppState>,
    Json(input): Json<NewNote>,
) -> AppResult<Json<Note>> {
    let body = match (input.text, input.items) {
        (Some(text), None) => Section {
            text: Some(TextContent { text: Some(text) }),
            ..Default::default()
        },
        (None, Some(items)) => Section {
            list: Some(ListContent {
                list_items: Some(
                    items
                        .into_iter()
                        .map(|item| ListItem {
                            text: Some(TextContent { text: Some(item) }),
                            checked: Some(false),
                            ..Default::default()
                        })
                        .collect(),
                ),
            }),
            ..Default::default()
        },
        _ => return Err(AppError::BadRequest("Provide either text or items".into())),
    };
    let note = Note {
        title: Some(input.title),
        body: Some(body),
        ..Default::default()
    };
    let mut client = state.client().await?;
    let res = KeepClient::new(&mut client)
        .create_note(note)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn get_note(State(state): State<AppState>, Path(id): Path<String>) -> AppResult<Json<Note>> {
    let mut client = state.client().await?;
    let res = KeepClient::new(&mut client)
        .get_note(&note_name(&id))
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn delete_note(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<&'static str> {
    let mut client = state.client().await?;
    KeepClient::new(&mut client)
        .delete_note(&note_name(&id))
        .request()
        .await?;
    Ok("Deleted")
}

async fn share_note(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<BatchCreatePermissionsResponse>> {
    let email = params
        .get("email")
        .ok_or_else(|| AppError::BadRequest("Missing email".into()))?;
    let parent = note_name(&id);
    let request = BatchCreatePermissionsRequest {
        requests: Some(vec![CreatePermissionRequest {
            parent: Some(parent.clone()),
            permission: Some(Permission {
                email: Some(email.clone()),
                // WRITER is the only role that can be granted
                role: Some("WRITER".into()),
                ..Default::default()
            }),
        }]),
    };
    let mut client = state.client().await?;
    let res = KeepClient::new(&mut client)
        .batch_create_permissions(&parent, request)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn unshare_note(
    State(state): State<AppState>,
    Path((id, permission_id)): Path<(String, String)>,
) -> AppResult<&'static str> {
    let parent = note_name(&id);
    let request = BatchDeletePermissionsRequest {
        names: Some(vec![format!("{parent}/permissions/{permission_id}")]),
    };
    let mut client = state.client().await?;
    KeepClient::new(&mut client)
        .batch_delete_permissions(&parent, request)
        .request()
        .await?;
    Ok("Permission removed")
}

async fn download_attachment(
    State(state): State<AppState>,
    Path((id, attachment_id)): Path<(String, String)>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<impl IntoResponse> {
    // Must be one of the MIME types listed in the attachment's `mime_type` field.
    let mime_type = params
        .get("mime_type")
        .ok_or_else(|| AppError::BadRequest("Missing mime_type".into()))?
        .clone();
    let mut client = state.client().await?;
    let res = KeepClient::new(&mut client)
        .get_attachment(&format!("{}/attachments/{attachment_id}", note_name(&id)))
        .mime_type(&mime_type)
        .download()
        .await?;
    Ok(([(header::CONTENT_TYPE, mime_type)], res.result))
}
