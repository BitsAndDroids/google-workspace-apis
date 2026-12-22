use crate::auth::client::{AccessToken, ClientCredentials, GoogleClient};

fn dummy_token() -> AccessToken {
    AccessToken {
        token_type: "Bearer".into(),
        access_token: "atok".into(),
        expires_in: 3600,
        refresh_token: "rtok".into(),
        refresh_token_expires_in: 3600,
        scope: "scope".into(),
    }
}

/// A client with dummy credentials that never tries to refresh its token.
pub(crate) fn dummy_google_client() -> GoogleClient {
    GoogleClient::new(dummy_credentials(), dummy_token(), false)
}

pub(crate) fn dummy_credentials() -> ClientCredentials {
    ClientCredentials::new("cid", "secret", "https://example.com/cb").with_refresh_token("rtok")
}
