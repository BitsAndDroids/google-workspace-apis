use chrono::{DateTime, Utc};
use reqwest::Method;
use serde::de::DeserializeOwned;

use crate::{
    auth::client::GoogleClient,
    utils::request::{ApiError, PaginationRequestTrait, Request, SuccessResult},
};

use super::{
    tasklist::types::{TaskList, TaskLists},
    types::{Deadline, Task, TaskLink, Tasks},
};

const BASE_URL: &str = "https://tasks.googleapis.com/tasks/v1";

pub struct Uninitialized;
/// Mode for listing the task lists of the authenticated user (`tasklists.list`).
pub struct TaskListMode;
/// Mode for retrieving a single task list (`tasklists.get`).
pub struct TaskListGetMode;
/// Mode for creating a task list (`tasklists.insert`).
pub struct TaskListInsertMode;
/// Mode for replacing a task list (`tasklists.update`).
pub struct TaskListUpdateMode;
/// Mode for partially updating a task list (`tasklists.patch`).
pub struct TaskListPatchMode;
/// Mode for deleting a task list (`tasklists.delete`).
pub struct TaskListDeleteMode;
/// Mode for listing the tasks of a task list (`tasks.list`).
pub struct TasksMode;
/// Mode for retrieving a single task (`tasks.get`).
pub struct TaskGetMode;
/// Mode for creating a task (`tasks.insert`).
pub struct TaskInsertMode;
/// Mode for replacing a task (`tasks.update`).
pub struct TaskUpdateMode;
/// Mode for partially updating a task (`tasks.patch`).
pub struct TaskPatchMode;
/// Mode for moving a task (`tasks.move`).
pub struct TaskMoveMode;
/// Mode for deleting a task (`tasks.delete`).
pub struct TaskDeleteMode;
/// Mode for clearing completed tasks from a task list (`tasks.clear`).
pub struct TaskClearMode;

trait InitializedGetMode {}

impl InitializedGetMode for TaskListMode {}
impl InitializedGetMode for TasksMode {}

pub trait TaskRequestBuilderTrait {
    type TaskRequestBuilder;
}

/// Client for the Google Tasks API.
///
/// The generic type parameter `T` determines the operation this client performs,
/// which affects which methods are available.
pub struct TasksClient<'a, T = Uninitialized> {
    pub(super) request: Request<'a>,
    pub(super) task: Option<Task>,
    pub(super) task_list: Option<TaskList>,
    _mode: std::marker::PhantomData<T>,
}

impl<'a> TasksClient<'a, Uninitialized> {
    pub fn new(client: &'a mut GoogleClient) -> Self {
        Self {
            request: Request::new(client),
            task: None,
            task_list: None,
            _mode: std::marker::PhantomData,
        }
    }

    fn into_mode<M>(
        self,
        method: Method,
        url: String,
        task: Option<Task>,
        task_list: Option<TaskList>,
    ) -> TasksClient<'a, M> {
        let mut builder = TasksClient {
            request: self.request,
            task,
            task_list,
            _mode: std::marker::PhantomData,
        };
        builder.request.url = url;
        builder.request.method = method;
        builder
    }

    /// Get the task lists of the authenticated user.
    ///
    /// # Examples
    ///
    /// `Axum is used in this example, but it can be adapted to other frameworks like Actix or
    /// Rocket.`
    ///
    ///``` rust
    /// pub async fn get_task_lists(State(state): State<AppState>) -> Json<TaskLists> {
    ///     let mut google_client_guard = state.google_client.lock().await;
    ///     let client = google_client_guard.as_mut().unwrap();
    ///     let res = TasksClient::new(client)
    ///         .get_task_lists()
    ///         .max_results(10)
    ///         .request()
    ///         .await
    ///         .unwrap();
    ///     Json(res.result)
    /// }
    /// ```
    pub fn get_task_lists(self) -> TasksClient<'a, TaskListMode> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}/users/@me/lists"),
            None,
            None,
        )
    }

    /// Get a single task list. Use `"@default"` as id to get the user's default task list.
    ///
    /// # Examples
    ///
    ///``` rust
    /// let list = TasksClient::new(client)
    ///     .get_task_list("@default")
    ///     .request()
    ///     .await?
    ///     .result;
    /// ```
    pub fn get_task_list(self, task_list_id: &str) -> TasksClient<'a, TaskListGetMode> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}/users/@me/lists/{task_list_id}"),
            None,
            None,
        )
    }

    /// Create a new task list for the authenticated user.
    ///
    /// # Examples
    ///
    ///``` rust
    /// let list = TasksClient::new(client)
    ///     .insert_task_list("Groceries")
    ///     .request()
    ///     .await?
    ///     .result;
    /// ```
    pub fn insert_task_list(self, title: &str) -> TasksClient<'a, TaskListInsertMode> {
        let task_list = TaskList {
            title: title.to_string(),
            ..Default::default()
        };
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}/users/@me/lists"),
            None,
            Some(task_list),
        )
    }

    /// Replace a task list with the provided resource.
    ///
    /// # Examples
    ///
    ///``` rust
    /// let mut list = TasksClient::new(client).get_task_list(&id).request().await?.result;
    /// list.title = "Renamed".to_string();
    /// TasksClient::new(client).update_task_list(&id, list).request().await?;
    /// ```
    pub fn update_task_list(
        self,
        task_list_id: &str,
        task_list: TaskList,
    ) -> TasksClient<'a, TaskListUpdateMode> {
        self.into_mode(
            Method::PUT,
            format!("{BASE_URL}/users/@me/lists/{task_list_id}"),
            None,
            Some(task_list),
        )
    }

    /// Partially update a task list. Only the fields set on the builder are sent.
    ///
    /// # Examples
    ///
    ///``` rust
    /// TasksClient::new(client)
    ///     .patch_task_list(&task_list_id)
    ///     .set_title("Renamed")
    ///     .request()
    ///     .await?;
    /// ```
    pub fn patch_task_list(self, task_list_id: &str) -> TasksClient<'a, TaskListPatchMode> {
        self.into_mode(
            Method::PATCH,
            format!("{BASE_URL}/users/@me/lists/{task_list_id}"),
            None,
            Some(TaskList::default()),
        )
    }

    /// Delete a task list. The default task list cannot be deleted.
    ///
    /// # Examples
    ///
    ///``` rust
    /// TasksClient::new(client).delete_task_list(&task_list_id).request().await?;
    /// ```
    pub fn delete_task_list(self, task_list_id: &str) -> TasksClient<'a, TaskListDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}/users/@me/lists/{task_list_id}"),
            None,
            None,
        )
    }

    /// Get the tasks of the specified task list.
    ///
    /// # Examples
    ///
    /// `Axum is used in this example, but it can be adapted to other frameworks like Actix or
    /// Rocket.`
    ///
    ///``` rust
    /// pub async fn get_tasks(State(state): State<AppState>,
    /// Path(task_list_id): Path<String>) -> Json<Tasks> {
    ///     let mut google_client_guard = state.google_client.lock().await;
    ///     let client = google_client_guard.as_mut().unwrap();
    ///     let res = TasksClient::new(client)
    ///         .get_tasks(&task_list_id)
    ///         .max_results(10)
    ///         .show_completed(false)
    ///         .request()
    ///         .await
    ///         .unwrap();
    ///     Json(res.result)
    /// }
    /// ```
    pub fn get_tasks(self, task_list_id: &str) -> TasksClient<'a, TasksMode> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}/lists/{task_list_id}/tasks"),
            None,
            None,
        )
    }

    /// Get a single task.
    ///
    /// # Examples
    ///
    ///``` rust
    /// let task = TasksClient::new(client)
    ///     .get_task(&task_id, &task_list_id)
    ///     .request()
    ///     .await?
    ///     .result;
    /// ```
    pub fn get_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskGetMode> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}/lists/{task_list_id}/tasks/{task_id}"),
            None,
            None,
        )
    }

    /// Insert a task in the specified task list.
    ///
    /// # Examples
    ///
    /// `Axum is used in this example, but it can be adapted to other frameworks like Actix or
    /// Rocket.`
    ///
    ///``` rust
    /// pub async fn insert_task(State(state): State<AppState>,
    /// Path(task_list_id): Path<String>) -> Json<Task> {
    ///     let mut google_client_guard = state.google_client.lock().await;
    ///     let client = google_client_guard.as_mut().unwrap();
    ///     let res = TasksClient::new(client)
    ///         .insert_task(&task_list_id)
    ///         .set_task_notes("This is a new task")
    ///         .set_task_title("New Task")
    ///         .request()
    ///         .await
    ///         .unwrap();
    ///     Json(res.result)
    /// }
    /// ```
    pub fn insert_task(self, task_list_id: &str) -> TasksClient<'a, TaskInsertMode> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}/lists/{task_list_id}/tasks"),
            Some(Task::new()),
            None,
        )
    }

    /// Replace a task with the provided resource.
    ///
    /// # Examples
    ///
    ///``` rust
    /// let mut task = TasksClient::new(client).get_task(&task_id, &task_list_id).request().await?.result;
    /// task.title = "Updated".to_string();
    /// TasksClient::new(client)
    ///     .update_task(&task_id, &task_list_id, task)
    ///     .request()
    ///     .await?;
    /// ```
    pub fn update_task(
        self,
        task_id: &str,
        task_list_id: &str,
        task: Task,
    ) -> TasksClient<'a, TaskUpdateMode> {
        self.into_mode(
            Method::PUT,
            format!("{BASE_URL}/lists/{task_list_id}/tasks/{task_id}"),
            Some(task),
            None,
        )
    }

    /// Partially update a task. Only the fields set on the builder are sent.
    ///
    /// # Examples
    ///
    ///``` rust
    /// TasksClient::new(client)
    ///     .patch_task(&task_id, &task_list_id)
    ///     .set_task_title("New title")
    ///     .set_task_due(chrono::Utc::now())
    ///     .request()
    ///     .await?;
    /// ```
    pub fn patch_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskPatchMode> {
        self.into_mode(
            Method::PATCH,
            format!("{BASE_URL}/lists/{task_list_id}/tasks/{task_id}"),
            Some(Task::default()),
            None,
        )
    }

    /// Mark a task as completed.
    ///
    /// # Examples
    ///
    /// `Axum is used in this example, but it can be adapted to other frameworks like Actix or
    /// Rocket.`
    ///
    ///``` rust
    /// pub async fn complete_task(State(state): State<AppState>,
    /// Path((task_list_id, task_id)): Path<(String, String)>) {
    ///     let mut google_client_guard = state.google_client.lock().await;
    ///     let client = google_client_guard.as_mut().unwrap();
    ///     TasksClient::new(client)
    ///         .complete_task(&task_id, &task_list_id)
    ///         .request()
    ///         .await
    ///         .unwrap();
    /// }
    /// ```
    pub fn complete_task(
        self,
        task_id: &str,
        task_list_id: &str,
    ) -> TasksClient<'a, TaskPatchMode> {
        self.patch_task(task_id, task_list_id)
            .set_task_status("completed")
    }

    /// Move a task to another position, parent, or task list.
    /// Without any setters the task is moved to the first position at the top level.
    ///
    /// # Examples
    ///
    ///``` rust
    /// TasksClient::new(client)
    ///     .move_task(&task_id, &task_list_id)
    ///     .set_parent(&parent_task_id)
    ///     .request()
    ///     .await?;
    /// ```
    pub fn move_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskMoveMode> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}/lists/{task_list_id}/tasks/{task_id}/move"),
            None,
            None,
        )
    }

    /// Delete a task from the specified task list.
    ///
    /// # Examples
    ///
    /// `Axum is used in this example, but it can be adapted to other frameworks like Actix or
    /// Rocket.`
    ///
    ///``` rust
    /// pub async fn delete_task(State(state): State<AppState>,
    /// Path((task_list_id, task_id)): Path<(String, String)>) {
    ///     let mut google_client_guard = state.google_client.lock().await;
    ///     let client = google_client_guard.as_mut().unwrap();
    ///     TasksClient::new(client)
    ///         .delete_task(&task_id, &task_list_id)
    ///         .request()
    ///         .await
    ///         .unwrap();
    /// }
    /// ```
    pub fn delete_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}/lists/{task_list_id}/tasks/{task_id}"),
            None,
            None,
        )
    }

    /// Clear all completed tasks from the specified task list.
    /// The affected tasks will be marked as 'hidden' and no longer be returned by default.
    ///
    /// # Examples
    ///
    ///``` rust
    /// TasksClient::new(client).clear_completed_tasks(&task_list_id).request().await?;
    /// ```
    pub fn clear_completed_tasks(self, task_list_id: &str) -> TasksClient<'a, TaskClearMode> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}/lists/{task_list_id}/clear"),
            None,
            None,
        )
    }
}

impl<'a, T> TasksClient<'a, T> {
    pub(super) async fn make_request<R>(&mut self) -> Result<SuccessResult<R>, ApiError>
    where
        R: DeserializeOwned,
    {
        if let Some(task) = &self.task {
            self.request.set_json_body(task)?;
        } else if let Some(task_list) = &self.task_list {
            self.request.set_json_body(task_list)?;
        }
        self.request.execute().await
    }

    fn modify_task<F>(mut self, modifier: F) -> Self
    where
        F: FnOnce(&mut Task),
    {
        if let Some(ref mut task) = self.task {
            modifier(task);
        }
        self
    }
}

impl<'a, T: InitializedGetMode> PaginationRequestTrait for TasksClient<'a, T> {
    /// Sets the maximum number of results to return.
    fn max_results(mut self, max: i64) -> Self {
        self.request.set_param("maxResults", max);
        self
    }

    /// Sets the page token for pagination. Works with `max_results`.
    fn page_token(mut self, token: &str) -> Self {
        self.request.set_param("pageToken", token);
        self
    }
}

impl<'a> TasksClient<'a, TaskListMode> {
    /// Makes a request to retrieve the task lists.
    pub async fn request(&mut self) -> Result<SuccessResult<TaskLists>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListGetMode> {
    /// Makes a request to retrieve the task list.
    pub async fn request(&mut self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListInsertMode> {
    /// Makes a request to create the task list.
    pub async fn request(&mut self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListUpdateMode> {
    /// Makes a request to replace the task list.
    pub async fn request(&mut self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListPatchMode> {
    /// Sets the title of the task list. Maximum length allowed: 1024 characters.
    pub fn set_title(mut self, title: &str) -> Self {
        if let Some(ref mut task_list) = self.task_list {
            task_list.title = title.to_string();
        }
        self
    }

    /// Makes a request to update the task list.
    pub async fn request(&mut self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListDeleteMode> {
    /// Makes a request to delete the task list.
    pub async fn request(&mut self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }
}

/// Filters for listing the tasks of a task list.
impl<'a> TasksClient<'a, TasksMode> {
    /// Makes a request to retrieve the tasks from the specified task list.
    pub async fn request(&mut self) -> Result<SuccessResult<Tasks>, ApiError> {
        self.make_request().await
    }

    /// Upper bound for a task's completion date to filter by.
    pub fn get_completed_max(mut self, completed_max: DateTime<Utc>) -> Self {
        self.request
            .set_param("completedMax", completed_max.to_rfc3339());
        self
    }

    /// Lower bound for a task's completion date to filter by.
    pub fn get_completed_min(mut self, completed_min: DateTime<Utc>) -> Self {
        self.request
            .set_param("completedMin", completed_min.to_rfc3339());
        self
    }

    /// Upper bound for a task's due date to filter by.
    pub fn get_due_max(mut self, due_max: DateTime<Utc>) -> Self {
        self.request.set_param("dueMax", due_max.to_rfc3339());
        self
    }

    /// Lower bound for a task's due date to filter by.
    pub fn get_due_min(mut self, due_min: DateTime<Utc>) -> Self {
        self.request.set_param("dueMin", due_min.to_rfc3339());
        self
    }

    /// Whether completed tasks are returned. Note that `show_hidden` must also be true
    /// to show tasks completed in first party clients such as the web UI or mobile apps.
    pub fn show_completed(mut self, show_completed: bool) -> Self {
        self.request.set_param("showCompleted", show_completed);
        self
    }

    /// Whether deleted tasks are returned.
    pub fn show_deleted(mut self, show_deleted: bool) -> Self {
        self.request.set_param("showDeleted", show_deleted);
        self
    }

    /// Whether hidden tasks are returned.
    pub fn show_hidden(mut self, show_hidden: bool) -> Self {
        self.request.set_param("showHidden", show_hidden);
        self
    }

    /// Lower bound for a task's last modification time to filter by.
    pub fn get_updated_min(mut self, updated_min: DateTime<Utc>) -> Self {
        self.request
            .set_param("updatedMin", updated_min.to_rfc3339());
        self
    }

    /// Whether tasks assigned to the current user (from Docs or Chat Spaces) are returned.
    pub fn show_assigned(mut self, show_assigned: bool) -> Self {
        self.request.set_param("showAssigned", show_assigned);
        self
    }
}

impl<'a> TasksClient<'a, TaskGetMode> {
    /// Makes a request to retrieve the task.
    pub async fn request(&mut self) -> Result<SuccessResult<Task>, ApiError> {
        self.make_request().await
    }
}

/// Setters for the task body shared by insert, update, and patch requests.
macro_rules! task_body_setters {
    ($mode:ty) => {
        impl<'a> TasksClient<'a, $mode> {
            /// Sets the complete task object to be sent.
            pub fn set_task(mut self, task: Task) -> Self {
                self.task = Some(task);
                self
            }

            /// Sets the title of the task (max 1024 characters).
            pub fn set_task_title(self, title: &str) -> Self {
                self.modify_task(|task| task.title = title.to_string())
            }

            /// Sets the ETag of the task.
            pub fn set_task_etag(self, etag: &str) -> Self {
                self.modify_task(|task| task.etag = etag.to_string())
            }

            /// Sets the notes describing the task (max 8192 characters).
            pub fn set_task_notes(self, notes: &str) -> Self {
                self.modify_task(|task| task.notes = notes.to_string())
            }

            /// Sets the status of the task: `"needsAction"` or `"completed"`.
            pub fn set_task_status(self, status: &str) -> Self {
                self.modify_task(|task| task.status = status.to_string())
            }

            /// Sets the scheduled date of the task. Only the date is recorded;
            /// the time portion is discarded by the API.
            pub fn set_task_due(self, due: DateTime<Utc>) -> Self {
                self.modify_task(|task| task.due = Some(due))
            }

            /// Sets the deadline by which the task should be completed.
            pub fn set_task_deadline(self, deadline: Deadline) -> Self {
                self.modify_task(|task| task.deadline = Some(deadline))
            }

            /// Sets the completion date of the task.
            pub fn set_task_completed(self, completed: DateTime<Utc>) -> Self {
                self.modify_task(|task| task.completed = Some(completed))
            }

            /// Sets the hidden status of the task.
            pub fn set_task_hidden(self, hidden: bool) -> Self {
                self.modify_task(|task| task.hidden = hidden)
            }

            /// Sets the links associated with the task.
            /// Note: links are read-only in the Tasks API and are not sent in requests.
            pub fn set_task_links(self, links: Vec<TaskLink>) -> Self {
                self.modify_task(|task| task.links = links)
            }

            /// Makes the request and returns the resulting task.
            pub async fn request(&mut self) -> Result<SuccessResult<Task>, ApiError> {
                self.make_request().await
            }
        }
    };
}

task_body_setters!(TaskInsertMode);
task_body_setters!(TaskUpdateMode);
task_body_setters!(TaskPatchMode);

impl<'a> TasksClient<'a, TaskInsertMode> {
    /// Sets the parent task. If omitted, the task is created at the top level.
    pub fn set_parent(mut self, parent_id: &str) -> Self {
        self.request.set_param("parent", parent_id);
        self
    }

    /// Sets the previous sibling task. If omitted, the task is created at the first position.
    pub fn set_previous(mut self, previous_id: &str) -> Self {
        self.request.set_param("previous", previous_id);
        self
    }
}

impl<'a> TasksClient<'a, TaskMoveMode> {
    /// New parent task. If omitted, the task is moved to the top level.
    pub fn set_parent(mut self, parent_id: &str) -> Self {
        self.request.set_param("parent", parent_id);
        self
    }

    /// New previous sibling task. If omitted, the task is moved to the first position.
    pub fn set_previous(mut self, previous_id: &str) -> Self {
        self.request.set_param("previous", previous_id);
        self
    }

    /// Destination task list. If set, the task is moved to this task list.
    pub fn set_destination_task_list(mut self, task_list_id: &str) -> Self {
        self.request.set_param("destinationTasklist", task_list_id);
        self
    }

    /// Makes a request to move the task.
    pub async fn request(&mut self) -> Result<SuccessResult<Task>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskDeleteMode> {
    /// Makes a request to delete the specified task.
    pub async fn request(&mut self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskClearMode> {
    /// Makes a request to clear the completed tasks.
    pub async fn request(&mut self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }
}
