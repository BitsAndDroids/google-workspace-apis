use crate::auth::client::{AccessToken, ClientCredentials, GoogleClient};

/// A client with dummy credentials that never tries to refresh its token.
pub(crate) fn dummy_google_client() -> GoogleClient {
    GoogleClient::new(
        ClientCredentials {
            client_id: "cid".into(),
            client_secret: "secret".into(),
            redirect_uri: "https://example.com/cb".into(),
            refresh_token: "rtok".into(),
        },
        AccessToken {
            token_type: "Bearer".into(),
            access_token: "atok".into(),
            expires_in: 3600,
            refresh_token: "rtok".into(),
            refresh_token_expires_in: 3600,
            scope: "scope".into(),
        },
        false,
    )
}
