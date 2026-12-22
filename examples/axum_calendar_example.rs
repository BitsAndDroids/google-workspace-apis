//! Google Calendar example using Axum.
//!
//! Run with `cargo run --example axum_calendar_example --features calendar`, then authorize at
//! <http://localhost:8080/api/v1/google/auth>. See `examples/common/mod.rs` for the setup.
//!
//! Routes (all under `/api/v1/google`):
//! - `GET    /calendar/calendars`                         list the user's calendars (all pages)
//! - `GET    /calendar/events`                            the next 10 events of the primary calendar
//! - `POST   /calendar/events?summary=...&date=YYYY-MM-DD` create an all-day event
//! - `PATCH  /calendar/events/{id}?summary=...`           rename an event
//! - `DELETE /calendar/events/{id}`                       delete an event
//! - `GET    /calendar/freebusy`                          busy periods in the next 7 days
mod common;

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    routing::{get, patch},
    Json, Router,
};
use common::{AppError, AppResult, AppState};
use google_workspace_apis::{calendar::prelude::*, Scope};

#[tokio::main]
async fn main() {
    let routes = Router::new()
        .route("/calendar/calendars", get(list_calendars))
        .route("/calendar/events", get(list_events).post(insert_event))
        .route(
            "/calendar/events/{id}",
            patch(rename_event).delete(delete_event),
        )
        .route("/calendar/freebusy", get(free_busy));
    common::serve(routes, || vec![Scope::Calendar]).await;
}

fn required<'a>(params: &'a HashMap<String, String>, key: &str) -> AppResult<&'a str> {
    params
        .get(key)
        .map(String::as_str)
        .ok_or_else(|| AppError::BadRequest(format!("Missing {key}")))
}

async fn list_calendars(State(state): State<AppState>) -> AppResult<Json<Vec<CalendarListEntry>>> {
    let client = state.client().await?;
    let calendars = CalendarClient::new(&client)
        .list_calendar_list()
        .request_all()
        .await?;
    Ok(Json(calendars))
}

async fn list_events(State(state): State<AppState>) -> AppResult<Json<Vec<Event>>> {
    let client = state.client().await?;
    let res = CalendarEventsClient::new(&client)
        .list_events("primary")
        .single_events(true)
        .order_by(EventOrderBy::StartTime)
        .time_min(chrono::Utc::now())
        .max_results(10)
        .request()
        .await?;
    Ok(Json(res.result.items))
}

async fn insert_event(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Event>> {
    let client = state.client().await?;
    let day = EventDateTime {
        date: Some(required(&params, "date")?.to_string()),
        ..Default::default()
    };
    let res = CalendarEventsClient::new(&client)
        .insert_event("primary", day.clone(), day)
        .set_summary(required(&params, "summary")?)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn rename_event(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Event>> {
    let client = state.client().await?;
    let res = CalendarEventsClient::new(&client)
        .patch_event("primary", &id)
        .set_summary(required(&params, "summary")?)
        .send_updates("none")
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn delete_event(State(state): State<AppState>, Path(id): Path<String>) -> AppResult<()> {
    let client = state.client().await?;
    CalendarEventsClient::new(&client)
        .delete_event("primary", &id)
        .request()
        .await?;
    Ok(())
}

async fn free_busy(State(state): State<AppState>) -> AppResult<Json<FreeBusyResponse>> {
    let client = state.client().await?;
    let now = chrono::Utc::now();
    let res = CalendarClient::new(&client)
        .query_free_busy(FreeBusyRequest {
            time_min: Some(now),
            time_max: Some(now + chrono::Duration::days(7)),
            items: Some(vec![FreeBusyRequestItem {
                id: Some("primary".into()),
            }]),
            ..Default::default()
        })
        .request()
        .await?;
    Ok(Json(res.result))
}
