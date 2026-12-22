pub mod requests;
pub mod tasklist;
pub mod types;

/// Everything needed to build Google Tasks requests.
pub mod prelude {
    pub use super::requests::TasksClient;
    pub use super::tasklist::types::{TaskList, TaskLists};
    pub use super::types::*;
    pub use crate::auth::client::GoogleClient;
    pub use crate::utils::request::{ApiError, Paginated, PaginationRequestTrait, SuccessResult};
}

#[cfg(test)]
mod request_tests;
