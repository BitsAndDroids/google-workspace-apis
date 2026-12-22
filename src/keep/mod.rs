//! Google Keep API v1.
//!
//! Supports creating, listing, retrieving and deleting notes, managing note permissions and
//! downloading attachments.
//!
//! Note: the Keep API is only available for Google Workspace (enterprise) accounts.
//!
//! # Examples
//!
//! ```rust
//! use google_workspace_apis::keep::prelude::*;
//!
//! let note = KeepClient::new(&mut client)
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
//! ```

/// Request builders for the Keep API.
pub mod requests;
/// Data types used by the Keep API.
pub mod types;

#[cfg(test)]
mod request_tests;

pub mod prelude {
    pub use super::requests::*;
    pub use super::types::*;
}
