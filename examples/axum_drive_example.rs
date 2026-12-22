//! Google Drive example using Axum.
//!
//! Run with `cargo run --example axum_drive_example --features drive`, then authorize at
//! <http://localhost:8080/api/v1/google/auth>. See `examples/common/mod.rs` for the setup.
//!
//! Routes (all under `/api/v1/google`):
//! - `GET    /drive/about`                         storage quota and user info
//! - `GET    /drive/files?q=...&page_token=...`    list/search files
//! - `GET    /drive/files/{id}`                    file metadata
//! - `GET    /drive/files/{id}/download`           download file content
//! - `GET    /drive/files/{id}/export?mime_type=`  export a Google Doc/Sheet/Slide (default PDF)
//! - `POST   /drive/files?name=...&parent=...`     upload the request body as a new file
//! - `POST   /drive/folders?name=...`              create a folder
//! - `PATCH  /drive/files/{id}?name=...`           rename a file
//! - `POST   /drive/files/{id}/trash`              move a file to the trash
//! - `DELETE /drive/files/{id}`                    permanently delete a file
//! - `POST   /drive/files/{id}/share?email=...`    share a file as reader
//! - `GET    /drive/changes?page_token=...`        list changes since a page token
mod common;

use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::{header, HeaderMap},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use common::{AppError, AppResult, AppState};
use google_workspace_apis::{auth::scopes::Scope, drive::prelude::*};
use serde::Deserialize;

const FILE_FIELDS: &str = "id,name,mimeType,size,modifiedTime,parents,webViewLink,trashed";

#[tokio::main]
async fn main() {
    let routes = Router::new()
        .route("/drive/about", get(about))
        .route("/drive/files", get(list_files).post(upload_file))
        .route(
            "/drive/files/{id}",
            get(get_file).patch(rename_file).delete(delete_file),
        )
        .route("/drive/files/{id}/download", get(download_file))
        .route("/drive/files/{id}/export", get(export_file))
        .route("/drive/files/{id}/trash", post(trash_file))
        .route("/drive/files/{id}/share", post(share_file))
        .route("/drive/folders", post(create_folder))
        .route("/drive/changes", get(list_changes));
    common::serve(routes, || vec![Scope::Drive]).await;
}

async fn about(State(state): State<AppState>) -> AppResult<Json<About>> {
    let mut client = state.client().await?;
    let res = DriveClient::new(&mut client)
        .get_about()
        // about.get requires a field selector
        .fields("user,storageQuota")
        .request()
        .await?;
    Ok(Json(res.result))
}

#[derive(Deserialize)]
struct ListParams {
    q: Option<String>,
    page_token: Option<String>,
}

async fn list_files(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> AppResult<Json<FileList>> {
    let mut client = state.client().await?;
    let mut builder = DriveClient::new(&mut client)
        .list_files()
        .page_size(25)
        .order_by("modifiedTime desc")
        .fields(&format!("nextPageToken,files({FILE_FIELDS})"));
    // Drive search syntax, e.g. "name contains 'report' and trashed = false"
    if let Some(q) = &params.q {
        builder = builder.query(q);
    }
    if let Some(token) = &params.page_token {
        builder = builder.page_token(token);
    }
    Ok(Json(builder.request().await?.result))
}

async fn get_file(State(state): State<AppState>, Path(id): Path<String>) -> AppResult<Json<File>> {
    let mut client = state.client().await?;
    let res = DriveClient::new(&mut client)
        .get_file(&id)
        .fields(FILE_FIELDS)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn download_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<impl IntoResponse> {
    let mut client = state.client().await?;
    // Only works for binary files; use the export route for Google Docs files.
    let res = DriveClient::new(&mut client)
        .get_file(&id)
        .download()
        .await?;
    Ok((
        [(header::CONTENT_TYPE, "application/octet-stream")],
        res.result,
    ))
}

async fn export_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<impl IntoResponse> {
    let mime_type = params
        .get("mime_type")
        .cloned()
        .unwrap_or_else(|| "application/pdf".to_string());
    let mut client = state.client().await?;
    let res = DriveClient::new(&mut client)
        .export_file(&id, &mime_type)
        .request()
        .await?;
    Ok(([(header::CONTENT_TYPE, mime_type)], res.result))
}

#[derive(Deserialize)]
struct UploadParams {
    name: String,
    parent: Option<String>,
}

async fn upload_file(
    State(state): State<AppState>,
    Query(params): Query<UploadParams>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<Json<File>> {
    let mime_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let metadata = File {
        name: Some(params.name),
        parents: params.parent.map(|p| vec![p]),
        ..Default::default()
    };
    let mut client = state.client().await?;
    let res = DriveClient::new(&mut client)
        .create_file(metadata)
        .fields(FILE_FIELDS)
        .upload(&body, &mime_type)
        .await?;
    Ok(Json(res.result))
}

async fn create_folder(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<File>> {
    let name = params
        .get("name")
        .ok_or_else(|| AppError::BadRequest("Missing name".into()))?;
    let folder = File {
        name: Some(name.clone()),
        mime_type: Some("application/vnd.google-apps.folder".into()),
        ..Default::default()
    };
    let mut client = state.client().await?;
    // Metadata-only create, no content upload needed for folders.
    let res = DriveClient::new(&mut client)
        .create_file(folder)
        .fields(FILE_FIELDS)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn rename_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<File>> {
    let name = params
        .get("name")
        .ok_or_else(|| AppError::BadRequest("Missing name".into()))?;
    let mut client = state.client().await?;
    // update_file is a PATCH: only the fields that are set are changed.
    let res = DriveClient::new(&mut client)
        .update_file(
            &id,
            File {
                name: Some(name.clone()),
                ..Default::default()
            },
        )
        .fields(FILE_FIELDS)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn trash_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<File>> {
    let mut client = state.client().await?;
    let res = DriveClient::new(&mut client)
        .update_file(
            &id,
            File {
                trashed: Some(true),
                ..Default::default()
            },
        )
        .fields(FILE_FIELDS)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn delete_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<&'static str> {
    let mut client = state.client().await?;
    DriveClient::new(&mut client)
        .delete_file(&id)
        .request()
        .await?;
    Ok("Deleted")
}

async fn share_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Permission>> {
    let email = params
        .get("email")
        .ok_or_else(|| AppError::BadRequest("Missing email".into()))?;
    let permission = Permission {
        r#type: Some("user".into()),
        role: Some("reader".into()),
        email_address: Some(email.clone()),
        ..Default::default()
    };
    let mut client = state.client().await?;
    let res = DriveClient::new(&mut client)
        .create_permission(&id, permission)
        .send_notification_email(true)
        .email_message("Shared with google-workspace-apis")
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn list_changes(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<serde_json::Value>> {
    let mut client = state.client().await?;
    // Without a token, return the start token. Save it and use it later to see what changed since.
    let Some(token) = params.get("page_token") else {
        let res = DriveClient::new(&mut client)
            .get_changes_start_page_token()
            .request()
            .await?;
        return Ok(Json(serde_json::json!({
            "start_page_token": res.result.start_page_token,
            "hint": "Call this route again later with ?page_token=<start_page_token>",
        })));
    };
    let res = DriveClient::new(&mut client)
        .list_changes(token)
        .fields("nextPageToken,newStartPageToken,changes(fileId,removed,time,file(name,mimeType))")
        .request()
        .await?;
    Ok(Json(serde_json::to_value(res.result).unwrap()))
}
