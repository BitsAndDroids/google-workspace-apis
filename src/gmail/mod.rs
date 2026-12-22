//! Gmail API v1.
//!
//! Supports messages (list, get, send, insert, import, modify, batch modify/delete, delete,
//! trash, untrash, attachments), drafts, labels, threads, history and the user profile.

/// Helpers for building RFC 2822 email messages.
pub mod helpers;
/// Request builders for the Gmail API.
pub mod requests;
/// Data types used by the Gmail API.
pub mod types;

#[cfg(test)]
mod request_tests;

pub mod prelude {
    pub use super::helpers::*;
    pub use super::requests::*;
    pub use super::types::*;
    pub use crate::auth::client::GoogleClient;
    pub use crate::utils::request::{ApiError, Paginated, SuccessResult};
}
