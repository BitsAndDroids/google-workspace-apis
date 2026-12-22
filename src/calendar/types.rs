// Generated from the discovery document; see the module documentation.
#![allow(deprecated)]
#![allow(
    rustdoc::bare_urls,
    rustdoc::invalid_html_tags,
    rustdoc::broken_intra_doc_links
)]
#![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
pub use crate::calendar::events::types::{Event, EventList};

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Acl {
    /// ETag of the collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// List of rules on the access control list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<AclRule>>,
    /// Type of the collection ("calendar#acl").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Token used to access the next page of this result. Omitted if no further results are available, in which case nextSyncToken is provided.
    #[serde(
        rename = "nextPageToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_page_token: Option<String>,
    /// Token used at a later point in time to retrieve only the entries that have changed since this result was returned. Omitted if further results are available, in which case nextPageToken is provided.
    #[serde(
        rename = "nextSyncToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_sync_token: Option<String>,
}

impl crate::utils::request::Paginated for Acl {
    type Item = AclRule;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<AclRule> {
        self.items.unwrap_or_default()
    }
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct AclRule {
    /// ETag of the resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// Identifier of the Access Control List (ACL) rule. See Sharing calendars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Type of the resource ("calendar#aclRule").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The role assigned to the scope. Possible values are:
    /// - "none" - Provides no access.
    /// - "freeBusyReader" - Provides read access to free/busy information.
    /// - "reader" - Provides read access to the calendar. Private events will appear to users with reader access, but event details will be hidden.
    /// - "writerWithoutPrivateAccess" - Provides read and write access to the calendar. Private events will appear to users with writerWithoutPrivateAccess access, but event details will be hidden.
    /// - "writer" - Provides read and write access to the calendar. Private events will appear to users with writer access, and event details will be visible. Provides read access to the calendar's ACLs.
    /// - "owner" - Provides manager access to the calendar. This role has all of the permissions of the writer role with the additional ability to modify access levels of other users.
    /// Important: the owner role is different from the calendar's data owner. A calendar has a single data owner, but can have multiple users with owner role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The extent to which calendar access is granted by this ACL rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<AclRuleScope>,
}

/// The extent to which calendar access is granted by this ACL rule.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct AclRuleScope {
    /// The type of the scope. Possible values are:
    /// - "default" - The public scope. This is the default value.
    /// - "user" - Limits the scope to a single user.
    /// - "group" - Limits the scope to a group.
    /// - "domain" - Limits the scope to a domain.  Note: The permissions granted to the "default", or public, scope apply to any user, authenticated or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The email address of a user or group, or the name of a domain, depending on the scope type. Omitted for type "default".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Calendar {
    /// Whether this calendar automatically accepts invitations. Only valid for resource calendars.
    #[serde(
        rename = "autoAcceptInvitations",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_accept_invitations: Option<bool>,
    /// Conferencing properties for this calendar, for example what types of conferences are allowed.
    #[serde(
        rename = "conferenceProperties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub conference_properties: Option<ConferenceProperties>,
    /// The email of the owner of the calendar. Set only for secondary calendars. Read-only.
    #[serde(rename = "dataOwner", default, skip_serializing_if = "Option::is_none")]
    pub data_owner: Option<String>,
    /// Description of the calendar. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ETag of the resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// Identifier of the calendar. To retrieve IDs call the calendarList.list() method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Type of the resource ("calendar#calendar").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Label properties defined on this calendar. If specified, overwrites the existing label properties. If not specified, the label properties remain unchanged.
    #[serde(
        rename = "labelProperties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub label_properties: Option<LabelProperties>,
    /// Geographic location of the calendar as free-form text. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Title of the calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The time zone of the calendar. (Formatted as an IANA Time Zone Database name, e.g. "Europe/Zurich".) Optional.
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Represents the information about the user's working hours. Only available for primary calendars of Google Workspace users. To update the working hours, the entire working hours object must be passed. If not specified (or passed as null or an empty object), the existing working hours remain unchanged. To disable working hours or clear the schedule, set workingHoursEnabled to false (and omit availableTimes or pass an empty list).
    #[serde(
        rename = "workingHours",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub working_hours: Option<CalendarWorkingHours>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ConferenceProperties {
    /// The types of conference solutions that are supported for this calendar.
    /// The possible values are:
    /// - "eventHangout"
    /// - "eventNamedHangout"
    /// - "hangoutsMeet"  Optional.
    #[serde(
        rename = "allowedConferenceSolutionTypes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_conference_solution_types: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct LabelProperties {
    /// Event labels defined on this calendar. If this is present when updating the calendar, it will replace the existing event labels.
    /// Extend the list to add a new event label, and remove entities from the list to delete a label from calendar.
    /// Each calendar can have a maximum of 200 labels.
    #[serde(
        rename = "eventLabels",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_labels: Option<Vec<EventLabel>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct EventLabel {
    /// Background color of the label in hexadecimal format, such as "#039be5". Events with this label are displayed in this color. Required.
    #[serde(
        rename = "backgroundColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_color: Option<String>,
    /// The ID of the label. Optional when inserting a new label. If not provided, a unique ID will be generated. Required when updating a label.
    /// If provided, the ID must be unique within the calendar and follow UUID format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of the label. Optional.
    /// If provided this must have at most 50 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Represents the information about the user's working hours. Only available for primary calendars of Google Workspace users. To update the working hours, the entire working hours object must be passed. If not specified (or passed as null or an empty object), the existing working hours remain unchanged. To disable working hours or clear the schedule, set workingHoursEnabled to false (and omit availableTimes or pass an empty list).
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CalendarWorkingHours {
    /// Working hours. Each availability period represents the user's working hours block during one day.
    #[serde(
        rename = "availableTimes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub available_times: Option<Vec<CalendarWorkingHoursAvailableTimes>>,
    /// Whether the working hours are enabled for this calendar. Cannot be set to true when availableTimes is empty.
    #[serde(
        rename = "workingHoursEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub working_hours_enabled: Option<bool>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CalendarWorkingHoursAvailableTimes {
    /// Day of the week. Required. Possible values are:
    /// - "monday"
    /// - "tuesday"
    /// - "wednesday"
    /// - "thursday"
    /// - "friday"
    /// - "saturday"
    /// - "sunday"
    #[serde(rename = "dayOfWeek", default, skip_serializing_if = "Option::is_none")]
    pub day_of_week: Option<String>,
    /// Period end, in minutes from the start of the day, exclusive. Required.
    #[serde(rename = "periodEnd", default, skip_serializing_if = "Option::is_none")]
    pub period_end: Option<i32>,
    /// Period start, in minutes from the start of the day, inclusive. Required.
    #[serde(
        rename = "periodStart",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub period_start: Option<i32>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CalendarList {
    /// ETag of the collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// Calendars that are present on the user's calendar list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<CalendarListEntry>>,
    /// Type of the collection ("calendar#calendarList").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Token used to access the next page of this result. Omitted if no further results are available, in which case nextSyncToken is provided.
    #[serde(
        rename = "nextPageToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_page_token: Option<String>,
    /// Token used at a later point in time to retrieve only the entries that have changed since this result was returned. Omitted if further results are available, in which case nextPageToken is provided.
    #[serde(
        rename = "nextSyncToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_sync_token: Option<String>,
}

impl crate::utils::request::Paginated for CalendarList {
    type Item = CalendarListEntry;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<CalendarListEntry> {
        self.items.unwrap_or_default()
    }
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CalendarListEntry {
    /// The effective access role that the authenticated user has on the calendar. Read-only. Possible values are:
    /// - "freeBusyReader" - Provides read access to free/busy information.
    /// - "reader" - Provides read access to the calendar. Private events will appear to users with reader access, but event details will be hidden.
    /// - "writerWithoutPrivateAccess" - Provides read and write access to the calendar. Private events will appear to users with writerWithoutPrivateAccess access, but event details will be hidden.
    /// - "writer" - Provides read and write access to the calendar. Private events will appear to users with writer access, and event details will be visible.
    /// - "owner" - Provides manager access to the calendar. This role has all of the permissions of the writer role with the additional ability to see and modify access levels of other users.
    /// Important: the owner role is different from the calendar's data owner. A calendar has a single data owner, but can have multiple users with owner role.
    #[serde(
        rename = "accessRole",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_role: Option<String>,
    /// Whether this calendar automatically accepts invitations. Only valid for resource calendars. Read-only.
    #[serde(
        rename = "autoAcceptInvitations",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_accept_invitations: Option<bool>,
    /// The main color of the calendar in the hexadecimal format "#0088aa". This property supersedes the index-based colorId property. To set or change this property, you need to specify colorRgbFormat=true in the parameters of the insert, update and patch methods. Optional.
    #[serde(
        rename = "backgroundColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_color: Option<String>,
    /// The color of the calendar. This is an ID referring to an entry in the calendar section of the colors definition (see the colors endpoint). This property is superseded by the backgroundColor and foregroundColor properties and can be ignored when using these properties. Optional.
    #[serde(rename = "colorId", default, skip_serializing_if = "Option::is_none")]
    pub color_id: Option<String>,
    /// Conferencing properties for this calendar, for example what types of conferences are allowed.
    #[serde(
        rename = "conferenceProperties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub conference_properties: Option<ConferenceProperties>,
    /// The email of the owner of the calendar. Set only for secondary calendars. Read-only.
    #[serde(rename = "dataOwner", default, skip_serializing_if = "Option::is_none")]
    pub data_owner: Option<String>,
    /// The default reminders that the authenticated user has for this calendar.
    #[serde(
        rename = "defaultReminders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_reminders: Option<Vec<EventReminder>>,
    /// Whether this calendar list entry has been deleted from the calendar list. Read-only. Optional. The default is False.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted: Option<bool>,
    /// Description of the calendar. Optional. Read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ETag of the resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// The foreground color of the calendar in the hexadecimal format "#ffffff". This property supersedes the index-based colorId property. To set or change this property, you need to specify colorRgbFormat=true in the parameters of the insert, update and patch methods. Optional.
    #[serde(
        rename = "foregroundColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub foreground_color: Option<String>,
    /// Whether the calendar has been hidden from the list. Optional. The attribute is only returned when the calendar is hidden, in which case the value is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Identifier of the calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Type of the resource ("calendar#calendarListEntry").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Geographic location of the calendar as free-form text. Optional. Read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// The notifications that the authenticated user is receiving for this calendar.
    #[serde(
        rename = "notificationSettings",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub notification_settings: Option<CalendarListEntryNotificationSettings>,
    /// Whether the calendar is the primary calendar of the authenticated user. Read-only. Optional. The default is False.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    /// Whether the calendar content shows up in the calendar UI. Optional. The default is False.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
    /// Title of the calendar. Read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The summary that the authenticated user has set for this calendar. Optional.
    #[serde(
        rename = "summaryOverride",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub summary_override: Option<String>,
    /// The time zone of the calendar. Optional. Read-only.
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct EventReminder {
    /// The method used by this reminder. Possible values are:
    /// - "email" - Reminders are sent via email.
    /// - "popup" - Reminders are sent via a UI popup.
    /// Required when adding a reminder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Number of minutes before the start of the event when the reminder should trigger. Valid values are between 0 and 40320 (4 weeks in minutes).
    /// Required when adding a reminder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<i32>,
}

/// The notifications that the authenticated user is receiving for this calendar.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CalendarListEntryNotificationSettings {
    /// The list of notifications set for this calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notifications: Option<Vec<CalendarNotification>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CalendarNotification {
    /// The method used to deliver the notification. The possible value is:
    /// - "email" - Notifications are sent via email.
    /// Required when adding a notification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// The type of notification. Possible values are:
    /// - "eventCreation" - Notification sent when a new event is put on the calendar.
    /// - "eventChange" - Notification sent when an event is changed.
    /// - "eventCancellation" - Notification sent when an event is cancelled.
    /// - "eventResponse" - Notification sent when an attendee responds to the event invitation.
    /// - "agenda" - An agenda with the events of the day (sent out in the morning).
    /// Required when adding a notification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Channel {
    /// The address where notifications are delivered for this channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Date and time of notification channel expiration, expressed as a Unix timestamp, in milliseconds. Optional.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize",
        serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"
    )]
    pub expiration: Option<i64>,
    /// A UUID or similar unique string that identifies this channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies this as a notification channel used to watch for changes to a resource, which is "api#channel".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Additional parameters controlling delivery channel behavior. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<std::collections::HashMap<String, String>>,
    /// A Boolean value to indicate whether payload is wanted. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<bool>,
    /// An opaque ID that identifies the resource being watched on this channel. Stable across different API versions.
    #[serde(
        rename = "resourceId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_id: Option<String>,
    /// A version-specific identifier for the watched resource.
    #[serde(
        rename = "resourceUri",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_uri: Option<String>,
    /// An arbitrary string delivered to the target address with each notification delivered over this channel. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// The type of delivery mechanism used for this channel. Valid values are "web_hook" (or "webhook"). Both values refer to a channel where Http requests are used to deliver messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Colors {
    /// A global palette of calendar colors, mapping from the color ID to its definition. A calendarListEntry resource refers to one of these color IDs in its colorId field. Read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<std::collections::HashMap<String, ColorDefinition>>,
    /// A global palette of event colors, mapping from the color ID to its definition. An event resource may refer to one of these color IDs in its colorId field. Read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<std::collections::HashMap<String, ColorDefinition>>,
    /// Type of the resource ("calendar#colors").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Last modification time of the color palette (as a RFC3339 timestamp). Read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ColorDefinition {
    /// The background color associated with this color definition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// The foreground color that can be used to write on top of a background with 'background' color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct FreeBusyRequest {
    /// Maximal number of calendars for which FreeBusy information is to be provided. Optional. Maximum value is 50.
    #[serde(
        rename = "calendarExpansionMax",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar_expansion_max: Option<i32>,
    /// Maximal number of calendar identifiers to be provided for a single group. Optional. An error is returned for a group with more members than this value. Maximum value is 100.
    #[serde(
        rename = "groupExpansionMax",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub group_expansion_max: Option<i32>,
    /// List of calendars and/or groups to query.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<FreeBusyRequestItem>>,
    /// The end of the interval for the query formatted as per RFC3339.
    #[serde(rename = "timeMax", default, skip_serializing_if = "Option::is_none")]
    pub time_max: Option<chrono::DateTime<chrono::Utc>>,
    /// The start of the interval for the query formatted as per RFC3339.
    #[serde(rename = "timeMin", default, skip_serializing_if = "Option::is_none")]
    pub time_min: Option<chrono::DateTime<chrono::Utc>>,
    /// Time zone used in the response. Optional. The default is UTC.
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct FreeBusyRequestItem {
    /// The identifier of a calendar or a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct FreeBusyResponse {
    /// List of free/busy information for calendars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendars: Option<std::collections::HashMap<String, FreeBusyCalendar>>,
    /// Expansion of groups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<std::collections::HashMap<String, FreeBusyGroup>>,
    /// Type of the resource ("calendar#freeBusy").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The end of the interval.
    #[serde(rename = "timeMax", default, skip_serializing_if = "Option::is_none")]
    pub time_max: Option<chrono::DateTime<chrono::Utc>>,
    /// The start of the interval.
    #[serde(rename = "timeMin", default, skip_serializing_if = "Option::is_none")]
    pub time_min: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct FreeBusyCalendar {
    /// List of time ranges during which this calendar should be regarded as busy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<Vec<TimePeriod>>,
    /// Optional error(s) (if computation for the calendar failed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FreeBusyError>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct TimePeriod {
    /// The (exclusive) end of the time period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<chrono::DateTime<chrono::Utc>>,
    /// The (inclusive) start of the time period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct FreeBusyError {
    /// Domain, or broad category, of the error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Specific reason for the error. Some of the possible values are:
    /// - "groupTooBig" - The group of users requested is too large for a single query.
    /// - "tooManyCalendarsRequested" - The number of calendars requested is too large for a single query.
    /// - "notFound" - The requested resource was not found.
    /// - "internalError" - The API service has encountered an internal error.  Additional error types may be added in the future, so clients should gracefully handle additional error statuses not included in this list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct FreeBusyGroup {
    /// List of calendars' identifiers within a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendars: Option<Vec<String>>,
    /// Optional error(s) (if computation for the group failed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FreeBusyError>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Setting {
    /// ETag of the resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// The id of the user setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Type of the resource ("calendar#setting").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Value of the user setting. The format of the value depends on the ID of the setting. It must always be a UTF-8 string of length up to 1024 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Settings {
    /// Etag of the collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// List of user settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<Setting>>,
    /// Type of the collection ("calendar#settings").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Token used to access the next page of this result. Omitted if no further results are available, in which case nextSyncToken is provided.
    #[serde(
        rename = "nextPageToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_page_token: Option<String>,
    /// Token used at a later point in time to retrieve only the entries that have changed since this result was returned. Omitted if further results are available, in which case nextPageToken is provided.
    #[serde(
        rename = "nextSyncToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_sync_token: Option<String>,
}

impl crate::utils::request::Paginated for Settings {
    type Item = Setting;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<Setting> {
        self.items.unwrap_or_default()
    }
}
