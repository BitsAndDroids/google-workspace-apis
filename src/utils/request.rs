use chrono::DateTime;
use reqwest::{header::HeaderMap, Method, StatusCode};
use serde::{de::DeserializeOwned, Serialize};
use std::{collections::HashMap, time::Duration};
use thiserror::Error;

use crate::auth::client::GoogleClient;

/// The state of a request that is being built. Every API client wraps one.
#[derive(Clone)]
pub struct Request<'a> {
    pub client: &'a GoogleClient,
    pub url: String,
    pub method: Method,
    /// Single-valued query parameters.
    pub params: HashMap<String, String>,
    /// Query parameters that may be repeated (e.g. `labelIds=A&labelIds=B`).
    pub repeated_params: Vec<(String, String)>,
    /// Serialized JSON request body.
    pub body: Option<String>,
    /// Raw request body and its content type (used for media uploads).
    pub raw_body: Option<(Vec<u8>, String)>,
}

impl<'a> Request<'a> {
    pub fn new(client: &'a GoogleClient) -> Self {
        Self {
            client,
            url: "".to_string(),
            method: Method::GET,
            params: HashMap::new(),
            repeated_params: Vec::new(),
            body: None,
            raw_body: None,
        }
    }

    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) fn set_param(&mut self, key: &str, value: impl ToString) {
        self.params.insert(key.to_string(), value.to_string());
    }

    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) fn add_repeated_param(&mut self, key: &str, value: impl ToString) {
        self.repeated_params
            .push((key.to_string(), value.to_string()));
    }

    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) fn set_json_body<B: Serialize + ?Sized>(
        &mut self,
        body: &B,
    ) -> Result<(), ApiError> {
        self.body = Some(serde_json::to_string(body)?);
        Ok(())
    }

    /// Sets a `multipart/related` body containing JSON metadata followed by the media content,
    /// as required by Google's multipart upload protocol.
    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) fn set_multipart_body<B: Serialize + ?Sized>(
        &mut self,
        metadata: &B,
        content: &[u8],
        content_type: &str,
    ) -> Result<(), ApiError> {
        let boundary = format!(
            "google_workspace_apis_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        );
        let mut body = Vec::with_capacity(content.len() + 512);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{}\r\n--{boundary}\r\nContent-Type: {content_type}\r\n\r\n",
                serde_json::to_string(metadata)?
            )
            .as_bytes(),
        );
        body.extend_from_slice(content);
        body.extend_from_slice(format!("\r\n--{boundary}--").as_bytes());
        self.body = None;
        self.raw_body = Some((body, format!("multipart/related; boundary={boundary}")));
        Ok(())
    }

    fn build(&self, token: Option<&str>) -> reqwest::RequestBuilder {
        let mut req = self
            .client
            .http_client()
            .request(self.method.clone(), &self.url)
            .header(reqwest::header::ACCEPT, "application/json")
            .query(&self.params)
            .query(&self.repeated_params);
        if let Some(token) = token {
            req = req.bearer_auth(token);
        }

        if let Some((bytes, content_type)) = &self.raw_body {
            req.header(reqwest::header::CONTENT_TYPE, content_type)
                .body(bytes.clone())
        } else if let Some(body) = &self.body {
            req.header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.clone())
        } else if matches!(self.method, Method::POST | Method::PUT | Method::PATCH) {
            // Google rejects body-less POST/PUT/PATCH requests without a Content-Length header.
            req.header(reqwest::header::CONTENT_LENGTH, 0)
        } else {
            req
        }
    }

    /// Sends the request and returns the response if it was successful. Refreshes the access
    /// token when needed and retries according to the client's [`RetryPolicy`](crate::RetryPolicy).
    async fn send(&self) -> Result<reqwest::Response, ApiError> {
        let policy = self.client.retry_policy();
        let mut attempt = 0;
        let mut refreshed_after_401 = false;
        loop {
            self.client.refresh_access_token_check().await?;
            let token = self.client.bearer_token();
            let (error, retry_after) = match self.build(token.as_deref()).send().await {
                Ok(res) if res.status().is_success() => return Ok(res),
                Ok(res) => {
                    let status = res.status();
                    let retry_after = parse_retry_after(res.headers());
                    let body = res.text().await.unwrap_or_default();
                    // The token may have been revoked or expired early: refresh it once.
                    if status == StatusCode::UNAUTHORIZED
                        && !refreshed_after_401
                        && self.client.auto_refresh_enabled()
                        && self.client.can_refresh()
                    {
                        refreshed_after_401 = true;
                        self.client.refresh_if_unchanged(token.as_deref()).await?;
                        continue;
                    }
                    (ApiError::from_response(status, body), retry_after)
                }
                Err(e) => (ApiError::from(e), None),
            };
            if attempt < policy.max_retries && error.should_retry(&self.method) {
                if let Some(delay) = policy.delay(attempt, retry_after) {
                    tokio::time::sleep(delay).await;
                    attempt += 1;
                    continue;
                }
            }
            return Err(error);
        }
    }

    /// Sends the request and deserializes the JSON response into `R`.
    /// Empty response bodies (e.g. `204 No Content`) are deserialized from `null`,
    /// so `R = ()` can be used for endpoints that return no content.
    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) async fn execute<R: DeserializeOwned>(&self) -> Result<SuccessResult<R>, ApiError> {
        let res = self.send().await?;
        let status = res.status();
        let text = res.text().await?;
        let text = if text.trim().is_empty() {
            "null"
        } else {
            &text
        };
        Ok(SuccessResult {
            status,
            result: serde_json::from_str(text)?,
        })
    }

    /// Sends the request and returns the raw response bytes (media downloads/exports).
    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) async fn execute_bytes(&self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        let res = self.send().await?;
        Ok(SuccessResult {
            status: res.status(),
            result: res.bytes().await?.to_vec(),
        })
    }

    /// Requests every page of a list request and returns the items of all pages.
    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) async fn execute_all<R>(mut self) -> Result<Vec<R::Item>, ApiError>
    where
        R: DeserializeOwned + Paginated,
    {
        let mut items = Vec::new();
        loop {
            let page = self.execute::<R>().await?.result;
            let next = page
                .next_page_token()
                .filter(|t| !t.is_empty())
                .map(str::to_string);
            items.extend(page.into_items());
            match next {
                Some(token) if self.params.get("pageToken") != Some(&token) => {
                    self.set_param("pageToken", token)
                }
                _ => return Ok(items),
            }
        }
    }
}

fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()
        .map(Duration::from_secs)
}

/// A paginated list response. List requests whose response implements this trait have a
/// `request_all()` method that follows `nextPageToken` and returns the items of all pages.
pub trait Paginated {
    /// The type of the listed items.
    type Item;
    /// The token of the next page, if there is one.
    fn next_page_token(&self) -> Option<&str>;
    /// The items of this page.
    fn into_items(self) -> Vec<Self::Item>;
}

pub trait PaginationRequestTrait {
    /// Maximum number of results per page.
    fn max_results(self, max: i64) -> Self;
    /// Token of the page to retrieve, from the `next_page_token` of the previous response.
    fn page_token(self, token: &str) -> Self;
}

pub trait TimeRequestTrait {
    /// Lower bound (inclusive) of the time range.
    fn time_min(self, time_min: DateTime<chrono::Utc>) -> Self;
    /// Upper bound (exclusive) of the time range.
    fn time_max(self, time_max: DateTime<chrono::Utc>) -> Self;
}

/// A successful API response.
#[derive(Debug, Clone)]
pub struct SuccessResult<R> {
    /// The HTTP status code returned by the API.
    pub status: StatusCode,
    /// The deserialized response body.
    pub result: R,
}

/// An error returned by the API clients.
///
/// Use the helper methods to react to common errors:
///
/// ```no_run
/// # use google_workspace_apis::{ApiError, GoogleClient, tasks::prelude::*};
/// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
/// match TasksClient::new(client).get_task("task_id", "@default").request().await {
///     Ok(res) => println!("{}", res.result.title),
///     Err(e) if e.is_not_found() => println!("the task doesn't exist"),
///     Err(e) => return Err(e),
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ApiError {
    /// The API returned a non-success status code.
    #[error("HTTP {status}: {message}")]
    HttpError {
        status: StatusCode,
        /// Google's error message, or the response body if it isn't a Google error.
        message: String,
        /// Google's machine readable error reason, for example `notFound`,
        /// `rateLimitExceeded` or (for OAuth errors) `invalid_grant`.
        reason: Option<String>,
        /// The raw response body.
        body: String,
    },
    /// The client can't authenticate, for example because there is no refresh token.
    #[error("authentication error: {0}")]
    Auth(String),
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

const RATE_LIMIT_REASONS: [&str; 3] = [
    "rateLimitExceeded",
    "userRateLimitExceeded",
    "RATE_LIMIT_EXCEEDED",
];

impl ApiError {
    /// Creates an [`ApiError::HttpError`] and extracts the message and reason from Google's
    /// error format (`{"error": {"message", "errors": [{"reason"}], "status"}}`) or the OAuth
    /// error format (`{"error", "error_description"}`).
    pub(crate) fn from_response(status: StatusCode, body: String) -> Self {
        let json: Option<serde_json::Value> = serde_json::from_str(&body).ok();
        let (message, reason) = match json.as_ref().and_then(|v| v.get("error")) {
            Some(serde_json::Value::Object(error)) => {
                let reason = error
                    .get("errors")
                    .and_then(|e| e.get(0))
                    .and_then(|e| e.get("reason"))
                    .or_else(|| {
                        error
                            .get("details")
                            .and_then(|d| d.as_array())
                            .and_then(|d| d.iter().find_map(|d| d.get("reason")))
                    })
                    .or_else(|| error.get("status"))
                    .and_then(|r| r.as_str());
                let message = error.get("message").and_then(|m| m.as_str());
                (message, reason)
            }
            Some(serde_json::Value::String(error)) => {
                let description = json
                    .as_ref()
                    .and_then(|v| v.get("error_description"))
                    .and_then(|d| d.as_str());
                (description.or(Some(error.as_str())), Some(error.as_str()))
            }
            _ => (None, None),
        };
        let message = match message {
            Some(message) => message.to_string(),
            None if !body.trim().is_empty() => body.trim().to_string(),
            None => status.canonical_reason().unwrap_or("").to_string(),
        };
        ApiError::HttpError {
            status,
            message,
            reason: reason.map(str::to_string),
            body,
        }
    }

    /// The HTTP status code, if the API returned an error response.
    pub fn status(&self) -> Option<StatusCode> {
        match self {
            ApiError::HttpError { status, .. } => Some(*status),
            ApiError::ReqwestError(e) => e.status(),
            _ => None,
        }
    }

    /// Google's machine readable error reason, if the API returned one.
    pub fn reason(&self) -> Option<&str> {
        match self {
            ApiError::HttpError { reason, .. } => reason.as_deref(),
            _ => None,
        }
    }

    /// The resource doesn't exist (`404`).
    pub fn is_not_found(&self) -> bool {
        self.status() == Some(StatusCode::NOT_FOUND)
    }

    /// The access token is missing, invalid or expired (`401`).
    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(StatusCode::UNAUTHORIZED)
    }

    /// The user isn't allowed to perform the request, for example because a scope is missing
    /// (`403`). Note that Google also uses `403` for some rate limits, see
    /// [`is_rate_limited`](Self::is_rate_limited).
    pub fn is_forbidden(&self) -> bool {
        self.status() == Some(StatusCode::FORBIDDEN)
    }

    /// Google rejected the request because of a rate limit (`429`, or `403` with a rate limit
    /// reason). Retrying later may succeed.
    pub fn is_rate_limited(&self) -> bool {
        match self.status() {
            Some(StatusCode::TOO_MANY_REQUESTS) => true,
            Some(StatusCode::FORBIDDEN) => self
                .reason()
                .is_some_and(|r| RATE_LIMIT_REASONS.contains(&r)),
            _ => false,
        }
    }

    /// The API failed with a server error (`5xx`).
    pub fn is_server_error(&self) -> bool {
        self.status().is_some_and(|s| s.is_server_error())
    }

    pub(crate) fn should_retry(&self, method: &Method) -> bool {
        let idempotent = matches!(
            *method,
            Method::GET | Method::HEAD | Method::PUT | Method::DELETE | Method::OPTIONS
        );
        match self {
            ApiError::HttpError { status, .. } => {
                self.is_rate_limited()
                    || (idempotent
                        && matches!(
                            *status,
                            StatusCode::INTERNAL_SERVER_ERROR
                                | StatusCode::BAD_GATEWAY
                                | StatusCode::SERVICE_UNAVAILABLE
                                | StatusCode::GATEWAY_TIMEOUT
                        ))
            }
            ApiError::ReqwestError(e) => e.is_connect() || (idempotent && e.is_timeout()),
            _ => false,
        }
    }
}
