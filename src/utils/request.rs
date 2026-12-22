use chrono::DateTime;
use reqwest::StatusCode;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashMap;
use thiserror::Error;

use crate::auth::client::GoogleClient;

pub struct Request<'a> {
    pub client: &'a mut GoogleClient,
    pub url: String,
    pub method: reqwest::Method,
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
    pub fn new(client: &'a mut GoogleClient) -> Self {
        Self {
            client,
            url: "".to_string(),
            method: reqwest::Method::GET,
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

    async fn send(&mut self) -> Result<reqwest::Response, ApiError> {
        self.client.refresh_access_token_check().await?;
        let mut req = self
            .client
            .req_client
            .request(self.method.clone(), &self.url)
            .query(&self.params)
            .query(&self.repeated_params);

        if let Some((bytes, content_type)) = &self.raw_body {
            req = req
                .header(reqwest::header::CONTENT_TYPE, content_type)
                .body(bytes.clone());
        } else if let Some(body) = &self.body {
            req = req.body(body.clone());
        } else if matches!(
            self.method,
            reqwest::Method::POST | reqwest::Method::PUT | reqwest::Method::PATCH
        ) {
            // Google rejects body-less POST/PUT/PATCH requests without a Content-Length header.
            req = req.header(reqwest::header::CONTENT_LENGTH, 0);
        }
        Ok(req.send().await?)
    }

    /// Sends the request and deserializes the JSON response into `R`.
    /// Empty response bodies (e.g. `204 No Content`) are deserialized from `null`,
    /// so `R = ()` can be used for endpoints that return no content.
    #[allow(dead_code)] // usage depends on the enabled API features
    pub(crate) async fn execute<R: DeserializeOwned>(
        &mut self,
    ) -> Result<SuccessResult<R>, ApiError> {
        let res = self.send().await?;
        let status = res.status();
        let text = res.text().await?;
        if !status.is_success() {
            return Err(ApiError::HttpError { status, body: text });
        }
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
    pub(crate) async fn execute_bytes(&mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        let res = self.send().await?;
        let status = res.status();
        if !status.is_success() {
            let body = res.text().await?;
            return Err(ApiError::HttpError { status, body });
        }
        Ok(SuccessResult {
            status,
            result: res.bytes().await?.to_vec(),
        })
    }
}

pub trait PaginationRequestTrait {
    fn max_results(self, max: i64) -> Self;
    fn page_token(self, token: &str) -> Self;
}

pub trait TimeRequestTrait {
    fn time_min(self, max: DateTime<chrono::Utc>) -> Self;
    fn time_max(self, token: DateTime<chrono::Utc>) -> Self;
}

/// A successful API response.
#[derive(Debug, Clone)]
pub struct SuccessResult<R> {
    /// The HTTP status code returned by the API.
    pub status: reqwest::StatusCode,
    /// The deserialized response body.
    pub result: R,
}

#[derive(Error, Debug)]
pub enum ApiError {
    /// The API returned a non-success status code. `body` contains Google's error response.
    #[error("HTTP {status}: {body}")]
    HttpError { status: StatusCode, body: String },
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}
