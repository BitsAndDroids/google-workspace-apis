#![allow(clippy::unwrap_used)]

use reqwest::{Method, StatusCode};
use serde::Deserialize;

use super::{
    request::{ApiError, Request},
    test_helpers::dummy_google_client,
};

#[derive(Deserialize, Debug, PartialEq)]
struct Item {
    id: String,
}

#[tokio::test]
async fn execute_deserializes_success_and_sends_query() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/items")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("q".into(), "a b".into()),
            mockito::Matcher::Regex("labelIds=A&labelIds=B".into()),
        ]))
        .with_status(200)
        .with_body(r#"{"id":"42"}"#)
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut req = Request::new(&mut client);
    req.url = format!("{}/items", server.url());
    req.set_param("q", "a b");
    req.add_repeated_param("labelIds", "A");
    req.add_repeated_param("labelIds", "B");

    let res = req.execute::<Item>().await.unwrap();
    mock.assert_async().await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.result, Item { id: "42".into() });
}

#[tokio::test]
async fn execute_returns_http_error_with_body() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("GET", "/missing")
        .with_status(404)
        .with_body("not found")
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut req = Request::new(&mut client);
    req.url = format!("{}/missing", server.url());

    match req.execute::<Item>().await {
        Err(ApiError::HttpError { status, body }) => {
            assert_eq!(status, StatusCode::NOT_FOUND);
            assert_eq!(body, "not found");
        }
        other => panic!("unexpected result: {other:?}"),
    }
}

#[tokio::test]
async fn execute_handles_empty_body_and_bodyless_post() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/clear")
        .match_header("content-length", "0")
        .with_status(204)
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut req = Request::new(&mut client);
    req.url = format!("{}/clear", server.url());
    req.method = Method::POST;

    let res = req.execute::<()>().await.unwrap();
    mock.assert_async().await;
    assert_eq!(res.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn multipart_body_is_sent_with_boundary() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/upload")
        .match_header(
            "content-type",
            mockito::Matcher::Regex("^multipart/related; boundary=".into()),
        )
        .match_body(mockito::Matcher::AllOf(vec![
            mockito::Matcher::Regex(r#"\{"name":"a.txt"\}"#.into()),
            mockito::Matcher::Regex("Content-Type: text/plain\r\n\r\nhello\r\n--".into()),
        ]))
        .with_status(200)
        .with_body(r#"{"id":"file"}"#)
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut req = Request::new(&mut client);
    req.url = format!("{}/upload", server.url());
    req.method = Method::POST;
    req.set_multipart_body(
        &serde_json::json!({"name": "a.txt"}),
        b"hello",
        "text/plain",
    )
    .unwrap();

    let res = req.execute::<Item>().await.unwrap();
    mock.assert_async().await;
    assert_eq!(res.result.id, "file");
}

#[tokio::test]
async fn execute_bytes_returns_raw_content() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("GET", "/media")
        .with_status(200)
        .with_body([0u8, 159, 146, 150])
        .create_async()
        .await;

    let mut client = dummy_google_client();
    let mut req = Request::new(&mut client);
    req.url = format!("{}/media", server.url());

    let res = req.execute_bytes().await.unwrap();
    assert_eq!(res.result, vec![0u8, 159, 146, 150]);
}

#[test]
fn int64_fields_accept_strings_and_numbers() {
    #[derive(Deserialize, serde::Serialize)]
    struct S {
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize",
            serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"
        )]
        v: Option<i64>,
    }
    assert_eq!(
        serde_json::from_str::<S>(r#"{"v":"123"}"#).unwrap().v,
        Some(123)
    );
    assert_eq!(serde_json::from_str::<S>(r#"{"v":7}"#).unwrap().v, Some(7));
    assert_eq!(serde_json::from_str::<S>(r#"{}"#).unwrap().v, None);
    assert_eq!(
        serde_json::to_string(&S { v: Some(5) }).unwrap(),
        r#"{"v":"5"}"#
    );
}
