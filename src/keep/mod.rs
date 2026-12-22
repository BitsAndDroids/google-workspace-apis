//! Google Keep API v1.
//!
//! Supports creating, listing, retrieving and deleting notes, managing note permissions and
//! downloading attachments.
//!
//! Note: the Keep API is only available for Google Workspace (enterprise) accounts.
//!
//! # Examples
//!
//! ```no_run
//! use google_workspace_apis::keep::prelude::*;
//! # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
//!
//! let note = KeepClient::new(client)
//!     .create_note(Note {
//!         title: Some("Groceries".into()),
//!         body: Some(Section {
//!             text: Some(TextContent { text: Some("Milk".into()) }),
//!             ..Default::default()
//!         }),
//!         ..Default::default()
//!     })
//!     .request()
//!     .await?;
//! # Ok(())
//! # }
//! ```

/// Request builders for the Keep API.
pub mod requests;
/// Data types used by the Keep API.
pub mod types;

#[cfg(test)]
mod request_tests;

/// Everything needed to build Keep requests.
pub mod prelude {
    pub use super::requests::*;
    pub use super::types::*;
    pub use crate::auth::client::GoogleClient;
    pub use crate::utils::request::{ApiError, Paginated, SuccessResult};
}
