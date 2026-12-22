//! Google Calendar API v3.
//!
//! Two clients are available:
//!
//! * [`CalendarClient`](crate::calendar::requests::CalendarClient) is generated from Google's discovery document
//!   and covers every resource of the API: ACL rules, the calendar list, calendars, channels,
//!   colors, events, free/busy queries and settings.
//! * [`CalendarEventsClient`](crate::calendar::events::requests::CalendarEventsClient) is a hand-written client
//!   for events with field-level setters, for example `set_summary` and `set_start`.
//!
//! # Examples
//!
//! ```no_run
//! use google_workspace_apis::calendar::prelude::*;
//! # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
//!
//! let calendars = CalendarClient::new(client).list_calendar_list().request_all().await?;
//!
//! let upcoming = CalendarEventsClient::new(client)
//!     .list_events("primary")
//!     .single_events(true)
//!     .order_by(EventOrderBy::StartTime)
//!     .time_min(chrono::Utc::now())
//!     .max_results(10)
//!     .request()
//!     .await?;
//! # Ok(())
//! # }
//! ```

/// Hand-written client and models for calendar events.
pub mod events;
/// Generated request builders for the whole Calendar API.
pub mod requests;
/// Generated data types used by the Calendar API.
pub mod types;

/// Everything needed to build Google Calendar requests.
pub mod prelude {
    pub use super::events::requests::{CalendarEventsClient, EventOrderBy, EventType};
    pub use super::events::types::*;
    pub use super::requests::CalendarClient;
    pub use super::types::*;
    pub use crate::auth::client::GoogleClient;
    pub use crate::utils::request::{
        ApiError, Paginated, PaginationRequestTrait, SuccessResult, TimeRequestTrait,
    };
}
