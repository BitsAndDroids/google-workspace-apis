// Generated from the discovery document; see the module documentation.
#![allow(clippy::too_many_arguments, unused_imports)]
#![allow(
    rustdoc::bare_urls,
    rustdoc::invalid_html_tags,
    rustdoc::broken_intra_doc_links
)]
#![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]
use reqwest::Method;
use serde::{de::DeserializeOwned, Serialize};

use crate::{
    auth::client::GoogleClient,
    utils::{
        path::{encode_path, encode_segment},
        request::{ApiError, Paginated, Request, SuccessResult},
    },
};

#[allow(unused_imports)]
use super::types::*;

pub(crate) const BASE_URL: &str = "https://www.googleapis.com/calendar/v3/";

/// Indicates that the client is not yet initialized with a specific request.
pub struct Uninitialized;

/// Request mode for `calendar.acl.delete`.
pub struct AclDeleteMode;
/// Request mode for `calendar.acl.get`.
pub struct AclGetMode;
/// Request mode for `calendar.acl.insert`.
pub struct AclInsertMode;
/// Request mode for `calendar.acl.list`.
pub struct AclListMode;
/// Request mode for `calendar.acl.patch`.
pub struct AclPatchMode;
/// Request mode for `calendar.acl.update`.
pub struct AclUpdateMode;
/// Request mode for `calendar.acl.watch`.
pub struct AclWatchMode;
/// Request mode for `calendar.calendarList.delete`.
pub struct CalendarListDeleteMode;
/// Request mode for `calendar.calendarList.get`.
pub struct CalendarListGetMode;
/// Request mode for `calendar.calendarList.insert`.
pub struct CalendarListInsertMode;
/// Request mode for `calendar.calendarList.list`.
pub struct CalendarListListMode;
/// Request mode for `calendar.calendarList.patch`.
pub struct CalendarListPatchMode;
/// Request mode for `calendar.calendarList.update`.
pub struct CalendarListUpdateMode;
/// Request mode for `calendar.calendarList.watch`.
pub struct CalendarListWatchMode;
/// Request mode for `calendar.calendars.clear`.
pub struct CalendarsClearMode;
/// Request mode for `calendar.calendars.delete`.
pub struct CalendarsDeleteMode;
/// Request mode for `calendar.calendars.get`.
pub struct CalendarsGetMode;
/// Request mode for `calendar.calendars.insert`.
pub struct CalendarsInsertMode;
/// Request mode for `calendar.calendars.patch`.
pub struct CalendarsPatchMode;
/// Request mode for `calendar.calendars.transferOwnership`.
pub struct CalendarsTransferOwnershipMode;
/// Request mode for `calendar.calendars.update`.
pub struct CalendarsUpdateMode;
/// Request mode for `calendar.channels.stop`.
pub struct ChannelsStopMode;
/// Request mode for `calendar.colors.get`.
pub struct ColorsGetMode;
/// Request mode for `calendar.events.delete`.
pub struct EventsDeleteMode;
/// Request mode for `calendar.events.get`.
pub struct EventsGetMode;
/// Request mode for `calendar.events.import`.
pub struct EventsImportMode;
/// Request mode for `calendar.events.insert`.
pub struct EventsInsertMode;
/// Request mode for `calendar.events.instances`.
pub struct EventsInstancesMode;
/// Request mode for `calendar.events.list`.
pub struct EventsListMode;
/// Request mode for `calendar.events.move`.
pub struct EventsMoveMode;
/// Request mode for `calendar.events.patch`.
pub struct EventsPatchMode;
/// Request mode for `calendar.events.quickAdd`.
pub struct EventsQuickAddMode;
/// Request mode for `calendar.events.update`.
pub struct EventsUpdateMode;
/// Request mode for `calendar.events.watch`.
pub struct EventsWatchMode;
/// Request mode for `calendar.freebusy.query`.
pub struct FreebusyQueryMode;
/// Request mode for `calendar.settings.get`.
pub struct SettingsGetMode;
/// Request mode for `calendar.settings.list`.
pub struct SettingsListMode;
/// Request mode for `calendar.settings.watch`.
pub struct SettingsWatchMode;

/// Client for the Calendar API.
///
/// The generic type parameter `T` determines the request mode, which affects which
/// methods are available. `B` is the type of the request body.
pub struct CalendarClient<'a, T = Uninitialized, B = ()> {
    pub(super) request: Request<'a>,
    pub(super) body: Option<B>,
    _mode: std::marker::PhantomData<T>,
}

impl<'a> CalendarClient<'a, Uninitialized, ()> {
    /// Creates a new client using the provided Google client for authentication.
    pub fn new(client: &'a GoogleClient) -> Self {
        Self {
            request: Request::new(client),
            body: None,
            _mode: std::marker::PhantomData,
        }
    }

    fn into_mode<M, B>(
        self,
        method: Method,
        url: String,
        body: Option<B>,
    ) -> CalendarClient<'a, M, B> {
        let mut builder = CalendarClient {
            request: self.request,
            body,
            _mode: std::marker::PhantomData,
        };
        builder.request.url = url;
        builder.request.method = method;
        builder
    }

    /// Deletes an access control rule.
    ///
    /// `DELETE calendars/{calendarId}/acl/{ruleId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `rule_id` - ACL rule identifier.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .delete_acl_rule("calendar_id", "rule_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_acl_rule(
        self,
        calendar_id: &str,
        rule_id: &str,
    ) -> CalendarClient<'a, AclDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}calendars/{}/acl/{}",
                encode_segment(calendar_id),
                encode_segment(rule_id)
            ),
            None,
        )
    }

    /// Returns an access control rule.
    ///
    /// `GET calendars/{calendarId}/acl/{ruleId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `rule_id` - ACL rule identifier.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .get_acl_rule("calendar_id", "rule_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_acl_rule(
        self,
        calendar_id: &str,
        rule_id: &str,
    ) -> CalendarClient<'a, AclGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}calendars/{}/acl/{}",
                encode_segment(calendar_id),
                encode_segment(rule_id)
            ),
            None,
        )
    }

    /// Creates an access control rule.
    ///
    /// `POST calendars/{calendarId}/acl`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `acl_rule` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .insert_acl_rule("calendar_id", AclRule::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert_acl_rule(
        self,
        calendar_id: &str,
        acl_rule: AclRule,
    ) -> CalendarClient<'a, AclInsertMode, AclRule> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}calendars/{}/acl", encode_segment(calendar_id)),
            Some(acl_rule),
        )
    }

    /// Returns the rules in the access control list for the calendar.
    ///
    /// `GET calendars/{calendarId}/acl`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .list_acl_rules("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_acl_rules(self, calendar_id: &str) -> CalendarClient<'a, AclListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}calendars/{}/acl", encode_segment(calendar_id)),
            None,
        )
    }

    /// Updates an access control rule. This method supports patch semantics.
    ///
    /// `PATCH calendars/{calendarId}/acl/{ruleId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `rule_id` - ACL rule identifier.
    /// * `acl_rule` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .patch_acl_rule("calendar_id", "rule_id", AclRule::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_acl_rule(
        self,
        calendar_id: &str,
        rule_id: &str,
        acl_rule: AclRule,
    ) -> CalendarClient<'a, AclPatchMode, AclRule> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}calendars/{}/acl/{}",
                encode_segment(calendar_id),
                encode_segment(rule_id)
            ),
            Some(acl_rule),
        )
    }

    /// Updates an access control rule.
    ///
    /// `PUT calendars/{calendarId}/acl/{ruleId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `rule_id` - ACL rule identifier.
    /// * `acl_rule` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .update_acl_rule("calendar_id", "rule_id", AclRule::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_acl_rule(
        self,
        calendar_id: &str,
        rule_id: &str,
        acl_rule: AclRule,
    ) -> CalendarClient<'a, AclUpdateMode, AclRule> {
        self.into_mode(
            Method::PUT,
            format!(
                "{BASE_URL}calendars/{}/acl/{}",
                encode_segment(calendar_id),
                encode_segment(rule_id)
            ),
            Some(acl_rule),
        )
    }

    /// Watch for changes to ACL resources.
    ///
    /// `POST calendars/{calendarId}/acl/watch`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .watch_acl("calendar_id", Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn watch_acl(
        self,
        calendar_id: &str,
        channel: Channel,
    ) -> CalendarClient<'a, AclWatchMode, Channel> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}calendars/{}/acl/watch",
                encode_segment(calendar_id)
            ),
            Some(channel),
        )
    }

    /// Removes a calendar from the user's calendar list.
    ///
    /// `DELETE users/me/calendarList/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .delete_calendar_list_entry("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_calendar_list_entry(
        self,
        calendar_id: &str,
    ) -> CalendarClient<'a, CalendarListDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}users/me/calendarList/{}",
                encode_segment(calendar_id)
            ),
            None,
        )
    }

    /// Returns a calendar from the user's calendar list.
    ///
    /// `GET users/me/calendarList/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .get_calendar_list_entry("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_calendar_list_entry(
        self,
        calendar_id: &str,
    ) -> CalendarClient<'a, CalendarListGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}users/me/calendarList/{}",
                encode_segment(calendar_id)
            ),
            None,
        )
    }

    /// Inserts an existing calendar into the user's calendar list.
    ///
    /// `POST users/me/calendarList`
    ///
    /// # Arguments
    ///
    /// * `calendar_list_entry` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .insert_calendar_list_entry(CalendarListEntry::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert_calendar_list_entry(
        self,
        calendar_list_entry: CalendarListEntry,
    ) -> CalendarClient<'a, CalendarListInsertMode, CalendarListEntry> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}users/me/calendarList"),
            Some(calendar_list_entry),
        )
    }

    /// Returns the calendars on the user's calendar list.
    ///
    /// `GET users/me/calendarList`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .list_calendar_list()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_calendar_list(self) -> CalendarClient<'a, CalendarListListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}users/me/calendarList"),
            None,
        )
    }

    /// Updates an existing calendar on the user's calendar list. This method supports patch semantics.
    ///
    /// `PATCH users/me/calendarList/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `calendar_list_entry` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .patch_calendar_list_entry("calendar_id", CalendarListEntry::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_calendar_list_entry(
        self,
        calendar_id: &str,
        calendar_list_entry: CalendarListEntry,
    ) -> CalendarClient<'a, CalendarListPatchMode, CalendarListEntry> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}users/me/calendarList/{}",
                encode_segment(calendar_id)
            ),
            Some(calendar_list_entry),
        )
    }

    /// Updates an existing calendar on the user's calendar list.
    ///
    /// `PUT users/me/calendarList/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `calendar_list_entry` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .update_calendar_list_entry("calendar_id", CalendarListEntry::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_calendar_list_entry(
        self,
        calendar_id: &str,
        calendar_list_entry: CalendarListEntry,
    ) -> CalendarClient<'a, CalendarListUpdateMode, CalendarListEntry> {
        self.into_mode(
            Method::PUT,
            format!(
                "{BASE_URL}users/me/calendarList/{}",
                encode_segment(calendar_id)
            ),
            Some(calendar_list_entry),
        )
    }

    /// Watch for changes to CalendarList resources.
    ///
    /// `POST users/me/calendarList/watch`
    ///
    /// # Arguments
    ///
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .watch_calendar_list(Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn watch_calendar_list(
        self,
        channel: Channel,
    ) -> CalendarClient<'a, CalendarListWatchMode, Channel> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}users/me/calendarList/watch"),
            Some(channel),
        )
    }

    /// Clears a primary calendar. This operation deletes all events associated with the primary calendar of an account.
    ///
    /// `POST calendars/{calendarId}/clear`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .clear_calendar("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn clear_calendar(self, calendar_id: &str) -> CalendarClient<'a, CalendarsClearMode, ()> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}calendars/{}/clear", encode_segment(calendar_id)),
            None,
        )
    }

    /// Deletes a secondary calendar. Use calendars.clear for clearing all events on primary calendars.
    ///
    /// `DELETE calendars/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .delete_calendar("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_calendar(self, calendar_id: &str) -> CalendarClient<'a, CalendarsDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}calendars/{}", encode_segment(calendar_id)),
            None,
        )
    }

    /// Returns metadata for a calendar.
    ///
    /// `GET calendars/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .get_calendar("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_calendar(self, calendar_id: &str) -> CalendarClient<'a, CalendarsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}calendars/{}", encode_segment(calendar_id)),
            None,
        )
    }

    /// Creates a secondary calendar.
    /// The authenticated user for the request is made the data owner of the new calendar.
    ///
    /// Note: We recommend to authenticate as the intended data owner of the calendar. You can use domain-wide delegation of authority to allow applications to act on behalf of a specific user. Don't use a service account for authentication. If you use a service account for authentication, the service account is the data owner, which can lead to unexpected behavior. For example, if a service account is the data owner, data ownership cannot be transferred.
    ///
    /// `POST calendars`
    ///
    /// # Arguments
    ///
    /// * `calendar` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .insert_calendar(Calendar::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert_calendar(
        self,
        calendar: Calendar,
    ) -> CalendarClient<'a, CalendarsInsertMode, Calendar> {
        self.into_mode(Method::POST, format!("{BASE_URL}calendars"), Some(calendar))
    }

    /// Updates metadata for a calendar. This method supports patch semantics.
    ///
    /// `PATCH calendars/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `calendar` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .patch_calendar("calendar_id", Calendar::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_calendar(
        self,
        calendar_id: &str,
        calendar: Calendar,
    ) -> CalendarClient<'a, CalendarsPatchMode, Calendar> {
        self.into_mode(
            Method::PATCH,
            format!("{BASE_URL}calendars/{}", encode_segment(calendar_id)),
            Some(calendar),
        )
    }

    /// Transfers a secondary calendar between users within a Google Workspace organization. Requires user authentication with Manage Calendars administrator privilege, and one of the following authorization scopes:
    /// - https://www.googleapis.com/auth/calendar
    /// - https://www.googleapis.com/auth/calendar.calendars In the request, set useAdminAccess to true. The secondary calendar must be active to be transferred. Transferring disabled or deleted calendars isn't supported.
    ///
    /// `POST calendars/{calendarId}/transferOwnership`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs, call the calendarList.list method.
    /// * `new_data_owner` - The email address of a user who will become the data owner of the calendar.
    /// * `use_admin_access` - When true, the method runs using the user's Google Workspace administrator privileges. The calling user must be a Google Workspace administrator with the Manage Calendars privilege. This method currently only supports admin access, thus only true is accepted for this field.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .transfer_calendar_ownership("calendar_id", "new_data_owner", "use_admin_access")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn transfer_calendar_ownership(
        self,
        calendar_id: &str,
        new_data_owner: &str,
        use_admin_access: &str,
    ) -> CalendarClient<'a, CalendarsTransferOwnershipMode, ()> {
        let mut builder = self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}calendars/{}/transferOwnership",
                encode_segment(calendar_id)
            ),
            None,
        );
        builder.request.set_param("newDataOwner", new_data_owner);
        builder
            .request
            .set_param("useAdminAccess", use_admin_access);
        builder
    }

    /// Updates metadata for a calendar.
    ///
    /// `PUT calendars/{calendarId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `calendar` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .update_calendar("calendar_id", Calendar::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_calendar(
        self,
        calendar_id: &str,
        calendar: Calendar,
    ) -> CalendarClient<'a, CalendarsUpdateMode, Calendar> {
        self.into_mode(
            Method::PUT,
            format!("{BASE_URL}calendars/{}", encode_segment(calendar_id)),
            Some(calendar),
        )
    }

    /// Stop watching resources through this channel
    ///
    /// `POST channels/stop`
    ///
    /// # Arguments
    ///
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .stop_channel(Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn stop_channel(self, channel: Channel) -> CalendarClient<'a, ChannelsStopMode, Channel> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}channels/stop"),
            Some(channel),
        )
    }

    /// Returns the color definitions for calendars and events.
    ///
    /// `GET colors`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .get_colors()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_colors(self) -> CalendarClient<'a, ColorsGetMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}colors"), None)
    }

    /// Deletes an event.
    ///
    /// `DELETE calendars/{calendarId}/events/{eventId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event_id` - Event identifier.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .delete_event("calendar_id", "event_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_event(
        self,
        calendar_id: &str,
        event_id: &str,
    ) -> CalendarClient<'a, EventsDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}calendars/{}/events/{}",
                encode_segment(calendar_id),
                encode_segment(event_id)
            ),
            None,
        )
    }

    /// Returns an event based on its Google Calendar ID. To retrieve an event using its iCalendar ID, call the events.list method using the iCalUID parameter.
    ///
    /// `GET calendars/{calendarId}/events/{eventId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event_id` - Event identifier.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .get_event("calendar_id", "event_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_event(
        self,
        calendar_id: &str,
        event_id: &str,
    ) -> CalendarClient<'a, EventsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}calendars/{}/events/{}",
                encode_segment(calendar_id),
                encode_segment(event_id)
            ),
            None,
        )
    }

    /// Imports an event. This operation is used to add a private copy of an existing event to a calendar. Only events with an eventType of default may be imported.
    /// Deprecated behavior: If a non-default event is imported, its type will be changed to default and any event-type-specific properties it may have will be dropped.
    ///
    /// `POST calendars/{calendarId}/events/import`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .import_event("calendar_id", Event::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn import_event(
        self,
        calendar_id: &str,
        event: Event,
    ) -> CalendarClient<'a, EventsImportMode, Event> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}calendars/{}/events/import",
                encode_segment(calendar_id)
            ),
            Some(event),
        )
    }

    /// Creates an event.
    ///
    /// `POST calendars/{calendarId}/events`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .insert_event("calendar_id", Event::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert_event(
        self,
        calendar_id: &str,
        event: Event,
    ) -> CalendarClient<'a, EventsInsertMode, Event> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}calendars/{}/events", encode_segment(calendar_id)),
            Some(event),
        )
    }

    /// Returns instances of the specified recurring event.
    ///
    /// `GET calendars/{calendarId}/events/{eventId}/instances`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event_id` - Recurring event identifier.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .list_event_instances("calendar_id", "event_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_event_instances(
        self,
        calendar_id: &str,
        event_id: &str,
    ) -> CalendarClient<'a, EventsInstancesMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}calendars/{}/events/{}/instances",
                encode_segment(calendar_id),
                encode_segment(event_id)
            ),
            None,
        )
    }

    /// Returns events on the specified calendar.
    ///
    /// `GET calendars/{calendarId}/events`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .list_events("calendar_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_events(self, calendar_id: &str) -> CalendarClient<'a, EventsListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}calendars/{}/events", encode_segment(calendar_id)),
            None,
        )
    }

    /// Moves an event to another calendar, i.e. changes an event's organizer. Note that only default events can be moved; birthday, focusTime, fromGmail, outOfOffice and workingLocation events cannot be moved.
    ///
    /// `POST calendars/{calendarId}/events/{eventId}/move`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier of the source calendar where the event currently is on.
    /// * `event_id` - Event identifier.
    /// * `destination` - Calendar identifier of the target calendar where the event is to be moved to.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .move_event("calendar_id", "event_id", "destination")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn move_event(
        self,
        calendar_id: &str,
        event_id: &str,
        destination: &str,
    ) -> CalendarClient<'a, EventsMoveMode, ()> {
        let mut builder = self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}calendars/{}/events/{}/move",
                encode_segment(calendar_id),
                encode_segment(event_id)
            ),
            None,
        );
        builder.request.set_param("destination", destination);
        builder
    }

    /// Updates an event. This method supports patch semantics.
    ///
    /// `PATCH calendars/{calendarId}/events/{eventId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event_id` - Event identifier.
    /// * `event` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .patch_event("calendar_id", "event_id", Event::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_event(
        self,
        calendar_id: &str,
        event_id: &str,
        event: Event,
    ) -> CalendarClient<'a, EventsPatchMode, Event> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}calendars/{}/events/{}",
                encode_segment(calendar_id),
                encode_segment(event_id)
            ),
            Some(event),
        )
    }

    /// Creates an event based on a simple text string.
    ///
    /// `POST calendars/{calendarId}/events/quickAdd`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `text` - The text describing the event to be created.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .quick_add_event("calendar_id", "text")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn quick_add_event(
        self,
        calendar_id: &str,
        text: &str,
    ) -> CalendarClient<'a, EventsQuickAddMode, ()> {
        let mut builder = self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}calendars/{}/events/quickAdd",
                encode_segment(calendar_id)
            ),
            None,
        );
        builder.request.set_param("text", text);
        builder
    }

    /// Updates an event.
    ///
    /// `PUT calendars/{calendarId}/events/{eventId}`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `event_id` - Event identifier.
    /// * `event` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .update_event("calendar_id", "event_id", Event::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_event(
        self,
        calendar_id: &str,
        event_id: &str,
        event: Event,
    ) -> CalendarClient<'a, EventsUpdateMode, Event> {
        self.into_mode(
            Method::PUT,
            format!(
                "{BASE_URL}calendars/{}/events/{}",
                encode_segment(calendar_id),
                encode_segment(event_id)
            ),
            Some(event),
        )
    }

    /// Watch for changes to Events resources.
    ///
    /// `POST calendars/{calendarId}/events/watch`
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - Calendar identifier. To retrieve calendar IDs call the calendarList.list method. If you want to access the primary calendar of the currently logged in user, use the "primary" keyword.
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .watch_events("calendar_id", Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn watch_events(
        self,
        calendar_id: &str,
        channel: Channel,
    ) -> CalendarClient<'a, EventsWatchMode, Channel> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}calendars/{}/events/watch",
                encode_segment(calendar_id)
            ),
            Some(channel),
        )
    }

    /// Returns free/busy information for a set of calendars.
    ///
    /// `POST freeBusy`
    ///
    /// # Arguments
    ///
    /// * `free_busy_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .query_free_busy(FreeBusyRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn query_free_busy(
        self,
        free_busy_request: FreeBusyRequest,
    ) -> CalendarClient<'a, FreebusyQueryMode, FreeBusyRequest> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}freeBusy"),
            Some(free_busy_request),
        )
    }

    /// Returns a single user setting.
    ///
    /// `GET users/me/settings/{setting}`
    ///
    /// # Arguments
    ///
    /// * `setting` - The id of the user setting.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .get_setting("setting")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_setting(self, setting: &str) -> CalendarClient<'a, SettingsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}users/me/settings/{}", encode_segment(setting)),
            None,
        )
    }

    /// Returns all user settings for the authenticated user.
    ///
    /// `GET users/me/settings`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .list_settings()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_settings(self) -> CalendarClient<'a, SettingsListMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}users/me/settings"), None)
    }

    /// Watch for changes to Settings resources.
    ///
    /// `POST users/me/settings/watch`
    ///
    /// # Arguments
    ///
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = CalendarClient::new(client)
    ///     .watch_settings(Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn watch_settings(
        self,
        channel: Channel,
    ) -> CalendarClient<'a, SettingsWatchMode, Channel> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}users/me/settings/watch"),
            Some(channel),
        )
    }
}

impl<'a, T, B: Serialize> CalendarClient<'a, T, B> {
    /// Selector specifying which fields to include in a partial response,
    /// for example `"id,name"` or `"*"` for all fields.
    pub fn fields(mut self, fields: &str) -> Self {
        self.request.set_param("fields", fields);
        self
    }

    /// Returns a mutable reference to the request body, if the request has one.
    pub fn body_mut(&mut self) -> Option<&mut B> {
        self.body.as_mut()
    }

    pub(super) async fn execute<R: DeserializeOwned>(
        mut self,
    ) -> Result<SuccessResult<R>, ApiError> {
        if let Some(body) = &self.body {
            self.request.set_json_body(body)?;
        }
        self.request.execute().await
    }

    #[allow(dead_code)]
    pub(super) async fn execute_bytes(mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        if let Some(body) = &self.body {
            self.request.set_json_body(body)?;
        }
        self.request.execute_bytes().await
    }
}

impl<'a> CalendarClient<'a, AclDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, AclGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<AclRule>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, AclInsertMode, AclRule> {
    /// Whether to send notifications about the calendar sharing change. Optional. The default is True.
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<AclRule>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, AclListMode, ()> {
    /// Maximum number of entries returned on one result page. By default the value is 100 entries. The page size can never be larger than 250 entries. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Whether to include deleted ACLs in the result. Deleted ACLs are represented by role equal to "none". Deleted ACLs will always be included if syncToken is provided. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then. All entries deleted since the previous list request will always be in the result set and it is not allowed to set showDeleted to False.
    /// If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Acl>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<Acl as Paginated>::Item>, ApiError> {
        self.request.execute_all::<Acl>().await
    }
}

impl<'a> CalendarClient<'a, AclPatchMode, AclRule> {
    /// Whether to send notifications about the calendar sharing change. Note that there are no notifications on access removal. Optional. The default is True.
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<AclRule>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, AclUpdateMode, AclRule> {
    /// Whether to send notifications about the calendar sharing change. Note that there are no notifications on access removal. Optional. The default is True.
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<AclRule>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, AclWatchMode, Channel> {
    /// Maximum number of entries returned on one result page. By default the value is 100 entries. The page size can never be larger than 250 entries. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Whether to include deleted ACLs in the result. Deleted ACLs are represented by role equal to "none". Deleted ACLs will always be included if syncToken is provided. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then. All entries deleted since the previous list request will always be in the result set and it is not allowed to set showDeleted to False.
    /// If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Channel>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarListDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarListGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<CalendarListEntry>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarListInsertMode, CalendarListEntry> {
    /// Whether to use the foregroundColor and backgroundColor fields to write the calendar colors (RGB). If this feature is used, the index-based colorId field will be set to the best matching option automatically. Optional. The default is False.
    pub fn color_rgb_format(mut self, value: bool) -> Self {
        self.request.set_param("colorRgbFormat", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<CalendarListEntry>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarListListMode, ()> {
    /// Maximum number of entries returned on one result page. By default the value is 100 entries. The page size can never be larger than 250 entries. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// The minimum access role for the user in the returned entries. Optional. The default is no restriction.
    ///
    /// Possible values:
    /// * `freeBusyReader` - The user can read free/busy information.
    /// * `owner` - The user can read and modify events and access control lists.
    /// * `reader` - The user can read events that are not private.
    /// * `writer` - The user can read and modify events.
    /// * `writerWithoutPrivateAccess` - The user can read and modify events that aren't private. The user can read free/busy information about private events. The user can't modify private events.
    pub fn min_access_role(mut self, value: &str) -> Self {
        self.request.set_param("minAccessRole", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Whether to include deleted calendar list entries in the result. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Whether to show hidden entries. Optional. The default is False.
    pub fn show_hidden(mut self, value: bool) -> Self {
        self.request.set_param("showHidden", value);
        self
    }

    /// Whether to show only entries for calendars from the organization. This parameter is only applicable to Google Workspace users. Optional. The default is False.
    pub fn show_own_organization_only(mut self, value: bool) -> Self {
        self.request.set_param("showOwnOrganizationOnly", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then. If only read-only fields such as calendar properties or ACLs have changed, the entry won't be returned. All entries deleted and hidden since the previous list request will always be in the result set and it is not allowed to set showDeleted neither showHidden to False.
    /// To ensure client state consistency minAccessRole and showOwnOrganizationOnly query parameters cannot be specified together with nextSyncToken.
    /// If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<CalendarList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<CalendarList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<CalendarList>().await
    }
}

impl<'a> CalendarClient<'a, CalendarListPatchMode, CalendarListEntry> {
    /// Whether to use the foregroundColor and backgroundColor fields to write the calendar colors (RGB). If this feature is used, the index-based colorId field will be set to the best matching option automatically. Optional. The default is False.
    pub fn color_rgb_format(mut self, value: bool) -> Self {
        self.request.set_param("colorRgbFormat", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<CalendarListEntry>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarListUpdateMode, CalendarListEntry> {
    /// Whether to use the foregroundColor and backgroundColor fields to write the calendar colors (RGB). If this feature is used, the index-based colorId field will be set to the best matching option automatically. Optional. The default is False.
    pub fn color_rgb_format(mut self, value: bool) -> Self {
        self.request.set_param("colorRgbFormat", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<CalendarListEntry>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarListWatchMode, Channel> {
    /// Maximum number of entries returned on one result page. By default the value is 100 entries. The page size can never be larger than 250 entries. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// The minimum access role for the user in the returned entries. Optional. The default is no restriction.
    ///
    /// Possible values:
    /// * `freeBusyReader` - The user can read free/busy information.
    /// * `owner` - The user can read and modify events and access control lists.
    /// * `reader` - The user can read events that are not private.
    /// * `writer` - The user can read and modify events.
    /// * `writerWithoutPrivateAccess` - The user can read and modify events that aren't private. The user can read free/busy information about private events. The user can't modify private events.
    pub fn min_access_role(mut self, value: &str) -> Self {
        self.request.set_param("minAccessRole", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Whether to include deleted calendar list entries in the result. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Whether to show hidden entries. Optional. The default is False.
    pub fn show_hidden(mut self, value: bool) -> Self {
        self.request.set_param("showHidden", value);
        self
    }

    /// Whether to show only entries for calendars from the organization. This parameter is only applicable to Google Workspace users. Optional. The default is False.
    pub fn show_own_organization_only(mut self, value: bool) -> Self {
        self.request.set_param("showOwnOrganizationOnly", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then. If only read-only fields such as calendar properties or ACLs have changed, the entry won't be returned. All entries deleted and hidden since the previous list request will always be in the result set and it is not allowed to set showDeleted neither showHidden to False.
    /// To ensure client state consistency minAccessRole and showOwnOrganizationOnly query parameters cannot be specified together with nextSyncToken.
    /// If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Channel>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsClearMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Calendar>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsInsertMode, Calendar> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Calendar>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsPatchMode, Calendar> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Calendar>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsTransferOwnershipMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, CalendarsUpdateMode, Calendar> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Calendar>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, ChannelsStopMode, Channel> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, ColorsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Colors>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsDeleteMode, ()> {
    /// Deprecated. Please use sendUpdates instead.
    ///
    /// Whether to send notifications about the deletion of the event. Note that some emails might still be sent even if you set the value to false. The default is false.
    #[deprecated]
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Guests who should receive notifications about the deletion of the event. The default is externalOnly.
    ///
    /// Possible values:
    /// * `all` - Notifications are sent to all guests.
    /// * `externalOnly` - Notifications are sent to non-Google Calendar guests only.
    /// * `none` - No notifications are sent. For calendar migration tasks, consider using the Events.import method instead.
    pub fn send_updates(mut self, value: &str) -> Self {
        self.request.set_param("sendUpdates", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsGetMode, ()> {
    /// Deprecated and ignored. A value will always be returned in the email field for the organizer, creator and attendees, even if no real email address is available (i.e. a generated, non-working value will be provided).
    #[deprecated]
    pub fn always_include_email(mut self, value: bool) -> Self {
        self.request.set_param("alwaysIncludeEmail", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Time zone used in the response. Optional. The default is the time zone of the calendar.
    pub fn time_zone(mut self, value: &str) -> Self {
        self.request.set_param("timeZone", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsImportMode, Event> {
    /// Version number of conference data supported by the API client. Version 0 assumes no conference data support and ignores conference data in the event's body. Version 1 enables support for copying of ConferenceData as well as for creating new conferences using the createRequest field of conferenceData. The default is 0.
    pub fn conference_data_version(mut self, value: i32) -> Self {
        self.request.set_param("conferenceDataVersion", value);
        self
    }

    /// Version number of the event label feature supported by the API client. Version 0 assumes no event label support and processes the colorId field for color management. Version 1 enables support for event labels, and processes the eventLabelId in the event's body. In this case, the colorId field is ignored. The default is 0.
    pub fn event_label_version(mut self, value: i32) -> Self {
        self.request.set_param("eventLabelVersion", value);
        self
    }

    /// Whether API client performing operation supports event attachments. Optional. The default is False.
    pub fn supports_attachments(mut self, value: bool) -> Self {
        self.request.set_param("supportsAttachments", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsInsertMode, Event> {
    /// Version number of conference data supported by the API client. Version 0 assumes no conference data support and ignores conference data in the event's body. Version 1 enables support for copying of ConferenceData as well as for creating new conferences using the createRequest field of conferenceData. The default is 0.
    pub fn conference_data_version(mut self, value: i32) -> Self {
        self.request.set_param("conferenceDataVersion", value);
        self
    }

    /// Version number of the event label feature supported by the API client. Version 0 assumes no event label support and processes the colorId field for color management. Version 1 enables support for event labels, and processes the eventLabelId in the event's body. In this case, the colorId field is ignored. The default is 0.
    pub fn event_label_version(mut self, value: i32) -> Self {
        self.request.set_param("eventLabelVersion", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Deprecated. Please use sendUpdates instead.
    ///
    /// Whether to send notifications about the creation of the new event. Note that some emails might still be sent even if you set the value to false. The default is false.
    #[deprecated]
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Guests who should receive notifications about the creation of the new event. The default is externalOnly.
    ///
    /// Possible values:
    /// * `all` - Notifications are sent to all guests.
    /// * `externalOnly` - Notifications are sent to non-Google Calendar guests only.
    /// * `none` - No notifications are sent. Warning: Using the value none can have significant adverse effects, including events not syncing to external calendars or events being lost altogether for some users. For calendar migration tasks, consider using the events.import method instead.
    pub fn send_updates(mut self, value: &str) -> Self {
        self.request.set_param("sendUpdates", value);
        self
    }

    /// Whether API client performing operation supports event attachments. Optional. The default is False.
    pub fn supports_attachments(mut self, value: bool) -> Self {
        self.request.set_param("supportsAttachments", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsInstancesMode, ()> {
    /// Deprecated and ignored. A value will always be returned in the email field for the organizer, creator and attendees, even if no real email address is available (i.e. a generated, non-working value will be provided).
    #[deprecated]
    pub fn always_include_email(mut self, value: bool) -> Self {
        self.request.set_param("alwaysIncludeEmail", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Maximum number of events returned on one result page. By default the value is 250 events. The page size can never be larger than 2500 events. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// The original start time of the instance in the result. Optional.
    pub fn original_start(mut self, value: &str) -> Self {
        self.request.set_param("originalStart", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Whether to include deleted events (with status equals "cancelled") in the result. Cancelled instances of recurring events will still be included if singleEvents is False. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Upper bound (exclusive) for an event's start time to filter by. Optional. The default is not to filter by start time. Must be an RFC3339 timestamp with mandatory time zone offset.
    pub fn time_max(mut self, value: &str) -> Self {
        self.request.set_param("timeMax", value);
        self
    }

    /// Lower bound (inclusive) for an event's end time to filter by. Optional. The default is not to filter by end time. Must be an RFC3339 timestamp with mandatory time zone offset.
    pub fn time_min(mut self, value: &str) -> Self {
        self.request.set_param("timeMin", value);
        self
    }

    /// Time zone used in the response. Optional. The default is the time zone of the calendar.
    pub fn time_zone(mut self, value: &str) -> Self {
        self.request.set_param("timeZone", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<EventList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<EventList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<EventList>().await
    }
}

impl<'a> CalendarClient<'a, EventsListMode, ()> {
    /// Deprecated and ignored.
    #[deprecated]
    pub fn always_include_email(mut self, value: bool) -> Self {
        self.request.set_param("alwaysIncludeEmail", value);
        self
    }

    /// Event types to return. Optional. This parameter can be repeated multiple times to return events of different types. If unset, returns all event types.
    ///
    /// Possible values:
    /// * `birthday` - Special all-day events with an annual recurrence.
    /// * `default` - Regular events.
    /// * `focusTime` - Focus time events.
    /// * `fromGmail` - Events from Gmail.
    /// * `outOfOffice` - Out of office events.
    /// * `workingLocation` - Working location events.
    ///
    /// Can be called multiple times to add multiple values.
    pub fn event_types(mut self, value: &str) -> Self {
        self.request.add_repeated_param("eventTypes", value);
        self
    }

    /// Specifies an event ID in the iCalendar format to be provided in the response. Optional. Use this if you want to search for an event by its iCalendar ID.
    pub fn i_cal_uid(mut self, value: &str) -> Self {
        self.request.set_param("iCalUID", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Maximum number of events returned on one result page. The number of events in the resulting page may be less than this value, or none at all, even if there are more events matching the query. Incomplete pages can be detected by a non-empty nextPageToken field in the response. By default the value is 250 events. The page size can never be larger than 2500 events. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// The order of the events returned in the result. Optional. The default is an unspecified, stable order.
    ///
    /// Possible values:
    /// * `startTime` - Order by the start date/time (ascending). This is only available when querying single events (i.e. the parameter singleEvents is True)
    /// * `updated` - Order by last modification time (ascending).
    pub fn order_by(mut self, value: &str) -> Self {
        self.request.set_param("orderBy", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Extended properties constraint specified as propertyName=value. Matches only private properties. This parameter might be repeated multiple times to return events that match all given constraints.
    ///
    /// Can be called multiple times to add multiple values.
    pub fn private_extended_property(mut self, value: &str) -> Self {
        self.request
            .add_repeated_param("privateExtendedProperty", value);
        self
    }

    /// Free text search terms to find events that match these terms in the following fields:
    ///
    /// - summary
    /// - description
    /// - location
    /// - attendee's displayName
    /// - attendee's email
    /// - organizer's displayName
    /// - organizer's email
    /// - workingLocationProperties.officeLocation.buildingId
    /// - workingLocationProperties.officeLocation.deskId
    /// - workingLocationProperties.officeLocation.label
    /// - workingLocationProperties.customLocation.label
    /// These search terms also match predefined keywords against all display title translations of working location, out-of-office, and focus-time events. For example, searching for "Office" or "Bureau" returns working location events of type officeLocation, whereas searching for "Out of office" or "Abwesend" returns out-of-office events. Optional.
    pub fn query(mut self, value: &str) -> Self {
        self.request.set_param("q", value);
        self
    }

    /// Extended properties constraint specified as propertyName=value. Matches only shared properties. This parameter might be repeated multiple times to return events that match all given constraints.
    ///
    /// Can be called multiple times to add multiple values.
    pub fn shared_extended_property(mut self, value: &str) -> Self {
        self.request
            .add_repeated_param("sharedExtendedProperty", value);
        self
    }

    /// Whether to include deleted events (with status equals "cancelled") in the result. Cancelled instances of recurring events (but not the underlying recurring event) will still be included if showDeleted and singleEvents are both False. If showDeleted and singleEvents are both True, only single instances of deleted events (but not the underlying recurring events) are returned. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Whether to include hidden invitations in the result. Optional. The default is False.
    pub fn show_hidden_invitations(mut self, value: bool) -> Self {
        self.request.set_param("showHiddenInvitations", value);
        self
    }

    /// Whether to expand recurring events into instances and only return single one-off events and instances of recurring events, but not the underlying recurring events themselves. Optional. The default is False.
    pub fn single_events(mut self, value: bool) -> Self {
        self.request.set_param("singleEvents", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then. All events deleted since the previous list request will always be in the result set and it is not allowed to set showDeleted to False.
    /// There are several query parameters that cannot be specified together with nextSyncToken to ensure consistency of the client state.
    ///
    /// These are:
    /// - iCalUID
    /// - orderBy
    /// - privateExtendedProperty
    /// - q
    /// - sharedExtendedProperty
    /// - timeMin
    /// - timeMax
    /// - updatedMin All other query parameters should be the same as for the initial synchronization to avoid undefined behavior. If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Upper bound (exclusive) for an event's start time to filter by. Optional. The default is not to filter by start time. Must be an RFC3339 timestamp with mandatory time zone offset, for example, 2011-06-03T10:00:00-07:00, 2011-06-03T10:00:00Z. Milliseconds may be provided but are ignored. If timeMin is set, timeMax must be greater than timeMin.
    pub fn time_max(mut self, value: &str) -> Self {
        self.request.set_param("timeMax", value);
        self
    }

    /// Lower bound (exclusive) for an event's end time to filter by. Optional. The default is not to filter by end time. Must be an RFC3339 timestamp with mandatory time zone offset, for example, 2011-06-03T10:00:00-07:00, 2011-06-03T10:00:00Z. Milliseconds may be provided but are ignored. If timeMax is set, timeMin must be smaller than timeMax.
    pub fn time_min(mut self, value: &str) -> Self {
        self.request.set_param("timeMin", value);
        self
    }

    /// Time zone used in the response. Optional. The default is the time zone of the calendar.
    pub fn time_zone(mut self, value: &str) -> Self {
        self.request.set_param("timeZone", value);
        self
    }

    /// Lower bound for an event's last modification time (as a RFC3339 timestamp) to filter by. When specified, entries deleted since this time will always be included regardless of showDeleted. Optional. The default is not to filter by last modification time.
    pub fn updated_min(mut self, value: &str) -> Self {
        self.request.set_param("updatedMin", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<EventList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<EventList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<EventList>().await
    }
}

impl<'a> CalendarClient<'a, EventsMoveMode, ()> {
    /// Deprecated. Please use sendUpdates instead.
    ///
    /// Whether to send notifications about the change of the event's organizer. Note that some emails might still be sent even if you set the value to false. The default is false.
    #[deprecated]
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Guests who should receive notifications about the change of the event's organizer. The default is externalOnly.
    ///
    /// Possible values:
    /// * `all` - Notifications are sent to all guests.
    /// * `externalOnly` - Notifications are sent to non-Google Calendar guests only.
    /// * `none` - No notifications are sent. For calendar migration tasks, consider using the Events.import method instead.
    pub fn send_updates(mut self, value: &str) -> Self {
        self.request.set_param("sendUpdates", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsPatchMode, Event> {
    /// Deprecated and ignored. A value will always be returned in the email field for the organizer, creator and attendees, even if no real email address is available (i.e. a generated, non-working value will be provided).
    #[deprecated]
    pub fn always_include_email(mut self, value: bool) -> Self {
        self.request.set_param("alwaysIncludeEmail", value);
        self
    }

    /// Version number of conference data supported by the API client. Version 0 assumes no conference data support and ignores conference data in the event's body. Version 1 enables support for copying of ConferenceData as well as for creating new conferences using the createRequest field of conferenceData. The default is 0.
    pub fn conference_data_version(mut self, value: i32) -> Self {
        self.request.set_param("conferenceDataVersion", value);
        self
    }

    /// Version number of the event label feature supported by the API client. Version 0 assumes no event label support and processes the colorId field for color management. Version 1 enables support for event labels, and processes the eventLabelId in the event's body. In this case, the colorId field is ignored. The default is 0.
    pub fn event_label_version(mut self, value: i32) -> Self {
        self.request.set_param("eventLabelVersion", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Deprecated. Please use sendUpdates instead.
    ///
    /// Whether to send notifications about the event update (for example, description changes, etc.). Note that some emails might still be sent even if you set the value to false. The default is false.
    #[deprecated]
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Guests who should receive notifications about the event update (for example, title changes, etc.). The default is externalOnly.
    ///
    /// Possible values:
    /// * `all` - Notifications are sent to all guests.
    /// * `externalOnly` - Notifications are sent to non-Google Calendar guests only.
    /// * `none` - No notifications are sent. For calendar migration tasks, consider using the Events.import method instead.
    pub fn send_updates(mut self, value: &str) -> Self {
        self.request.set_param("sendUpdates", value);
        self
    }

    /// Whether API client performing operation supports event attachments. Optional. The default is False.
    pub fn supports_attachments(mut self, value: bool) -> Self {
        self.request.set_param("supportsAttachments", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsQuickAddMode, ()> {
    /// Deprecated. Please use sendUpdates instead.
    ///
    /// Whether to send notifications about the creation of the event. Note that some emails might still be sent even if you set the value to false. The default is false.
    #[deprecated]
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Guests who should receive notifications about the creation of the new event. The default is externalOnly.
    ///
    /// Possible values:
    /// * `all` - Notifications are sent to all guests.
    /// * `externalOnly` - Notifications are sent to non-Google Calendar guests only.
    /// * `none` - No notifications are sent. For calendar migration tasks, consider using the Events.import method instead.
    pub fn send_updates(mut self, value: &str) -> Self {
        self.request.set_param("sendUpdates", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsUpdateMode, Event> {
    /// Deprecated and ignored. A value will always be returned in the email field for the organizer, creator and attendees, even if no real email address is available (i.e. a generated, non-working value will be provided).
    #[deprecated]
    pub fn always_include_email(mut self, value: bool) -> Self {
        self.request.set_param("alwaysIncludeEmail", value);
        self
    }

    /// Version number of conference data supported by the API client. Version 0 assumes no conference data support and ignores conference data in the event's body. Version 1 enables support for copying of ConferenceData as well as for creating new conferences using the createRequest field of conferenceData. The default is 0.
    pub fn conference_data_version(mut self, value: i32) -> Self {
        self.request.set_param("conferenceDataVersion", value);
        self
    }

    /// Version number of the event label feature supported by the API client. Version 0 assumes no event label support and processes the colorId field for color management. Version 1 enables support for event labels, and processes the eventLabelId in the event's body. In this case, the colorId field is ignored. The default is 0.
    pub fn event_label_version(mut self, value: i32) -> Self {
        self.request.set_param("eventLabelVersion", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Deprecated. Please use sendUpdates instead.
    ///
    /// Whether to send notifications about the event update (for example, description changes, etc.). Note that some emails might still be sent even if you set the value to false. The default is false.
    #[deprecated]
    pub fn send_notifications(mut self, value: bool) -> Self {
        self.request.set_param("sendNotifications", value);
        self
    }

    /// Guests who should receive notifications about the event update (for example, title changes, etc.). The default is externalOnly.
    ///
    /// Possible values:
    /// * `all` - Notifications are sent to all guests.
    /// * `externalOnly` - Notifications are sent to non-Google Calendar guests only.
    /// * `none` - No notifications are sent. For calendar migration tasks, consider using the Events.import method instead.
    pub fn send_updates(mut self, value: &str) -> Self {
        self.request.set_param("sendUpdates", value);
        self
    }

    /// Whether API client performing operation supports event attachments. Optional. The default is False.
    pub fn supports_attachments(mut self, value: bool) -> Self {
        self.request.set_param("supportsAttachments", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, EventsWatchMode, Channel> {
    /// Deprecated and ignored.
    #[deprecated]
    pub fn always_include_email(mut self, value: bool) -> Self {
        self.request.set_param("alwaysIncludeEmail", value);
        self
    }

    /// Event types to return. Optional. This parameter can be repeated multiple times to return events of different types. If unset, returns all event types.
    ///
    /// Possible values:
    /// * `birthday` - Special all-day events with an annual recurrence.
    /// * `default` - Regular events.
    /// * `focusTime` - Focus time events.
    /// * `fromGmail` - Events from Gmail.
    /// * `outOfOffice` - Out of office events.
    /// * `workingLocation` - Working location events.
    ///
    /// Can be called multiple times to add multiple values.
    pub fn event_types(mut self, value: &str) -> Self {
        self.request.add_repeated_param("eventTypes", value);
        self
    }

    /// Specifies an event ID in the iCalendar format to be provided in the response. Optional. Use this if you want to search for an event by its iCalendar ID.
    pub fn i_cal_uid(mut self, value: &str) -> Self {
        self.request.set_param("iCalUID", value);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more than the specified number of attendees, only the participant is returned. Optional.
    pub fn max_attendees(mut self, value: i32) -> Self {
        self.request.set_param("maxAttendees", value);
        self
    }

    /// Maximum number of events returned on one result page. The number of events in the resulting page may be less than this value, or none at all, even if there are more events matching the query. Incomplete pages can be detected by a non-empty nextPageToken field in the response. By default the value is 250 events. The page size can never be larger than 2500 events. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// The order of the events returned in the result. Optional. The default is an unspecified, stable order.
    ///
    /// Possible values:
    /// * `startTime` - Order by the start date/time (ascending). This is only available when querying single events (i.e. the parameter singleEvents is True)
    /// * `updated` - Order by last modification time (ascending).
    pub fn order_by(mut self, value: &str) -> Self {
        self.request.set_param("orderBy", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Extended properties constraint specified as propertyName=value. Matches only private properties. This parameter might be repeated multiple times to return events that match all given constraints.
    ///
    /// Can be called multiple times to add multiple values.
    pub fn private_extended_property(mut self, value: &str) -> Self {
        self.request
            .add_repeated_param("privateExtendedProperty", value);
        self
    }

    /// Free text search terms to find events that match these terms in the following fields:
    ///
    /// - summary
    /// - description
    /// - location
    /// - attendee's displayName
    /// - attendee's email
    /// - organizer's displayName
    /// - organizer's email
    /// - workingLocationProperties.officeLocation.buildingId
    /// - workingLocationProperties.officeLocation.deskId
    /// - workingLocationProperties.officeLocation.label
    /// - workingLocationProperties.customLocation.label
    /// These search terms also match predefined keywords against all display title translations of working location, out-of-office, and focus-time events. For example, searching for "Office" or "Bureau" returns working location events of type officeLocation, whereas searching for "Out of office" or "Abwesend" returns out-of-office events. Optional.
    pub fn query(mut self, value: &str) -> Self {
        self.request.set_param("q", value);
        self
    }

    /// Extended properties constraint specified as propertyName=value. Matches only shared properties. This parameter might be repeated multiple times to return events that match all given constraints.
    ///
    /// Can be called multiple times to add multiple values.
    pub fn shared_extended_property(mut self, value: &str) -> Self {
        self.request
            .add_repeated_param("sharedExtendedProperty", value);
        self
    }

    /// Whether to include deleted events (with status equals "cancelled") in the result. Cancelled instances of recurring events (but not the underlying recurring event) will still be included if showDeleted and singleEvents are both False. If showDeleted and singleEvents are both True, only single instances of deleted events (but not the underlying recurring events) are returned. Optional. The default is False.
    pub fn show_deleted(mut self, value: bool) -> Self {
        self.request.set_param("showDeleted", value);
        self
    }

    /// Whether to include hidden invitations in the result. Optional. The default is False.
    pub fn show_hidden_invitations(mut self, value: bool) -> Self {
        self.request.set_param("showHiddenInvitations", value);
        self
    }

    /// Whether to expand recurring events into instances and only return single one-off events and instances of recurring events, but not the underlying recurring events themselves. Optional. The default is False.
    pub fn single_events(mut self, value: bool) -> Self {
        self.request.set_param("singleEvents", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then. All events deleted since the previous list request will always be in the result set and it is not allowed to set showDeleted to False.
    /// There are several query parameters that cannot be specified together with nextSyncToken to ensure consistency of the client state.
    ///
    /// These are:
    /// - iCalUID
    /// - orderBy
    /// - privateExtendedProperty
    /// - q
    /// - sharedExtendedProperty
    /// - timeMin
    /// - timeMax
    /// - updatedMin All other query parameters should be the same as for the initial synchronization to avoid undefined behavior. If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Upper bound (exclusive) for an event's start time to filter by. Optional. The default is not to filter by start time. Must be an RFC3339 timestamp with mandatory time zone offset, for example, 2011-06-03T10:00:00-07:00, 2011-06-03T10:00:00Z. Milliseconds may be provided but are ignored. If timeMin is set, timeMax must be greater than timeMin.
    pub fn time_max(mut self, value: &str) -> Self {
        self.request.set_param("timeMax", value);
        self
    }

    /// Lower bound (exclusive) for an event's end time to filter by. Optional. The default is not to filter by end time. Must be an RFC3339 timestamp with mandatory time zone offset, for example, 2011-06-03T10:00:00-07:00, 2011-06-03T10:00:00Z. Milliseconds may be provided but are ignored. If timeMax is set, timeMin must be smaller than timeMax.
    pub fn time_min(mut self, value: &str) -> Self {
        self.request.set_param("timeMin", value);
        self
    }

    /// Time zone used in the response. Optional. The default is the time zone of the calendar.
    pub fn time_zone(mut self, value: &str) -> Self {
        self.request.set_param("timeZone", value);
        self
    }

    /// Lower bound for an event's last modification time (as a RFC3339 timestamp) to filter by. When specified, entries deleted since this time will always be included regardless of showDeleted. Optional. The default is not to filter by last modification time.
    pub fn updated_min(mut self, value: &str) -> Self {
        self.request.set_param("updatedMin", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Channel>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, FreebusyQueryMode, FreeBusyRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<FreeBusyResponse>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, SettingsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Setting>, ApiError> {
        self.execute().await
    }
}

impl<'a> CalendarClient<'a, SettingsListMode, ()> {
    /// Maximum number of entries returned on one result page. By default the value is 100 entries. The page size can never be larger than 250 entries. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then.
    /// If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Settings>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<Settings as Paginated>::Item>, ApiError> {
        self.request.execute_all::<Settings>().await
    }
}

impl<'a> CalendarClient<'a, SettingsWatchMode, Channel> {
    /// Maximum number of entries returned on one result page. By default the value is 100 entries. The page size can never be larger than 250 entries. Optional.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// Token specifying which result page to return. Optional.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Token obtained from the nextSyncToken field returned on the last page of results from the previous list request. It makes the result of this list request contain only entries that have changed since then.
    /// If the syncToken expires, the server will respond with a 410 GONE response code and the client should clear its storage and perform a full synchronization without any syncToken.
    /// Learn more about incremental synchronization.
    /// Optional. The default is to return all entries.
    pub fn sync_token(mut self, value: &str) -> Self {
        self.request.set_param("syncToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Channel>, ApiError> {
        self.execute().await
    }
}
