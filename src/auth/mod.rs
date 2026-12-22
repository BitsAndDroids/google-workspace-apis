//! OAuth 2.0 helpers and the authenticated [`GoogleClient`](crate::GoogleClient).
//!
//! The usual flow is:
//! 1. Redirect the user to [`get_oauth_url`](crate::auth::get_oauth_url).
//! 2. Google redirects back to your redirect URI with a `code` query parameter.
//! 3. Create a client with [`GoogleClient::from_auth_code`](crate::GoogleClient::from_auth_code)
//!    and store its refresh token to restore the client later with
//!    [`GoogleClient::from_refresh_token`](crate::GoogleClient::from_refresh_token).
use client::{AccessToken, ClientCredentials};
use scopes::Scope;
use serde::Deserialize;

use crate::utils::request::ApiError;

pub mod client;
pub mod scopes;

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/auth";
pub(crate) const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Generates the URL of Google's OAuth consent screen.
///
/// The URL requests offline access, so the token response contains a refresh token. After the
/// user consents, Google redirects to `redirect_uri` with the authorization code in the `code`
/// query parameter.
///
/// # Examples
///
/// ```
/// use google_workspace_apis::{auth::get_oauth_url, Scope};
///
/// let url = get_oauth_url(
///     "client_id",
///     "https://example.com/callback",
///     [Scope::CalendarReadOnly, Scope::TasksReadOnly],
/// );
/// assert!(url.starts_with("https://accounts.google.com/o/oauth2/auth?client_id=client_id"));
/// ```
pub fn get_oauth_url(
    client_id: &str,
    redirect_uri: &str,
    scopes: impl IntoIterator<Item = Scope>,
) -> String {
    let scope = scopes
        .into_iter()
        .map(|s| s.as_str())
        .collect::<Vec<&str>>()
        .join(" ");
    reqwest::Url::parse_with_params(
        AUTH_URL,
        [
            ("client_id", client_id),
            ("redirect_uri", redirect_uri),
            ("response_type", "code"),
            ("scope", &scope),
            ("access_type", "offline"),
            ("prompt", "consent"),
        ],
    )
    .expect("AUTH_URL is a valid URL")
    .to_string()
}

/// Exchanges an authorization code for an access token and a refresh token.
///
/// [`GoogleClient::from_auth_code`](crate::GoogleClient::from_auth_code) does this and creates
/// the client in one step.
pub async fn get_access_token(
    code: &str,
    client_secret: &str,
    client_id: &str,
    redirect_uri: &str,
) -> Result<AccessToken, ApiError> {
    let credentials = ClientCredentials::new(client_id, client_secret, redirect_uri);
    exchange_code(&reqwest::Client::new(), TOKEN_URL, &credentials, code).await
}

/// Gets a new access token with the refresh token of `client_credentials`.
pub async fn refresh_access_token(
    client_credentials: &ClientCredentials,
) -> Result<AccessToken, ApiError> {
    request_token_refresh(&reqwest::Client::new(), TOKEN_URL, client_credentials).await
}

#[deprecated(since = "3.0.0", note = "renamed to `get_access_token`")]
pub async fn get_acces_token(
    code: &str,
    client_secret: &str,
    client_id: &str,
    redirect_uri: &str,
) -> Result<AccessToken, ApiError> {
    get_access_token(code, client_secret, client_id, redirect_uri).await
}

#[deprecated(since = "3.0.0", note = "renamed to `refresh_access_token`")]
pub async fn refresh_acces_token(
    client_credentials: &ClientCredentials,
) -> Result<AccessToken, ApiError> {
    refresh_access_token(client_credentials).await
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    token_type: Option<String>,
    expires_in: Option<i64>,
    refresh_token: Option<String>,
    #[serde(alias = "x_refresh_token_expires_in")]
    refresh_token_expires_in: Option<i64>,
    scope: Option<String>,
}

pub(crate) async fn exchange_code(
    http: &reqwest::Client,
    token_url: &str,
    credentials: &ClientCredentials,
    code: &str,
) -> Result<AccessToken, ApiError> {
    let params = [
        ("code", code),
        ("client_id", &credentials.client_id),
        ("client_secret", &credentials.client_secret),
        ("redirect_uri", &credentials.redirect_uri),
        ("grant_type", "authorization_code"),
    ];
    let token = post_token_request(http, token_url, &params).await?;
    if token.refresh_token.is_empty() && !credentials.refresh_token.is_empty() {
        return Ok(AccessToken {
            refresh_token: credentials.refresh_token.clone(),
            ..token
        });
    }
    Ok(token)
}

pub(crate) async fn request_token_refresh(
    http: &reqwest::Client,
    token_url: &str,
    credentials: &ClientCredentials,
) -> Result<AccessToken, ApiError> {
    if credentials.refresh_token.is_empty() {
        return Err(ApiError::Auth(
            "can't refresh the access token without a refresh token".into(),
        ));
    }
    let params = [
        ("client_id", credentials.client_id.as_str()),
        ("client_secret", &credentials.client_secret),
        ("refresh_token", &credentials.refresh_token),
        ("grant_type", "refresh_token"),
    ];
    let token = post_token_request(http, token_url, &params).await?;
    // Google only returns a refresh token when it rotates it.
    if token.refresh_token.is_empty() {
        return Ok(AccessToken {
            refresh_token: credentials.refresh_token.clone(),
            ..token
        });
    }
    Ok(token)
}

async fn post_token_request(
    http: &reqwest::Client,
    token_url: &str,
    params: &[(&str, &str)],
) -> Result<AccessToken, ApiError> {
    let response = http.post(token_url).form(params).send().await?;
    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
        return Err(ApiError::from_response(status, body));
    }
    let token: TokenResponse = serde_json::from_str(&body)?;
    let access_token = token
        .access_token
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ApiError::Auth("the token response has no access_token".into()))?;
    Ok(AccessToken {
        token_type: token.token_type.unwrap_or_default(),
        access_token,
        expires_in: token.expires_in.unwrap_or_default(),
        refresh_token: token.refresh_token.unwrap_or_default(),
        refresh_token_expires_in: token.refresh_token_expires_in.unwrap_or_default(),
        scope: token.scope.unwrap_or_default(),
    })
}
