//! This crate provides a Rust API client for interacting with Google Workspace APIs,
//! The main goal is to provide a unified interface for Google Workspace APIs
//! It's build on the reqwest crate
//!
//! The crate includes an Axum example for each API in the `examples/` directory. Each one handles
//! the OAuth flow (`examples/common/mod.rs`) and needs the matching feature:
//! - `axum_calendar_example.rs` (`calendar`): calendar events.
//! - `axum_tasks_example.rs` (`tasks`): task lists and tasks.
//! - `axum_gmail_example.rs` (`gmail`): messages, drafts, labels, threads and history.
//! - `axum_drive_example.rs` (`drive`): files, uploads, downloads, sharing and changes.
//! - `axum_keep_example.rs` (`keep`): notes, sharing and attachments.
//!
//! Copy `.env-example` to `.env`, fill in your OAuth client, and run an example with
//! `cargo run --example axum_drive_example --features drive`.
//!

/// Module for the Google Calendar API interactions.
/// This requires the `calendar` feature to be enabled.
#[cfg(feature = "calendar")]
pub mod calendar;

/// Module for Google Tasks API interactions.
/// This requires the `tasks` feature to be enabled.
#[cfg(feature = "tasks")]
pub mod tasks;

/// Module for authentication and authorization
pub mod auth;
/// Module for Gmail API interactions.
/// This requires the `gmail` feature to be enabled.
#[cfg(feature = "gmail")]
pub mod gmail;

/// Module for Google Drive API interactions.
/// This requires the `drive` feature to be enabled.
#[cfg(feature = "drive")]
pub mod drive;

/// Module for Google Keep API interactions.
/// This requires the `keep` feature to be enabled.
/// The Keep API is only available for Google Workspace (enterprise) accounts.
#[cfg(feature = "keep")]
pub mod keep;

/// Helper module for utility functions
pub mod utils;

pub use auth::client::{
    AccessToken, ClientCredentials, ClientTokenData, GoogleClient, GoogleClientBuilder,
    TokenRefreshHandler,
};
pub use auth::scopes::Scope;
pub use utils::request::{
    ApiError, Paginated, PaginationRequestTrait, SuccessResult, TimeRequestTrait,
};
pub use utils::retry::RetryPolicy;
