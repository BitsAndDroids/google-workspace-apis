#![allow(clippy::unwrap_used)]

use chrono::{TimeZone, Utc};
use reqwest::Method;

use super::requests::TasksClient;
use crate::utils::{request::PaginationRequestTrait, test_helpers::dummy_google_client};

const BASE: &str = "https://tasks.googleapis.com/tasks/v1";

#[test]
fn get_tasks_sets_filters() {
    let client = dummy_google_client();
    let builder = TasksClient::new(&client)
        .list_tasks("list1")
        .show_completed(false)
        .due_min(Utc.with_ymd_and_hms(2025, 1, 2, 3, 4, 5).unwrap())
        .max_results(20)
        .page_token("tok");

    assert_eq!(builder.request.url, format!("{BASE}/lists/list1/tasks"));
    assert_eq!(builder.request.method, Method::GET);
    assert_eq!(
        builder.request.params.get("showCompleted").unwrap(),
        "false"
    );
    assert_eq!(
        builder.request.params.get("dueMin").unwrap(),
        "2025-01-02T03:04:05+00:00"
    );
    assert_eq!(builder.request.params.get("maxResults").unwrap(), "20");
    assert_eq!(builder.request.params.get("pageToken").unwrap(), "tok");
}

#[test]
fn complete_task_patches_only_status() {
    let client = dummy_google_client();
    let builder = TasksClient::new(&client).complete_task("task1", "list1");

    assert_eq!(builder.request.method, Method::PATCH);
    assert_eq!(
        builder.request.url,
        format!("{BASE}/lists/list1/tasks/task1")
    );
    assert_eq!(
        serde_json::to_value(builder.task.as_ref().unwrap()).unwrap(),
        serde_json::json!({"status": "completed"})
    );
}

#[test]
fn insert_task_sets_body_and_position() {
    let client = dummy_google_client();
    let builder = TasksClient::new(&client)
        .insert_task("list1")
        .set_title("Buy milk")
        .parent("parent1");

    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(builder.request.url, format!("{BASE}/lists/list1/tasks"));
    assert_eq!(builder.request.params.get("parent").unwrap(), "parent1");
    let task = builder.task.as_ref().unwrap();
    assert_eq!(task.title, "Buy milk");
}

#[test]
fn move_task_sets_destination() {
    let client = dummy_google_client();
    let builder = TasksClient::new(&client)
        .move_task("task1", "list1")
        .previous("prev")
        .destination_task_list("list2");

    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(
        builder.request.url,
        format!("{BASE}/lists/list1/tasks/task1/move")
    );
    assert_eq!(builder.request.params.get("previous").unwrap(), "prev");
    assert_eq!(
        builder.request.params.get("destinationTasklist").unwrap(),
        "list2"
    );
}

#[test]
fn clear_and_task_list_endpoints() {
    let client = dummy_google_client();
    let builder = TasksClient::new(&client).clear_completed_tasks("list1");
    assert_eq!(builder.request.method, Method::POST);
    assert_eq!(builder.request.url, format!("{BASE}/lists/list1/clear"));

    let client = dummy_google_client();
    let builder = TasksClient::new(&client)
        .patch_task_list("list1")
        .set_title("New");
    assert_eq!(builder.request.method, Method::PATCH);
    assert_eq!(builder.request.url, format!("{BASE}/users/@me/lists/list1"));
    assert_eq!(builder.task_list.as_ref().unwrap().title, "New");
}

#[test]
fn task_ids_are_percent_encoded() {
    let client = dummy_google_client();
    let builder = TasksClient::new(&client).complete_task("t/1", "list 1");
    assert_eq!(
        builder.request.url,
        "https://tasks.googleapis.com/tasks/v1/lists/list%201/tasks/t%2F1"
    );
    assert_eq!(builder.task.as_ref().unwrap().status, "completed");
}
