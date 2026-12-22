//! Google Drive API v3.
//!
//! Covers every resource of the Drive v3 API: about, access proposals, approvals, apps,
//! changes, channels, comments, drives, files, operations, permissions, replies, revisions
//! and the deprecated team drives.
//!
//! The types and request builders are generated from Google's discovery document, so every
//! method and optional query parameter of the API is available.
//!
//! # Examples
//!
//! ```no_run
//! use google_workspace_apis::drive::prelude::*;
//! # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
//!
//! let files = DriveClient::new(client)
//!     .list_files()
//!     .query("mimeType = 'application/pdf'")
//!     .page_size(10)
//!     .request()
//!     .await?;
//!
//! let content = DriveClient::new(client)
//!     .get_file("file_id")
//!     .download()
//!     .await?;
//!
//! let created = DriveClient::new(client)
//!     .create_file(File { name: Some("hello.txt".into()), ..Default::default() })
//!     .upload(b"Hello world", "text/plain")
//!     .await?;
//! # Ok(())
//! # }
//! ```

/// Request builders for the Drive API.
pub mod requests;
/// Data types used by the Drive API.
pub mod types;

#[cfg(test)]
mod request_tests;

/// Everything needed to build Drive requests.
pub mod prelude {
    pub use super::requests::*;
    pub use super::types::*;
    pub use crate::auth::client::GoogleClient;
    pub use crate::utils::request::{ApiError, Paginated, SuccessResult};
}
