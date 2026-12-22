use crate::{
    auth::client::GoogleClient,
    calendar::events::types::{CreateEventRequest, EventDateTime},
    utils::{
        path::encode_segment,
        request::{
            ApiError, Paginated, PaginationRequestTrait, Request, SuccessResult, TimeRequestTrait,
        },
    },
};

const BASE_URL: &str = "https://www.googleapis.com/calendar/v3";

use chrono::DateTime;
use reqwest::Method;
use serde::{de::DeserializeOwned, Serialize};

use super::types::{
    BirthdayProperties, Event, EventAttendee, EventList, EventReminders, EventSource,
    OutOfOfficeProperties, PatchEventRequest, WorkingLocationProperties,
};

/// Indicates that the request builder is not yet initialized with a specific mode.
pub struct Uninitialized;
/// Indicates that the request builder is initialized for retrieving single events.
/// This struct determines which filters can be applied to the request.
pub struct EventGetMode;
/// Indicates that the request builder is initialized for retrieving a list of events.
/// This struct determines which filters can be applied to the request.
pub struct EventListMode;
/// Indicates that the request builder is initialized for inserting events.
/// This struct determines which filters can be applied to the request.
pub struct EventDeleteMode;
/// Indicates that the request builder is initialized for inserting events.
/// This struct determines which filters can be applied to the request.
pub struct EventInsertMode;

pub struct EventPatchMode;

#[derive(Serialize)]
#[serde(untagged)]
pub enum EventRequest {
    Create(CreateEventRequest),
    Patch(PatchEventRequest),
}

/// The generic type parameter `T` determines the mode of operation for this client,
/// which affects which methods are available and what parameters can be set.
pub struct CalendarEventsClient<'a, T = Uninitialized> {
    pub(super) request: Request<'a>,
    pub(super) event: Option<EventRequest>,
    pub(super) _mode: std::marker::PhantomData<T>,
}

/// Implementation for the uninitialized event client.
/// This provides the entry points to initialize the client for specific operations.
impl<'a> CalendarEventsClient<'a, Uninitialized> {
    /// Creates a new calendar events client using the provided Google client for authentication.
    pub fn new(client: &'a GoogleClient) -> Self {
        Self {
            request: Request::new(client),
            event: None,
            _mode: std::marker::PhantomData,
        }
    }

    fn into_mode<M>(
        self,
        method: Method,
        url: String,
        event: Option<EventRequest>,
    ) -> CalendarEventsClient<'a, M> {
        let mut builder = CalendarEventsClient {
            request: self.request,
            event,
            _mode: std::marker::PhantomData,
        };
        builder.request.url = url;
        builder.request.method = method;
        builder
    }

    /// Lists the events of a calendar. Use `"primary"` as `calendar_id` for the user's main
    /// calendar.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// // All birthdays in the next year, ordered by date.
    /// let events = CalendarEventsClient::new(client)
    ///     .list_events("primary")
    ///     .single_events(true)
    ///     .event_type(EventType::Birthday)
    ///     .order_by(EventOrderBy::StartTime)
    ///     .time_min(chrono::Utc::now())
    ///     .time_max(chrono::Utc::now() + chrono::Duration::days(365))
    ///     .request_all()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_events(self, calendar_id: &str) -> CalendarEventsClient<'a, EventListMode> {
        self.into_mode(Method::GET, events_url(calendar_id), None)
    }

    #[deprecated(since = "2.0.0", note = "renamed to `list_events`")]
    pub fn get_events(self, calendar_id: &str) -> CalendarEventsClient<'a, EventListMode> {
        self.list_events(calendar_id)
    }

    /// Creates a new event in the specified calendar.
    ///
    /// # Arguments
    ///
    /// * `calendar_id` - The ID of the calendar where the event will be created
    /// * `start` - The start time information for the event
    /// * `end` - The end time information for the event
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let day = EventDateTime {
    ///     date: Some("2025-07-28".to_string()),
    ///     date_time: None,
    ///     time_zone: None,
    /// };
    /// let event = CalendarEventsClient::new(client)
    ///     .insert_event("primary", day.clone(), day)
    ///     .set_summary("Team offsite")
    ///     .set_description("Bring a laptop")
    ///     .request()
    ///     .await?
    ///     .result;
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert_event(
        self,
        calendar_id: &str,
        start: EventDateTime,
        end: EventDateTime,
    ) -> CalendarEventsClient<'a, EventInsertMode> {
        self.into_mode(
            Method::POST,
            events_url(calendar_id),
            Some(EventRequest::Create(CreateEventRequest::new(start, end))),
        )
    }

    /// Patches a specific event in the specified calendar. Only the fields set on the builder
    /// are changed.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// CalendarEventsClient::new(client)
    ///     .patch_event("primary", "event_id")
    ///     .set_summary("New summary")
    ///     .set_description("New description")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_event(
        self,
        calendar_id: &str,
        event_id: &str,
    ) -> CalendarEventsClient<'a, EventPatchMode> {
        self.into_mode(
            Method::PATCH,
            event_url(calendar_id, event_id),
            Some(EventRequest::Patch(PatchEventRequest::default())),
        )
    }

    /// Returns a single event by its ID.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let event = CalendarEventsClient::new(client)
    ///     .get_event("primary", "event_id")
    ///     .request()
    ///     .await?
    ///     .result;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_event(
        self,
        calendar_id: &str,
        event_id: &str,
    ) -> CalendarEventsClient<'a, EventGetMode> {
        self.into_mode(Method::GET, event_url(calendar_id, event_id), None)
    }

    /// Deletes an event.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{calendar::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// CalendarEventsClient::new(client)
    ///     .delete_event("primary", "event_id")
    ///     .send_updates("all")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_event(
        self,
        calendar_id: &str,
        event_id: &str,
    ) -> CalendarEventsClient<'a, EventDeleteMode> {
        self.into_mode(Method::DELETE, event_url(calendar_id, event_id), None)
    }
}

fn events_url(calendar_id: &str) -> String {
    format!(
        "{BASE_URL}/calendars/{}/events",
        encode_segment(calendar_id)
    )
}

fn event_url(calendar_id: &str, event_id: &str) -> String {
    format!("{}/{}", events_url(calendar_id), encode_segment(event_id))
}

/// Event ordering options for Google Calendar events.
/// StartTime doesn't work with recurring events unless singleEvents is set to true.
pub enum EventOrderBy {
    StartTime,
    Updated,
}
impl EventOrderBy {
    pub fn as_str(&self) -> &str {
        match self {
            EventOrderBy::StartTime => "startTime",
            EventOrderBy::Updated => "updated",
        }
    }
}

/// Event types for Google Calendar events, used to filter events when making requests.
/// See the [Google Calendar API documentation](https://developers.google.com/calendar/api/v3/reference/events).
pub enum EventType {
    Birthday,
    Default,
    FocusTime,
    FromGmail,
    OutOfOffice,
    WorkingLocation,
}
impl EventType {
    pub fn as_str(&self) -> &str {
        match self {
            EventType::Birthday => "birthday",
            EventType::Default => "default",
            EventType::FocusTime => "focusTime",
            EventType::FromGmail => "fromGmail",
            EventType::OutOfOffice => "outOfOffice",
            EventType::WorkingLocation => "workingLocation",
        }
    }
}

impl Paginated for EventList {
    type Item = Event;

    fn next_page_token(&self) -> Option<&str> {
        Some(self.next_page_token.as_str()).filter(|t| !t.is_empty())
    }

    fn into_items(self) -> Vec<Event> {
        self.items
    }
}

impl<'a> PaginationRequestTrait for CalendarEventsClient<'a, EventListMode> {
    /// Maximum number of results to return.
    fn max_results(mut self, max: i64) -> Self {
        self.request
            .params
            .insert("maxResults".to_string(), max.to_string());
        self
    }

    /// Page token for pagination. Works with `max_results`.
    fn page_token(mut self, token: &str) -> Self {
        self.request
            .params
            .insert("pageToken".to_string(), token.to_string());
        self
    }
}

impl<'a> TimeRequestTrait for CalendarEventsClient<'a, EventListMode> {
    /// Minimum time for events to return. If not set, all historicall events matching the other
    /// filters are returned.
    fn time_min(mut self, time_min: DateTime<chrono::Utc>) -> Self {
        self.request
            .params
            .insert("timeMin".to_string(), time_min.to_rfc3339());
        self
    }

    /// Maximum time for events to return. If not set, all future events matching the other filters are returned.
    fn time_max(mut self, time_max: DateTime<chrono::Utc>) -> Self {
        self.request
            .params
            .insert("timeMax".to_string(), time_max.to_rfc3339());
        self
    }
}

impl<'a> CalendarEventsClient<'a, EventListMode> {
    /// Set the type of events to filter by.
    pub fn event_type(mut self, type_: EventType) -> Self {
        self.request
            .params
            .insert("eventTypes".to_string(), type_.as_str().to_string());
        self
    }

    /// Order the events by the specified field.
    /// This can be either `startTime` or `updated`.
    /// The startTime value can only be used with specific event times
    /// Use this value in comgination with the singleEvents parameter set to true.
    pub fn order_by(mut self, by: EventOrderBy) -> Self {
        self.request
            .params
            .insert("orderBy".to_string(), by.as_str().to_string());
        self
    }

    /// Filter events by the amount of attendees.
    pub fn max_attendees(mut self, max: i64) -> Self {
        self.request
            .params
            .insert("maxAttendees".to_string(), max.to_string());
        self
    }

    /// Filter if set to true only returns single_events.
    pub fn single_events(mut self, single: bool) -> Self {
        self.request
            .params
            .insert("singleEvents".to_string(), single.to_string());
        self
    }

    /// Filter if set to true shows hidden invitations.
    pub fn show_hidden_invitations(mut self, max: bool) -> Self {
        self.request
            .params
            .insert("showHiddenInvitations".to_string(), max.to_string());
        self
    }

    /// Add a query string to the request.
    /// This searches for events matching the query string in the fields:
    /// location, summary, description, and attendees.
    pub fn query(mut self, query_str: &str) -> Self {
        self.request
            .params
            .insert("q".to_string(), query_str.to_string());
        self
    }

    /// Returns a request result for getting a list of events from the specified calendar.
    pub async fn request(self) -> Result<SuccessResult<EventList>, ApiError> {
        self.make_request().await
    }

    /// Requests every page and returns the events of all pages.
    pub async fn request_all(self) -> Result<Vec<Event>, ApiError> {
        self.request.execute_all::<EventList>().await
    }
}

impl<'a, T> CalendarEventsClient<'a, T> {
    pub(super) async fn make_request<R>(mut self) -> Result<SuccessResult<R>, ApiError>
    where
        R: DeserializeOwned,
    {
        if let Some(event) = &self.event {
            self.request.set_json_body(event)?;
        }
        self.request.execute().await
    }
}

impl<'a> CalendarEventsClient<'a, EventInsertMode> {
    /// Sets the summary (title) of the event being created.
    ///
    /// # Arguments
    ///
    /// * `summary` - The summary text to set for the event
    ///
    pub fn set_summary(self, summary: &str) -> Self {
        self.modify_event(|event| event.summary = Some(summary.to_string()))
    }

    /// Sets the description of the event being created.
    ///
    /// # Arguments
    ///
    /// * `description` - The summary text to set for the event
    pub fn set_description(self, descr: &str) -> Self {
        self.modify_event(|event| event.description = Some(descr.to_string()))
    }

    /// Sets the location for the event.
    ///
    /// # Arguments
    ///
    /// * `location` - The location text to set for the event
    pub fn set_location(self, location: &str) -> Self {
        self.modify_event(|event| event.location = Some(location.to_string()))
    }

    /// Sets the attendees for the event.
    ///
    /// # Arguments
    ///
    /// * `attendees` - A vector of EventAttendee objects representing the event attendees
    pub fn set_attendees(self, attendees: Vec<EventAttendee>) -> Self {
        self.modify_event(|event| event.attendees = attendees)
    }

    /// Sets the type of event.
    ///
    /// # Arguments
    ///
    /// * `event_type` - The EventType to set for the event
    pub fn set_event_type(self, event_type: EventType) -> Self {
        self.modify_event(|event| event.event_type = Some(event_type.as_str().to_string()))
    }

    #[deprecated(since = "2.0.0", note = "renamed to `set_event_type`")]
    pub fn set_type(self, type_: EventType) -> Self {
        self.set_event_type(type_)
    }

    /// Sets the birthday properties for the event.
    ///
    /// # Arguments
    ///
    /// * `birthday_properties` - The BirthdayProperties to set for the event
    pub fn set_birthday_properties(self, birthday_properties: BirthdayProperties) -> Self {
        self.modify_event(|event| event.birthday_properties = Some(birthday_properties))
    }

    #[deprecated(since = "2.0.0", note = "renamed to `set_birthday_properties`")]
    pub fn set_birtday_properties(self, birthday_properties: BirthdayProperties) -> Self {
        self.set_birthday_properties(birthday_properties)
    }

    /// Sets the color ID for the event.
    ///
    /// # Arguments
    ///
    /// * `color_id` - The color ID to set for the event
    pub fn set_color_id(self, color_id: &str) -> Self {
        self.modify_event(|event| event.color_id = Some(color_id.to_string()))
    }

    /// Sets whether guests can invite others to the event.
    ///
    /// # Arguments
    ///
    /// * `can_invite` - Boolean indicating if guests can invite others
    pub fn set_guests_can_invite_others(self, can_invite: bool) -> Self {
        self.modify_event(|event| event.guests_can_invite_others = Some(can_invite))
    }

    /// Sets whether guests can modify the event.
    ///
    /// # Arguments
    ///
    /// * `can_modify` - Boolean indicating if guests can modify the event
    pub fn set_guests_can_modify(self, can_modify: bool) -> Self {
        self.modify_event(|event| event.guests_can_modify = Some(can_modify))
    }

    /// Sets whether guests can see other guests in the event.
    ///
    /// # Arguments
    ///
    /// * `can_see` - Boolean indicating if guests can see other guests
    pub fn set_guests_can_see_other_guests(self, can_see: bool) -> Self {
        self.modify_event(|event| event.guests_can_see_other_guests = Some(can_see))
    }

    /// Sets the ID for the event.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID to set for the event
    pub fn set_id(self, id: &str) -> Self {
        self.modify_event(|event| event.id = Some(id.to_string()))
    }

    /// Sets the out of office properties for the event.
    ///
    /// # Arguments
    ///
    /// * `out_of_office_properties` - The OutOfOfficeProperties to set for the event
    pub fn set_out_of_office_properties(
        self,
        out_of_office_properties: OutOfOfficeProperties,
    ) -> Self {
        self.modify_event(|event| event.out_of_office_properties = Some(out_of_office_properties))
    }

    /// Sets the recurrence rules for the event.
    ///
    /// # Arguments
    ///
    /// * `recurrence` - A vector of strings containing the recurrence rules in iCalendar RFC 5545 format
    pub fn set_recurrence(self, recurrence: Vec<String>) -> Self {
        self.modify_event(|event| event.recurrence = recurrence)
    }

    /// Guests who should receive notifications about the creation of the new event:
    /// `"all"`, `"externalOnly"` or `"none"`.
    pub fn send_updates(mut self, send: &str) -> Self {
        self.request.set_param("sendUpdates", send);
        self
    }

    /// Version number of conference data supported by the API client (0 or 1). Version 1
    /// enables creating new conferences using `conferenceData.createRequest`.
    pub fn conference_data_version(mut self, version: u8) -> Self {
        self.request.set_param("conferenceDataVersion", version);
        self
    }

    /// Executes the request to create the event.
    ///
    /// # Returns
    ///
    /// * `Ok(SuccessResult<Event>)` - The created event if successful
    /// * `Err(ApiError)` - If the request failed or the API returned an error status
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.make_request().await
    }

    fn modify_event<F>(mut self, modifier: F) -> Self
    where
        F: FnOnce(&mut CreateEventRequest),
    {
        if let Some(EventRequest::Create(ref mut event)) = self.event {
            modifier(event);
        }
        self
    }
}

impl<'a> CalendarEventsClient<'a, EventPatchMode> {
    /// Patch the end of the event
    ///  
    ///  # Arguments
    ///
    ///  * `end` - new EventDateTime format
    pub fn set_end(self, end: EventDateTime) -> Self {
        self.modify_event(|event| event.end = Some(end))
    }

    /// Patch the start of the event
    ///  
    ///  # Arguments
    ///
    ///  * `start` - new EventDateTime format
    pub fn set_start(self, start: EventDateTime) -> Self {
        self.modify_event(|event| event.start = Some(start))
    }

    /// Patch the summary of the event
    ///
    /// # Arguments
    ///
    /// * `summary` - new summary of the event
    pub fn set_summary(self, summary: &str) -> Self {
        self.modify_event(|event| event.summary = Some(summary.to_string()))
    }

    /// Patch the description of the event
    ///
    /// # Arguments
    ///
    /// * `description` - new description of the event
    pub fn set_description(self, descr: &str) -> Self {
        self.modify_event(|event| event.description = Some(descr.to_string()))
    }

    /// Patch the attendees of the event
    ///
    /// # Arguments
    ///
    /// * `attendees` - `Vec<EventAttendee>`
    ///  
    /// This will overwrite the existing attendee list.
    /// Previous entries aren't appended
    pub fn set_attendees(self, attendees: Vec<EventAttendee>) -> Self {
        self.modify_event(|event| event.attendees = attendees)
    }

    /// Patch the color_id of the event
    ///
    /// # Arguments
    ///
    /// * `id` - &str
    pub fn set_color_id(self, id: &str) -> Self {
        self.modify_event(|event| event.color_id = Some(id.to_string()))
    }

    /// Patch the event type of the event
    ///
    /// # Arguments
    ///
    /// * `event_type` - the new EventType
    pub fn set_event_type(self, event_type: EventType) -> Self {
        self.modify_event(|event| event.event_type = Some(event_type.as_str().to_string()))
    }

    /// Patch the guests_can_invite_others field
    ///
    /// # Arguments
    ///
    /// * `can_invite` - Boolean
    ///  
    /// This dictates if the guests can invite other attendees for this event
    pub fn set_guests_can_invite_others(self, can_invite: bool) -> Self {
        self.modify_event(|event| event.guests_can_invite_others = Some(can_invite))
    }

    /// Patch the guests_can_modify field
    ///
    /// # Arguments
    ///
    /// * `can_modify` - Boolean
    ///  
    /// This dictates if the guests can modify the event
    pub fn set_guests_can_modify(self, can_modify: bool) -> Self {
        self.modify_event(|event| event.guests_can_modify = Some(can_modify))
    }

    /// Patch the guests_can_see field
    ///
    /// # Arguments
    ///
    /// * `can_see` - Boolean
    ///  
    /// This dictates if the guests can see other guests
    pub fn set_guests_can_see_other_guests(self, can_see: bool) -> Self {
        self.modify_event(|event| event.guests_can_see_other_guests = Some(can_see))
    }

    /// Patch the id field
    ///
    /// # Arguments
    ///
    /// * `id` - &str
    ///  
    /// Alters the id of the event
    pub fn set_id(self, id: &str) -> Self {
        self.modify_event(|event| event.id = Some(id.to_string()))
    }

    /// Patch the location field
    ///
    /// # Arguments
    ///
    /// * `location` - &str
    ///  
    /// Location of the event
    pub fn set_location(self, location: &str) -> Self {
        self.modify_event(|event| event.location = Some(location.to_string()))
    }

    /// Patch the out of office properties field
    ///
    /// # Arguments
    ///
    /// * `properties` - OutOfOfficeProperties
    pub fn set_out_of_office_properties(self, properties: OutOfOfficeProperties) -> Self {
        self.modify_event(|event| event.out_of_office_properties = Some(properties))
    }

    /// Patch the recurrence field
    ///
    /// # Arguments
    ///
    /// * `recurrence` - `Vec<String>`
    ///  
    /// This will overwrite the existing recurrence rules.
    /// Previous entries aren't appended
    pub fn set_recurrence(self, recurrence: Vec<String>) -> Self {
        self.modify_event(|event| event.recurrence = recurrence)
    }

    /// Patch the reminders field
    ///
    /// # Arguments
    ///
    /// * `reminders` - EventReminders
    ///  
    /// This will overwrite the existing reminders.
    pub fn set_reminders(self, reminders: EventReminders) -> Self {
        self.modify_event(|event| event.reminders = Some(reminders))
    }

    /// Patch the sequence field
    ///
    /// # Arguments
    ///
    /// * `sequence` - i32
    pub fn set_sequence(self, sequence: i32) -> Self {
        self.modify_event(|event| event.sequence = Some(sequence))
    }

    /// Patch the source field
    ///
    /// # Arguments
    ///
    /// * `source` - EventSource
    pub fn set_source(self, source: EventSource) -> Self {
        self.modify_event(|event| event.source = Some(source))
    }

    /// Patch the status field
    ///
    /// # Arguments
    ///
    /// * `status` - &str
    ///
    /// Options are "confirmed", "tentative", "cancelled"
    pub fn set_status(self, status: &str) -> Self {
        self.modify_event(|event| event.status = Some(status.to_string()))
    }

    /// Patch the transparency field
    ///
    /// # Arguments
    ///
    /// * `transparency` - &str
    ///
    /// Options are "opaque" (does block time on the calendar) or "transparent" (does not block
    /// time on the calendar)
    pub fn set_transparency(self, transparency: &str) -> Self {
        self.modify_event(|event| event.transparency = Some(transparency.to_string()))
    }

    #[deprecated(since = "2.0.0", note = "renamed to `set_transparency`")]
    pub fn set_transparancy(self, transparancy: &str) -> Self {
        self.set_transparency(transparancy)
    }

    /// Patch the visibility field
    ///
    /// # Arguments
    ///
    /// * `visibility` - &str
    ///
    /// Options are "default", "public" (all readers of the calendar), "private" (only attendees
    /// may view event details), "confidential" (same as private added compatibility reasons)
    pub fn set_visibility(self, visibility: &str) -> Self {
        self.modify_event(|event| event.visibility = Some(visibility.to_string()))
    }

    /// Patch the working location properties field
    ///
    /// # Arguments
    ///
    /// * `properties` - WorkingLocationProperties
    pub fn set_working_location_properties(self, properties: WorkingLocationProperties) -> Self {
        self.modify_event(|event| event.working_location_properties = Some(properties))
    }

    /// Guests who should receive notifications about the event update:
    /// `"all"`, `"externalOnly"` or `"none"`.
    pub fn send_updates(mut self, send: &str) -> Self {
        self.request.set_param("sendUpdates", send);
        self
    }

    /// Version number of conference data supported by the API client (0 or 1). Version 0
    /// ignores conference data in the event's body, version 1 enables copying `conferenceData`
    /// and creating new conferences using its `createRequest` field.
    pub fn conference_data_version(mut self, version: u8) -> Self {
        self.request.set_param("conferenceDataVersion", version);
        self
    }

    /// Whether the API client performing the operation supports event attachments.
    pub fn support_attachments(mut self, support: bool) -> Self {
        self.request.set_param("supportAttachments", support);
        self
    }

    /// The maximum number of attendees to include in the response. If there are more, only the
    /// participant is returned.
    pub fn max_attendees(mut self, max: i64) -> Self {
        self.request.set_param("maxAttendees", max);
        self
    }

    #[deprecated(since = "2.0.0", note = "renamed to `send_updates`")]
    pub fn set_send_updates(self, send: &str) -> Self {
        self.send_updates(send)
    }

    #[deprecated(since = "2.0.0", note = "renamed to `conference_data_version`")]
    pub fn set_conference_data_version(self, v: i8) -> Self {
        self.conference_data_version(v as u8)
    }

    #[deprecated(since = "2.0.0", note = "renamed to `max_attendees`")]
    pub fn set_max_attendees(self, v: i16) -> Self {
        self.max_attendees(v.into())
    }

    fn modify_event<F>(mut self, modifier: F) -> Self
    where
        F: FnOnce(&mut PatchEventRequest),
    {
        if let Some(EventRequest::Patch(ref mut event)) = self.event {
            modifier(event);
        }
        self
    }

    /// Executes the request to patch the event.
    ///
    /// # Returns
    ///
    /// * `Ok(SuccessResult<Event>)` - The patched event if successful
    /// * `Err(ApiError)` - If the request failed or the API returned an error status
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.make_request().await
    }
}

impl<'a> CalendarEventsClient<'a, EventDeleteMode> {
    /// Executes the request to delete the event.
    ///
    /// # Returns
    ///
    /// * `Err(ApiError::HttpError)` - If the event could not be deleted
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }

    /// Guests who should receive notifications about the deletion of the event.
    /// Acceptable values are:
    ///
    /// "all": Notifications are sent to all guests.
    /// "externalOnly": Notifications are sent to non-Google Calendar guests only.
    /// "none": No notifications are sent. For calendar migration tasks, consider using the Events.import method instead.
    pub fn send_updates(mut self, send: &str) -> Self {
        self.request
            .params
            .insert("sendUpdates".to_string(), send.to_string());
        self
    }
}

impl<'a> CalendarEventsClient<'a, EventGetMode> {
    /// Executes the request to retrieve the event.
    pub async fn request(self) -> Result<SuccessResult<Event>, ApiError> {
        self.make_request().await
    }

    /// The maximum number of attendees to include in the response.
    /// If there are more than the specified number of attendees, only the participant is returned.
    pub fn max_attendees(mut self, max: i64) -> Self {
        self.request.set_param("maxAttendees", max);
        self
    }

    /// Time zone used in the response (IANA name, e.g. "Europe/Zurich").
    /// The default is the time zone of the calendar.
    pub fn time_zone(mut self, time_zone: &str) -> Self {
        self.request.set_param("timeZone", time_zone);
        self
    }
}
