#![allow(clippy::unwrap_used)]

use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};

use reqwest::{Method, StatusCode};
use serde::Deserialize;

use super::{
    request::{ApiError, Paginated, Request},
    retry::RetryPolicy,
    test_helpers::{dummy_credentials, dummy_google_client},
};
use crate::auth::client::{ClientTokenData, GoogleClient};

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

    let client = dummy_google_client();
    let mut req = Request::new(&client);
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

    let client = dummy_google_client();
    let mut req = Request::new(&client);
    req.url = format!("{}/missing", server.url());

    match req.execute::<Item>().await {
        Err(ApiError::HttpError { status, body, .. }) => {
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

    let client = dummy_google_client();
    let mut req = Request::new(&client);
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

    let client = dummy_google_client();
    let mut req = Request::new(&client);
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

    let client = dummy_google_client();
    let mut req = Request::new(&client);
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

fn fast_retries(n: u32) -> RetryPolicy {
    RetryPolicy::new(n).with_backoff(Duration::from_millis(1), Duration::from_millis(5))
}

fn client_with(policy: RetryPolicy) -> GoogleClient {
    GoogleClient::builder(dummy_credentials())
        .access_token(ClientTokenData {
            access_token: "old".into(),
            refresh_token: "rtok".into(),
            expires_on: chrono::Utc::now() + chrono::Duration::hours(1),
        })
        .auto_refresh(false)
        .retry_policy(policy)
        .build()
}

#[test]
fn google_error_body_is_parsed() {
    let body = r#"{"error":{"code":403,"message":"Quota exceeded","errors":[{"reason":"rateLimitExceeded"}]}}"#;
    let err = ApiError::from_response(StatusCode::FORBIDDEN, body.into());
    assert_eq!(err.to_string(), "HTTP 403 Forbidden: Quota exceeded");
    assert_eq!(err.reason(), Some("rateLimitExceeded"));
    assert!(err.is_forbidden());
    assert!(err.is_rate_limited());
    assert!(err.should_retry(&Method::POST));

    let err = ApiError::from_response(
        StatusCode::BAD_REQUEST,
        r#"{"error":"invalid_grant","error_description":"Token has been revoked."}"#.into(),
    );
    assert_eq!(err.reason(), Some("invalid_grant"));
    assert_eq!(
        err.to_string(),
        "HTTP 400 Bad Request: Token has been revoked."
    );

    let err = ApiError::from_response(StatusCode::NOT_FOUND, String::new());
    assert!(err.is_not_found());
    assert!(!err.is_rate_limited());
    assert!(!err.should_retry(&Method::GET));
}

#[tokio::test]
async fn idempotent_requests_are_retried_on_server_errors() {
    let mut server = mockito::Server::new_async().await;
    let failing = server
        .mock("GET", "/flaky")
        .with_status(503)
        .expect(1)
        .create_async()
        .await;
    let ok = server
        .mock("GET", "/flaky")
        .with_status(200)
        .with_body(r#"{"id":"1"}"#)
        .expect(1)
        .create_async()
        .await;

    let client = client_with(fast_retries(2));
    let mut req = Request::new(&client);
    req.url = format!("{}/flaky", server.url());

    let res = req.execute::<Item>().await.unwrap();
    assert_eq!(res.result.id, "1");
    failing.assert_async().await;
    ok.assert_async().await;
}

#[tokio::test]
async fn post_requests_are_not_retried_on_server_errors() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/create")
        .with_status(503)
        .expect(1)
        .create_async()
        .await;

    let client = client_with(fast_retries(3));
    let mut req = Request::new(&client);
    req.url = format!("{}/create", server.url());
    req.method = Method::POST;

    let err = req.execute::<Item>().await.unwrap_err();
    assert!(err.is_server_error());
    mock.assert_async().await;
}

#[tokio::test]
async fn rate_limited_requests_are_retried_until_the_limit() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/send")
        .with_status(429)
        .expect(3)
        .create_async()
        .await;

    let client = client_with(fast_retries(2));
    let mut req = Request::new(&client);
    req.url = format!("{}/send", server.url());
    req.method = Method::POST;

    let err = req.execute::<Item>().await.unwrap_err();
    assert!(err.is_rate_limited());
    mock.assert_async().await;
}

#[tokio::test]
async fn unauthorized_response_refreshes_token_once_and_retries() {
    let mut server = mockito::Server::new_async().await;
    let token = server
        .mock("POST", "/token")
        .match_body(mockito::Matcher::UrlEncoded(
            "grant_type".into(),
            "refresh_token".into(),
        ))
        .with_body(r#"{"access_token":"new","expires_in":3600,"token_type":"Bearer"}"#)
        .expect(1)
        .create_async()
        .await;
    let rejected = server
        .mock("GET", "/me")
        .match_header("authorization", "Bearer old")
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let accepted = server
        .mock("GET", "/me")
        .match_header("authorization", "Bearer new")
        .with_body(r#"{"id":"me"}"#)
        .expect(1)
        .create_async()
        .await;

    let refreshed = Arc::new(AtomicUsize::new(0));
    let counter = refreshed.clone();
    let client = GoogleClient::builder(dummy_credentials())
        .access_token(ClientTokenData {
            access_token: "old".into(),
            refresh_token: "rtok".into(),
            expires_on: chrono::Utc::now() + chrono::Duration::hours(1),
        })
        .token_url(format!("{}/token", server.url()))
        .on_token_refresh(move |t: &ClientTokenData| {
            assert_eq!(t.access_token, "new");
            counter.fetch_add(1, Ordering::SeqCst);
        })
        .build();
    let mut req = Request::new(&client);
    req.url = format!("{}/me", server.url());

    let res = req.execute::<Item>().await.unwrap();
    assert_eq!(res.result.id, "me");
    token.assert_async().await;
    rejected.assert_async().await;
    accepted.assert_async().await;
    assert_eq!(refreshed.load(Ordering::SeqCst), 1);
    // Google didn't rotate the refresh token, so the old one is kept.
    assert_eq!(client.client_credentials().refresh_token, "rtok");
}

#[tokio::test]
async fn from_refresh_token_fetches_access_token() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", "/token")
        .with_body(r#"{"access_token":"fresh","expires_in":3600,"refresh_token":"rotated"}"#)
        .create_async()
        .await;

    let client = GoogleClient::builder(dummy_credentials())
        .token_url(format!("{}/token", server.url()))
        .build_from_refresh_token()
        .await
        .unwrap();
    assert!(client.is_access_token_valid());
    assert_eq!(client.token().unwrap().access_token, "fresh");
    assert_eq!(client.client_credentials().refresh_token, "rotated");
}

#[tokio::test]
async fn failed_token_refresh_returns_oauth_error() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", "/token")
        .with_status(400)
        .with_body(r#"{"error":"invalid_grant","error_description":"Bad Request"}"#)
        .create_async()
        .await;

    let err = GoogleClient::builder(dummy_credentials())
        .token_url(format!("{}/token", server.url()))
        .build_from_refresh_token()
        .await
        .unwrap_err();
    assert_eq!(err.reason(), Some("invalid_grant"));

    let no_refresh_token = crate::auth::client::ClientCredentials::new("id", "secret", "uri");
    let err = GoogleClient::from_refresh_token(no_refresh_token)
        .await
        .unwrap_err();
    assert!(matches!(err, ApiError::Auth(_)));
}

#[derive(Deserialize)]
struct Page {
    items: Vec<Item>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

impl Paginated for Page {
    type Item = Item;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<Item> {
        self.items
    }
}

#[tokio::test]
async fn execute_all_follows_page_tokens() {
    let mut server = mockito::Server::new_async().await;
    let first = server
        .mock("GET", "/list")
        .match_query(mockito::Matcher::UrlEncoded(
            "maxResults".into(),
            "1".into(),
        ))
        .with_body(r#"{"items":[{"id":"a"}],"nextPageToken":"p2"}"#)
        .expect(1)
        .create_async()
        .await;
    let second = server
        .mock("GET", "/list")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("maxResults".into(), "1".into()),
            mockito::Matcher::UrlEncoded("pageToken".into(), "p2".into()),
        ]))
        .with_body(r#"{"items":[{"id":"b"}]}"#)
        .expect(1)
        .create_async()
        .await;

    let client = dummy_google_client();
    let mut req = Request::new(&client);
    req.url = format!("{}/list", server.url());
    req.set_param("maxResults", 1);

    let items = req.execute_all::<Page>().await.unwrap();
    assert_eq!(
        items,
        vec![Item { id: "a".into() }, Item { id: "b".into() }]
    );
    second.assert_async().await;
    first.assert_async().await;
}
