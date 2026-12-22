#![allow(clippy::unwrap_used)]

use reqwest::Method;

use super::{prelude::*, requests::GmailClient};
use crate::utils::test_helpers::dummy_google_client;

const BASE: &str = "https://gmail.googleapis.com/gmail/v1/users";

#[test]
fn list_emails_sets_filters_and_repeated_labels() {
    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client)
        .get_emails("me")
        .query("is:unread")
        .max_results(5)
        .page_token("tok")
        .include_spam_trash(true)
        .label_ids("INBOX")
        .label_ids("STARRED");

    assert_eq!(builder.request.url, format!("{BASE}/me/messages"));
    assert_eq!(builder.request.method, Method::GET);
    assert_eq!(builder.request.params.get("q").unwrap(), "is:unread");
    assert_eq!(builder.request.params.get("maxResults").unwrap(), "5");
    assert_eq!(builder.request.params.get("pageToken").unwrap(), "tok");
    assert_eq!(
        builder.request.params.get("includeSpamTrash").unwrap(),
        "true"
    );
    assert_eq!(
        builder.request.repeated_params,
        vec![
            ("labelIds".to_string(), "INBOX".to_string()),
            ("labelIds".to_string(), "STARRED".to_string())
        ]
    );
}

#[test]
fn get_email_sets_format_and_metadata_headers() {
    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client)
        .get_email("me", "m1")
        .format(MessageFormat::Metadata)
        .metadata_headers("Subject");

    assert_eq!(builder.request.url, format!("{BASE}/me/messages/m1"));
    assert_eq!(builder.request.params.get("format").unwrap(), "metadata");
    assert_eq!(
        builder.request.repeated_params,
        vec![("metadataHeaders".to_string(), "Subject".to_string())]
    );
}

#[test]
fn trash_and_untrash_use_post() {
    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client).trash_email("me", "m1");
    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(builder.request.url, format!("{BASE}/me/messages/m1/trash"));

    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client).untrash_thread("me", "t1");
    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(builder.request.url, format!("{BASE}/me/threads/t1/untrash"));
}

#[test]
fn send_message_body_is_not_wrapped() {
    let mut client = dummy_google_client();
    let mut message = MessageBody::new("cmF3");
    message.thread_id = Some("t1".into());
    let builder = GmailClient::new(&mut client).send_email_message("me", message);

    assert_eq!(builder.request.url, format!("{BASE}/me/messages/send"));
    assert_eq!(
        serde_json::to_value(builder.body.as_ref().unwrap()).unwrap(),
        serde_json::json!({"raw": "cmF3", "threadId": "t1"})
    );
}

#[test]
fn drafts_use_message_wrapper_and_send_endpoint() {
    let mut client = dummy_google_client();
    let builder =
        GmailClient::new(&mut client).update_draft_message("me", "d1", MessageBody::new("cmF3"));
    assert_eq!(builder.request.method, Method::PUT);
    assert_eq!(builder.request.url, format!("{BASE}/me/drafts/d1"));
    assert_eq!(
        serde_json::to_value(builder.body.as_ref().unwrap()).unwrap(),
        serde_json::json!({"id": "d1", "message": {"raw": "cmF3"}})
    );

    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client).send_draft_by_id("me", "d1");
    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(builder.request.url, format!("{BASE}/me/drafts/send"));
    assert_eq!(builder.body.unwrap(), serde_json::json!({"id": "d1"}));
}

#[test]
fn list_history_sets_required_and_repeated_params() {
    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client)
        .list_history("me", "123")
        .history_types(HistoryType::MessageAdded)
        .history_types(HistoryType::LabelRemoved)
        .label_id("INBOX");

    assert_eq!(builder.request.url, format!("{BASE}/me/history"));
    assert_eq!(builder.request.params.get("startHistoryId").unwrap(), "123");
    assert_eq!(builder.request.params.get("labelId").unwrap(), "INBOX");
    assert_eq!(
        builder.request.repeated_params,
        vec![
            ("historyTypes".to_string(), "messageAdded".to_string()),
            ("historyTypes".to_string(), "labelRemoved".to_string())
        ]
    );
}

#[test]
fn import_email_sets_options() {
    let mut client = dummy_google_client();
    let builder = GmailClient::new(&mut client)
        .import_email("me", MessageBody::new("cmF3"))
        .internal_date_source(InternalDateSource::DateHeader)
        .never_mark_spam(true);

    assert_eq!(builder.request.url, format!("{BASE}/me/messages/import"));
    assert_eq!(
        builder.request.params.get("internalDateSource").unwrap(),
        "dateHeader"
    );
    assert_eq!(builder.request.params.get("neverMarkSpam").unwrap(), "true");
}

#[test]
fn decode_attachment_data() {
    let body = MessagePartBody {
        data: "aGVsbG8gd29ybGQ".into(),
        ..Default::default()
    };
    assert_eq!(body.decode_data().unwrap(), b"hello world");
    let padded = MessagePartBody {
        data: "aGk=".into(),
        ..Default::default()
    };
    assert_eq!(padded.decode_data().unwrap(), b"hi");
}

#[test]
fn deserializes_thread_and_label() {
    let thread: Thread = serde_json::from_str(
        r#"{"id":"t1","historyId":"99","messages":[{"id":"m1","threadId":"t1"}]}"#,
    )
    .unwrap();
    assert_eq!(thread.history_id, Some(99));
    assert_eq!(thread.messages.unwrap()[0].id, "m1");

    let label: Label = serde_json::from_str(
        r##"{"id":"L1","name":"Work","type":"user","messagesTotal":3,"color":{"textColor":"#000000"}}"##,
    )
    .unwrap();
    assert_eq!(label.r#type.as_deref(), Some("user"));
    assert_eq!(label.messages_total, Some(3));
    assert_eq!(label.color.unwrap().text_color.as_deref(), Some("#000000"));
}
