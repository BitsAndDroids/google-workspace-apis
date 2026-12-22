//! Shared setup for the Axum examples: OAuth routes, app state and error handling.
//!
//! Required `.env` values (see `.env-example`): `google_client_id`, `google_client_secret` and
//! `google_redirect_uri`. The redirect URI must point to
//! `http://localhost:8080/api/v1/google/oauth2callback` and be registered in the Google Cloud
//! console.
//!
//! Flow:
//! 1. Start the example.
//! 2. Open <http://localhost:8080/api/v1/google/auth> and visit the returned URL.
//! 3. Authorize the application. Google redirects back and the client is stored in the state.
//! 4. Call the API routes of the example.
#![allow(dead_code)]

use std::{collections::HashMap, sync::Arc};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Router,
};
use google_workspace_apis::{
    auth::{
        client::{ClientCredentials, GoogleClient},
        scopes::Scope,
    },
    utils::request::ApiError,
};
use tokio::sync::{Mutex, MutexGuard};

#[derive(Clone)]
pub struct AppState {
    pub google_client: Arc<Mutex<Option<GoogleClient>>>,
    pub scopes: fn() -> Vec<Scope>,
}

impl AppState {
    /// Locks the client. Returns [`AppError::NotAuthenticated`] if the OAuth flow hasn't run yet.
    pub async fn client(&self) -> Result<ClientGuard<'_>, AppError> {
        let guard = self.google_client.lock().await;
        if guard.is_none() {
            return Err(AppError::NotAuthenticated);
        }
        Ok(ClientGuard(guard))
    }
}

/// A locked `GoogleClient`. Use `&mut *guard` wherever a `&mut GoogleClient` is expected.
pub struct ClientGuard<'a>(MutexGuard<'a, Option<GoogleClient>>);

impl std::ops::Deref for ClientGuard<'_> {
    type Target = GoogleClient;
    fn deref(&self) -> &GoogleClient {
        self.0.as_ref().expect("checked in AppState::client")
    }
}

impl std::ops::DerefMut for ClientGuard<'_> {
    fn deref_mut(&mut self) -> &mut GoogleClient {
        self.0.as_mut().expect("checked in AppState::client")
    }
}

/// Error type for the example handlers. Google's HTTP errors are passed through with their
/// original status code and body.
pub enum AppError {
    NotAuthenticated,
    Api(ApiError),
    BadRequest(String),
}

impl From<ApiError> for AppError {
    fn from(err: ApiError) -> Self {
        AppError::Api(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotAuthenticated => (
                StatusCode::UNAUTHORIZED,
                "Not authenticated, visit /api/v1/google/auth first",
            )
                .into_response(),
            AppError::Api(ApiError::HttpError { status, body }) => (
                StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
                body,
            )
                .into_response(),
            AppError::Api(err) => {
                (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
            }
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

/// Starts the server on port 8080 with the OAuth routes and the example's API routes nested
/// under `/api/v1/google/`.
pub async fn serve(api_routes: Router<AppState>, scopes: fn() -> Vec<Scope>) {
    dotenvy::dotenv().expect("Missing .env file, see .env-example");
    let state = AppState {
        google_client: Arc::new(Mutex::new(None)),
        scopes,
    };
    let google_routes = Router::new()
        .route("/auth", axum::routing::get(get_auth_url))
        .route("/oauth2callback", axum::routing::get(handle_oauth_redirect))
        .merge(api_routes);
    let app = Router::new()
        .nest("/api/v1/google", google_routes)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!(
        "Listening on http://localhost:8080, authorize at http://localhost:8080/api/v1/google/auth"
    );
    axum::serve(listener, app).await.unwrap();
}

async fn get_auth_url(State(state): State<AppState>) -> String {
    google_workspace_apis::auth::get_oauth_url(
        &dotenvy::var("google_client_id").unwrap(),
        &dotenvy::var("google_redirect_uri").unwrap(),
        (state.scopes)(),
    )
}

async fn handle_oauth_redirect(
    Query(params): Query<HashMap<String, String>>,
    State(state): State<AppState>,
) -> Result<&'static str, (StatusCode, String)> {
    let code = params
        .get("code")
        .ok_or((StatusCode::BAD_REQUEST, "Missing code".to_string()))?;
    let client_id = dotenvy::var("google_client_id").unwrap();
    let client_secret = dotenvy::var("google_client_secret").unwrap();
    let redirect_uri = dotenvy::var("google_redirect_uri").unwrap();

    let access_token = google_workspace_apis::auth::get_acces_token(
        code,
        &client_secret,
        &client_id,
        &redirect_uri,
    )
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

    let credentials = ClientCredentials {
        client_id,
        client_secret,
        redirect_uri,
        refresh_token: access_token.refresh_token.clone(),
    };
    // `true` enables automatic access token refreshes.
    *state.google_client.lock().await = Some(GoogleClient::new(credentials, access_token, true));
    Ok("Authorized, you can now call the API routes")
}
