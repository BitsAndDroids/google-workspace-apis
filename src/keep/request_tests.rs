#![allow(clippy::unwrap_used)]

use reqwest::Method;

use super::{prelude::*, requests::BASE_URL};
use crate::utils::test_helpers::dummy_google_client;

#[test]
fn create_note_serializes_body() {
    let client = dummy_google_client();
    let note = Note {
        title: Some("Groceries".into()),
        body: Some(Section {
            list: Some(ListContent {
                list_items: Some(vec![ListItem {
                    text: Some(TextContent {
                        text: Some("Milk".into()),
                    }),
                    checked: Some(false),
                    ..Default::default()
                }]),
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    let builder = KeepClient::new(&client).create_note(note);

    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(builder.request.url, format!("{BASE_URL}v1/notes"));
    assert_eq!(
        serde_json::to_value(builder.body.as_ref().unwrap()).unwrap(),
        serde_json::json!({
            "title": "Groceries",
            "body": {"list": {"listItems": [{"text": {"text": "Milk"}, "checked": false}]}}
        })
    );
}

#[test]
fn list_notes_sets_params() {
    let client = dummy_google_client();
    let builder = KeepClient::new(&client)
        .list_notes()
        .filter("trashed=true")
        .page_size(5)
        .page_token("tok");

    assert_eq!(builder.request.url, format!("{BASE_URL}v1/notes"));
    assert_eq!(
        builder.request.params.get("filter").unwrap(),
        "trashed=true"
    );
    assert_eq!(builder.request.params.get("pageSize").unwrap(), "5");
    assert_eq!(builder.request.params.get("pageToken").unwrap(), "tok");
}

#[test]
fn resource_names_are_used_as_paths() {
    let client = dummy_google_client();
    let builder = KeepClient::new(&client)
        .get_attachment("notes/n1/attachments/a1")
        .mime_type("image/png");
    assert_eq!(
        builder.request.url,
        format!("{BASE_URL}v1/notes/n1/attachments/a1")
    );
    assert_eq!(builder.request.params.get("mimeType").unwrap(), "image/png");

    let client = dummy_google_client();
    let builder = KeepClient::new(&client).batch_delete_permissions(
        "notes/n1",
        BatchDeletePermissionsRequest {
            names: Some(vec!["notes/n1/permissions/p1".into()]),
        },
    );
    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(
        builder.request.url,
        format!("{BASE_URL}v1/notes/n1/permissions:batchDelete")
    );
}

#[test]
fn resource_names_keep_slashes_but_encode_other_characters() {
    let client = dummy_google_client();
    let builder = KeepClient::new(&client).get_note("notes/a b?c");
    assert_eq!(builder.request.url, format!("{BASE_URL}v1/notes/a%20b%3Fc"));
}
