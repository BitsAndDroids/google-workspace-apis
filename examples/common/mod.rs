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
use google_workspace_apis::{ApiError, ClientCredentials, GoogleClient, Scope};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    /// `None` until the OAuth flow has run. `GoogleClient` is cheap to clone and every clone
    /// shares the same tokens, so handlers don't need to hold a lock while calling Google.
    pub google_client: Arc<RwLock<Option<GoogleClient>>>,
    pub scopes: fn() -> Vec<Scope>,
}

impl AppState {
    /// Returns the client. Returns [`AppError::NotAuthenticated`] if the OAuth flow hasn't run yet.
    pub async fn client(&self) -> Result<GoogleClient, AppError> {
        self.google_client
            .read()
            .await
            .clone()
            .ok_or(AppError::NotAuthenticated)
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
            AppError::Api(ApiError::HttpError { status, body, .. }) => (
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
        google_client: Arc::new(RwLock::new(None)),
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
    let credentials = ClientCredentials::new(
        dotenvy::var("google_client_id").unwrap(),
        dotenvy::var("google_client_secret").unwrap(),
        dotenvy::var("google_redirect_uri").unwrap(),
    );
    // Exchanges the code for tokens. The client refreshes its access token automatically.
    let client = GoogleClient::from_auth_code(credentials, code)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    client.add_token_refresh_handler(|token: &google_workspace_apis::ClientTokenData| {
        // Persist the token here to restore the client later with `GoogleClient::builder`.
        println!("Access token refreshed, valid until {}", token.expires_on);
    });
    *state.google_client.write().await = Some(client);
    Ok("Authorized, you can now call the API routes")
}
