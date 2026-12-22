//! Google Tasks example using Axum.
//!
//! Run with `cargo run --example axum_tasks_example --features tasks`, then authorize at
//! <http://localhost:8080/api/v1/google/auth>. See `examples/common/mod.rs` for the setup.
//!
//! Routes (all under `/api/v1/google`):
//! - `GET    /tasks/lists`                                   list task lists
//! - `POST   /tasks/lists?title=...`                         create a task list
//! - `PATCH  /tasks/lists/{list_id}?title=...`               rename a task list
//! - `DELETE /tasks/lists/{list_id}`                         delete a task list
//! - `GET    /tasks/lists/{list_id}/tasks?show_completed=`   list tasks
//! - `POST   /tasks/lists/{list_id}/tasks`                   create a task (JSON body)
//! - `POST   /tasks/lists/{list_id}/tasks/{id}/complete`     mark a task as completed
//! - `POST   /tasks/lists/{list_id}/tasks/{id}/move?parent=&previous=`  reorder or nest a task
//! - `DELETE /tasks/lists/{list_id}/tasks/{id}`              delete a task
//! - `POST   /tasks/lists/{list_id}/clear`                   hide all completed tasks
mod common;

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use common::{AppError, AppResult, AppState};
use google_workspace_apis::{
    auth::scopes::Scope,
    tasks::{
        requests::TasksClient,
        tasklist::types::{TaskList, TaskLists},
        types::{Task, Tasks},
    },
    utils::request::PaginationRequestTrait,
};
use serde::Deserialize;

#[tokio::main]
async fn main() {
    let routes = Router::new()
        .route("/tasks/lists", get(list_task_lists).post(create_task_list))
        .route(
            "/tasks/lists/{list_id}",
            patch(rename_task_list).delete(delete_task_list),
        )
        .route(
            "/tasks/lists/{list_id}/tasks",
            get(list_tasks).post(create_task),
        )
        .route(
            "/tasks/lists/{list_id}/tasks/{id}",
            axum::routing::delete(delete_task),
        )
        .route(
            "/tasks/lists/{list_id}/tasks/{id}/complete",
            post(complete_task),
        )
        .route("/tasks/lists/{list_id}/tasks/{id}/move", post(move_task))
        .route("/tasks/lists/{list_id}/clear", post(clear_completed));
    common::serve(routes, || vec![Scope::Tasks]).await;
}

fn required<'a>(params: &'a HashMap<String, String>, key: &str) -> AppResult<&'a str> {
    params
        .get(key)
        .map(String::as_str)
        .ok_or_else(|| AppError::BadRequest(format!("Missing {key}")))
}

async fn list_task_lists(State(state): State<AppState>) -> AppResult<Json<TaskLists>> {
    let mut client = state.client().await?;
    let res = TasksClient::new(&mut client)
        .get_task_lists()
        .max_results(100)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn create_task_list(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<TaskList>> {
    let mut client = state.client().await?;
    let res = TasksClient::new(&mut client)
        .insert_task_list(required(&params, "title")?)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn rename_task_list(
    State(state): State<AppState>,
    Path(list_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<TaskList>> {
    let mut client = state.client().await?;
    let res = TasksClient::new(&mut client)
        .patch_task_list(&list_id)
        .set_title(required(&params, "title")?)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn delete_task_list(
    State(state): State<AppState>,
    Path(list_id): Path<String>,
) -> AppResult<&'static str> {
    let mut client = state.client().await?;
    TasksClient::new(&mut client)
        .delete_task_list(&list_id)
        .request()
        .await?;
    Ok("Deleted")
}

#[derive(Deserialize)]
struct ListTasksParams {
    show_completed: Option<bool>,
    page_token: Option<String>,
}

async fn list_tasks(
    State(state): State<AppState>,
    Path(list_id): Path<String>,
    Query(params): Query<ListTasksParams>,
) -> AppResult<Json<Tasks>> {
    let mut client = state.client().await?;
    let mut builder = TasksClient::new(&mut client)
        .get_tasks(&list_id)
        .show_completed(params.show_completed.unwrap_or(true))
        // Only tasks due within the next 30 days
        .get_due_max(Utc::now() + chrono::Duration::days(30))
        .max_results(50);
    if let Some(token) = &params.page_token {
        builder = builder.page_token(token);
    }
    Ok(Json(builder.request().await?.result))
}

#[derive(Deserialize)]
struct NewTask {
    title: String,
    notes: Option<String>,
    /// RFC 3339 timestamp. Google only stores the date part.
    due: Option<DateTime<Utc>>,
    /// Create the task as a subtask of this task.
    parent: Option<String>,
}

async fn create_task(
    State(state): State<AppState>,
    Path(list_id): Path<String>,
    Json(input): Json<NewTask>,
) -> AppResult<Json<Task>> {
    let mut client = state.client().await?;
    let mut builder = TasksClient::new(&mut client)
        .insert_task(&list_id)
        .set_task_title(&input.title);
    if let Some(notes) = &input.notes {
        builder = builder.set_task_notes(notes);
    }
    if let Some(due) = input.due {
        builder = builder.set_task_due(due);
    }
    if let Some(parent) = &input.parent {
        builder = builder.set_parent(parent);
    }
    Ok(Json(builder.request().await?.result))
}

async fn complete_task(
    State(state): State<AppState>,
    Path((list_id, id)): Path<(String, String)>,
) -> AppResult<Json<Task>> {
    let mut client = state.client().await?;
    // Note the argument order: task id first, then the task list id.
    let res = TasksClient::new(&mut client)
        .complete_task(&id, &list_id)
        .request()
        .await?;
    Ok(Json(res.result))
}

async fn move_task(
    State(state): State<AppState>,
    Path((list_id, id)): Path<(String, String)>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Task>> {
    let mut client = state.client().await?;
    let mut builder = TasksClient::new(&mut client).move_task(&id, &list_id);
    // Without parent/previous the task moves to the top of the list.
    if let Some(parent) = params.get("parent") {
        builder = builder.set_parent(parent);
    }
    if let Some(previous) = params.get("previous") {
        builder = builder.set_previous(previous);
    }
    if let Some(destination) = params.get("destination_list") {
        builder = builder.set_destination_task_list(destination);
    }
    Ok(Json(builder.request().await?.result))
}

async fn delete_task(
    State(state): State<AppState>,
    Path((list_id, id)): Path<(String, String)>,
) -> AppResult<&'static str> {
    let mut client = state.client().await?;
    TasksClient::new(&mut client)
        .delete_task(&id, &list_id)
        .request()
        .await?;
    Ok("Deleted")
}

async fn clear_completed(
    State(state): State<AppState>,
    Path(list_id): Path<String>,
) -> AppResult<&'static str> {
    let mut client = state.client().await?;
    TasksClient::new(&mut client)
        .clear_completed_tasks(&list_id)
        .request()
        .await?;
    Ok("Completed tasks cleared")
}
