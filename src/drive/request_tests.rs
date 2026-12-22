#![allow(clippy::unwrap_used)]

use reqwest::Method;

use super::{prelude::*, requests::BASE_URL};
use crate::utils::test_helpers::dummy_google_client;

#[test]
fn list_files_sets_params() {
    let mut client = dummy_google_client();
    let builder = DriveClient::new(&mut client)
        .list_files()
        .query("trashed = false")
        .page_size(10)
        .supports_all_drives(true)
        .fields("files(id,name)");

    assert_eq!(builder.request.url, format!("{BASE_URL}files"));
    assert_eq!(builder.request.method, Method::GET);
    assert_eq!(builder.request.params.get("q").unwrap(), "trashed = false");
    assert_eq!(builder.request.params.get("pageSize").unwrap(), "10");
    assert_eq!(
        builder.request.params.get("supportsAllDrives").unwrap(),
        "true"
    );
    assert_eq!(
        builder.request.params.get("fields").unwrap(),
        "files(id,name)"
    );
}

#[test]
fn required_query_params_are_set() {
    let mut client = dummy_google_client();
    let builder = DriveClient::new(&mut client).export_file("f1", "application/pdf");
    assert_eq!(builder.request.url, format!("{BASE_URL}files/f1/export"));
    assert_eq!(
        builder.request.params.get("mimeType").unwrap(),
        "application/pdf"
    );

    let mut client = dummy_google_client();
    let builder = DriveClient::new(&mut client).list_changes("page");
    assert_eq!(builder.request.params.get("pageToken").unwrap(), "page");
}

#[test]
fn nested_resources_build_paths() {
    let mut client = dummy_google_client();
    let builder = DriveClient::new(&mut client).delete_reply("f1", "c1", "r1");
    assert_eq!(builder.request.method, Method::DELETE);
    assert_eq!(
        builder.request.url,
        format!("{BASE_URL}files/f1/comments/c1/replies/r1")
    );
}

#[test]
fn update_file_uses_patch_with_body() {
    let mut client = dummy_google_client();
    let file = File {
        name: Some("renamed.txt".into()),
        ..Default::default()
    };
    let builder = DriveClient::new(&mut client)
        .update_file("f1", file)
        .add_parents("p1");

    assert_eq!(builder.request.method, Method::PATCH);
    assert_eq!(builder.request.params.get("addParents").unwrap(), "p1");
    assert_eq!(
        serde_json::to_value(builder.body.as_ref().unwrap()).unwrap(),
        serde_json::json!({"name": "renamed.txt"})
    );
}

#[test]
fn file_deserializes_int64_strings_and_dates() {
    let file: File = serde_json::from_str(
        r#"{"id":"f1","size":"1024","createdTime":"2024-01-02T03:04:05.000Z","capabilities":{"canEdit":true}}"#,
    )
    .unwrap();
    assert_eq!(file.size, Some(1024));
    assert_eq!(
        file.created_time.unwrap().to_rfc3339(),
        "2024-01-02T03:04:05+00:00"
    );
    assert_eq!(file.capabilities.unwrap().can_edit, Some(true));
}

#[tokio::test]
async fn upload_sends_multipart_request() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/files")
        .match_query(mockito::Matcher::UrlEncoded(
            "uploadType".into(),
            "multipart".into(),
        ))
        .match_header(
            "content-type",
            mockito::Matcher::Regex("^multipart/related".into()),
        )
        .match_body(mockito::Matcher::Regex(r#"\{"name":"a.txt"\}"#.into()))
        .with_status(200)
        .with_body(r#"{"id":"new"}"#)
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut builder = DriveClient::new(&mut client).create_file(File {
        name: Some("a.txt".into()),
        ..Default::default()
    });
    builder.request.url = format!("{}/files", server.url());
    let res = builder.upload(b"hello", "text/plain").await.unwrap();

    mock.assert_async().await;
    assert_eq!(res.result.id.as_deref(), Some("new"));
}

#[tokio::test]
async fn download_sets_alt_media() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/files/f1")
        .match_query(mockito::Matcher::UrlEncoded("alt".into(), "media".into()))
        .with_status(200)
        .with_body("content")
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut builder = DriveClient::new(&mut client).get_file("f1");
    builder.request.url = format!("{}/files/f1", server.url());
    let res = builder.download().await.unwrap();

    mock.assert_async().await;
    assert_eq!(res.result, b"content");
}
