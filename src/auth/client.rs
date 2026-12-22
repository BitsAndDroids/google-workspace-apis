use std::{
    str::FromStr,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, RwLock,
    },
};

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::utils::{request::ApiError, retry::RetryPolicy};

use super::{exchange_code, request_token_refresh, TOKEN_URL};

/// Tokens are refreshed this many seconds before they expire, so a request never starts with a
/// token that expires while it is in flight.
const EXPIRY_MARGIN_SECS: i64 = 60;

/// The token response of Google's OAuth 2.0 token endpoint.
#[derive(Debug, JsonSchema, Clone, Default, Serialize, Deserialize)]
pub struct AccessToken {
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub token_type: String,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub access_token: String,
    /// Lifetime of the access token in seconds.
    #[serde(default)]
    pub expires_in: i64,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub refresh_token: String,
    #[serde(default, alias = "x_refresh_token_expires_in")]
    pub refresh_token_expires_in: i64,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub scope: String,
}

/// The token state of a [`GoogleClient`]: the access token, when it expires and the refresh
/// token. This is what you want to persist to restore a client later with
/// [`GoogleClientBuilder::access_token`].
#[derive(Debug, JsonSchema, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ClientTokenData {
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub access_token: String,

    #[serde(default)]
    pub expires_on: chrono::DateTime<chrono::Utc>,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub refresh_token: String,
}

impl From<AccessToken> for ClientTokenData {
    fn from(token: AccessToken) -> Self {
        Self {
            access_token: token.access_token,
            expires_on: Utc::now() + chrono::Duration::seconds(token.expires_in),
            refresh_token: token.refresh_token,
        }
    }
}

/// The OAuth client of your application, as configured in the Google Cloud console, and
/// optionally a refresh token of a user.
#[derive(JsonSchema, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ClientCredentials {
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub client_id: String,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub client_secret: String,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub redirect_uri: String,

    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub refresh_token: String,
}

impl ClientCredentials {
    /// Creates credentials for your OAuth client without a refresh token.
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            redirect_uri: redirect_uri.into(),
            refresh_token: String::new(),
        }
    }

    /// Sets the refresh token of the user, for example one you stored earlier.
    pub fn with_refresh_token(mut self, refresh_token: impl Into<String>) -> Self {
        self.refresh_token = refresh_token.into();
        self
    }
}

impl std::fmt::Debug for ClientCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientCredentials")
            .field("client_id", &self.client_id)
            .field("client_secret", &"[REDACTED]")
            .field("redirect_uri", &self.redirect_uri)
            .field("refresh_token", &redacted(&self.refresh_token))
            .finish()
    }
}

fn redacted(value: &str) -> &'static str {
    if value.is_empty() {
        ""
    } else {
        "[REDACTED]"
    }
}

/// An authenticated client for the Google Workspace APIs.
///
/// `GoogleClient` is cheap to clone: clones share the same tokens, HTTP connection pool and
/// configuration. Every API client takes a `&GoogleClient`, so you can share one client across
/// tasks (for example in your web framework's state) without a `Mutex`.
///
/// When auto refresh is enabled (the default for clients created with [`GoogleClient::builder`],
/// [`GoogleClient::from_auth_code`] and [`GoogleClient::from_refresh_token`]) the access token is
/// refreshed shortly before it expires, and once more if Google answers `401 Unauthorized`.
/// Concurrent requests share a single refresh.
///
/// # Examples
///
/// ```no_run
/// use google_workspace_apis::{ClientCredentials, GoogleClient, RetryPolicy};
///
/// # async fn example(code: &str) -> Result<(), google_workspace_apis::ApiError> {
/// let credentials = ClientCredentials::new("client_id", "client_secret", "https://example.com/callback");
///
/// // After the user was redirected back to your application with an authorization code:
/// let client = GoogleClient::from_auth_code(credentials.clone(), code).await?;
///
/// // Or restore a client from a stored refresh token, with retries enabled:
/// let client = GoogleClient::builder(credentials.with_refresh_token("stored_refresh_token"))
///     .retry_policy(RetryPolicy::new(3))
///     .on_token_refresh(|token: &google_workspace_apis::ClientTokenData| {
///         // persist token.access_token / token.expires_on / token.refresh_token
///     })
///     .build();
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct GoogleClient {
    inner: Arc<Inner>,
}

struct Inner {
    credentials: RwLock<ClientCredentials>,
    token: RwLock<Option<ClientTokenData>>,
    refresh_lock: tokio::sync::Mutex<()>,
    http: reqwest::Client,
    auto_refresh: AtomicBool,
    retry_policy: RetryPolicy,
    handlers: RwLock<Vec<Arc<dyn TokenRefreshHandler>>>,
    token_url: String,
}

impl std::fmt::Debug for GoogleClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let token = self.token();
        f.debug_struct("GoogleClient")
            .field("credentials", &self.client_credentials())
            .field(
                "access_token",
                &token.as_ref().map(|t| redacted(&t.access_token)),
            )
            .field("token_expiry", &token.as_ref().map(|t| t.expires_on))
            .field("auto_refresh", &self.auto_refresh_enabled())
            .field("retry_policy", &self.inner.retry_policy)
            .field(
                "refresh_handlers",
                &format!("[{} handlers]", read(&self.inner.handlers).len()),
            )
            .finish()
    }
}

impl Default for GoogleClient {
    fn default() -> Self {
        GoogleClient::builder(ClientCredentials::default()).build()
    }
}

impl GoogleClient {
    /// Creates a client from your OAuth credentials and a token response of
    /// [`get_access_token`](super::get_access_token).
    ///
    /// Prefer [`GoogleClient::from_auth_code`] or [`GoogleClient::builder`].
    pub fn new(
        client_credentials: ClientCredentials,
        access_token: AccessToken,
        auto_refresh_token: bool,
    ) -> Self {
        GoogleClient::builder(client_credentials)
            .access_token(access_token)
            .auto_refresh(auto_refresh_token)
            .build()
    }

    /// Starts building a client. Without an access token, the client gets one with the refresh
    /// token of `credentials` on its first request.
    pub fn builder(credentials: ClientCredentials) -> GoogleClientBuilder {
        GoogleClientBuilder {
            credentials,
            token: None,
            auto_refresh: true,
            retry_policy: RetryPolicy::default(),
            http: None,
            handlers: Vec::new(),
            token_url: TOKEN_URL.to_string(),
        }
    }

    /// Exchanges the authorization code Google sent to your redirect URI for tokens and returns
    /// a client with auto refresh enabled.
    pub async fn from_auth_code(
        credentials: ClientCredentials,
        code: &str,
    ) -> Result<Self, ApiError> {
        GoogleClient::builder(credentials)
            .build_from_auth_code(code)
            .await
    }

    /// Gets a new access token with the refresh token of `credentials` and returns a client with
    /// auto refresh enabled. Fails if the refresh token is missing, expired or revoked.
    pub async fn from_refresh_token(credentials: ClientCredentials) -> Result<Self, ApiError> {
        GoogleClient::builder(credentials)
            .build_from_refresh_token()
            .await
    }

    /// The credentials of the client, including the current refresh token.
    pub fn client_credentials(&self) -> ClientCredentials {
        read(&self.inner.credentials).clone()
    }

    /// The current token state, or `None` if the client has no access token yet.
    pub fn token(&self) -> Option<ClientTokenData> {
        read(&self.inner.token).clone()
    }

    /// The HTTP client used for all requests.
    pub fn http_client(&self) -> &reqwest::Client {
        &self.inner.http
    }

    /// The retry policy used for all requests.
    pub fn retry_policy(&self) -> &RetryPolicy {
        &self.inner.retry_policy
    }

    /// Registers a handler that is called with the new token state after every token refresh,
    /// for example to persist it.
    pub fn add_token_refresh_handler<H>(&self, handler: H)
    where
        H: TokenRefreshHandler + 'static,
    {
        write(&self.inner.handlers).push(Arc::new(handler));
    }

    pub fn enable_auto_refresh(&self) {
        self.inner.auto_refresh.store(true, Ordering::Relaxed);
    }

    pub fn disable_auto_refresh(&self) {
        self.inner.auto_refresh.store(false, Ordering::Relaxed);
    }

    pub fn auto_refresh_enabled(&self) -> bool {
        self.inner.auto_refresh.load(Ordering::Relaxed)
    }

    /// Returns `true` if the client has an access token that hasn't expired yet.
    pub fn is_access_token_valid(&self) -> bool {
        read(&self.inner.token)
            .as_ref()
            .is_some_and(|t| Utc::now() < t.expires_on)
    }

    /// Refreshes the access token if auto refresh is enabled and the token is missing or
    /// expires within a minute. Called automatically before every request.
    pub async fn refresh_access_token_check(&self) -> Result<(), ApiError> {
        if !self.auto_refresh_enabled() || !self.needs_refresh() {
            return Ok(());
        }
        let _guard = self.inner.refresh_lock.lock().await;
        // Another request may have refreshed the token while we waited for the lock.
        if self.needs_refresh() {
            self.do_refresh().await?;
        }
        Ok(())
    }

    /// Gets a new access token with the refresh token, regardless of the current token's expiry.
    pub async fn update_access_token(&self) -> Result<(), ApiError> {
        let _guard = self.inner.refresh_lock.lock().await;
        self.do_refresh().await
    }

    /// Refreshes the token unless another task already replaced `seen` with a new one.
    pub(crate) async fn refresh_if_unchanged(&self, seen: Option<&str>) -> Result<(), ApiError> {
        let _guard = self.inner.refresh_lock.lock().await;
        if self.bearer_token().as_deref() == seen {
            self.do_refresh().await?;
        }
        Ok(())
    }

    pub(crate) fn bearer_token(&self) -> Option<String> {
        read(&self.inner.token)
            .as_ref()
            .map(|t| t.access_token.clone())
            .filter(|t| !t.is_empty())
    }

    pub(crate) fn can_refresh(&self) -> bool {
        !read(&self.inner.credentials).refresh_token.is_empty()
    }

    fn needs_refresh(&self) -> bool {
        read(&self.inner.token).as_ref().is_none_or(|t| {
            t.access_token.is_empty()
                || Utc::now() + chrono::Duration::seconds(EXPIRY_MARGIN_SECS) >= t.expires_on
        })
    }

    async fn do_refresh(&self) -> Result<(), ApiError> {
        let credentials = self.client_credentials();
        let new_token: ClientTokenData =
            request_token_refresh(&self.inner.http, &self.inner.token_url, &credentials)
                .await?
                .into();
        if new_token.refresh_token != credentials.refresh_token {
            write(&self.inner.credentials).refresh_token = new_token.refresh_token.clone();
        }
        *write(&self.inner.token) = Some(new_token.clone());

        let handlers = read(&self.inner.handlers).clone();
        for handler in handlers {
            handler.on_token_refresh(&new_token);
        }
        Ok(())
    }
}

/// Builder for [`GoogleClient`], created with [`GoogleClient::builder`].
pub struct GoogleClientBuilder {
    credentials: ClientCredentials,
    token: Option<ClientTokenData>,
    auto_refresh: bool,
    retry_policy: RetryPolicy,
    http: Option<reqwest::Client>,
    handlers: Vec<Arc<dyn TokenRefreshHandler>>,
    token_url: String,
}

impl GoogleClientBuilder {
    /// Sets the current token: an [`AccessToken`] from Google's token endpoint or a stored
    /// [`ClientTokenData`].
    pub fn access_token(mut self, token: impl Into<ClientTokenData>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Whether the access token is refreshed automatically. Defaults to `true`.
    pub fn auto_refresh(mut self, enabled: bool) -> Self {
        self.auto_refresh = enabled;
        self
    }

    /// Retries rate limited and failed requests. Defaults to [`RetryPolicy::none`].
    pub fn retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = policy;
        self
    }

    /// Uses your own `reqwest::Client`, for example to configure timeouts or a proxy.
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http = Some(client);
        self
    }

    /// Registers a handler that is called with the new token state after every token refresh.
    pub fn on_token_refresh<H>(mut self, handler: H) -> Self
    where
        H: TokenRefreshHandler + 'static,
    {
        self.handlers.push(Arc::new(handler));
        self
    }

    #[cfg(test)]
    pub(crate) fn token_url(mut self, url: impl Into<String>) -> Self {
        self.token_url = url.into();
        self
    }

    /// Builds the client without contacting Google.
    pub fn build(self) -> GoogleClient {
        let mut credentials = self.credentials;
        if let Some(token) = &self.token {
            if !token.refresh_token.is_empty() {
                credentials.refresh_token = token.refresh_token.clone();
            }
        }
        GoogleClient {
            inner: Arc::new(Inner {
                credentials: RwLock::new(credentials),
                token: RwLock::new(self.token),
                refresh_lock: tokio::sync::Mutex::new(()),
                http: self.http.unwrap_or_default(),
                auto_refresh: AtomicBool::new(self.auto_refresh),
                retry_policy: self.retry_policy,
                handlers: RwLock::new(self.handlers),
                token_url: self.token_url,
            }),
        }
    }

    /// Exchanges an authorization code for tokens and builds the client.
    pub async fn build_from_auth_code(mut self, code: &str) -> Result<GoogleClient, ApiError> {
        let http = self.http.get_or_insert_with(reqwest::Client::new).clone();
        let token = exchange_code(&http, &self.token_url, &self.credentials, code).await?;
        Ok(self.access_token(token).build())
    }

    /// Gets an access token with the refresh token of the credentials and builds the client.
    pub async fn build_from_refresh_token(self) -> Result<GoogleClient, ApiError> {
        if self.credentials.refresh_token.is_empty() {
            return Err(ApiError::Auth(
                "the credentials don't contain a refresh token".into(),
            ));
        }
        let client = self.build();
        client.update_access_token().await?;
        Ok(client)
    }
}

/// Called after the access token of a [`GoogleClient`] was refreshed, for example to persist
/// the new token. Closures `Fn(&ClientTokenData)` implement this trait.
pub trait TokenRefreshHandler: Send + Sync {
    fn on_token_refresh(&self, token: &ClientTokenData);
}

impl<F> TokenRefreshHandler for F
where
    F: Fn(&ClientTokenData) + Send + Sync,
{
    fn on_token_refresh(&self, token: &ClientTokenData) {
        self(token);
    }
}

/// Converts a stored RFC 3339 expiration date to the number of seconds the token is still
/// valid. Negative if the token has expired.
pub fn get_validity_token_secs(datetime_str: &str) -> Result<i64, chrono::ParseError> {
    let saved_date = DateTime::<Utc>::from_str(datetime_str)?;
    Ok((saved_date - Utc::now()).num_seconds())
}

// The locks only guard plain data and are never held across an await or a user callback, so a
// poisoned lock can't contain partially updated state.
fn read<T>(lock: &RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(|e| e.into_inner())
}

fn write<T>(lock: &RwLock<T>) -> std::sync::RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(|e| e.into_inner())
}
