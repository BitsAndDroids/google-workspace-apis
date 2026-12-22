use chrono::{DateTime, Utc};
use reqwest::Method;
use serde::de::DeserializeOwned;

use crate::{
    auth::client::GoogleClient,
    utils::{
        path::encode_segment,
        request::{ApiError, Paginated, PaginationRequestTrait, Request, SuccessResult},
    },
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
    pub fn new(client: &'a GoogleClient) -> Self {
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

    /// Lists the task lists of the authenticated user.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let lists = TasksClient::new(client).list_task_lists().request_all().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_task_lists(self) -> TasksClient<'a, TaskListMode> {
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
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let list = TasksClient::new(client)
    ///     .get_task_list("@default")
    ///     .request()
    ///     .await?
    ///     .result;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_task_list(self, task_list_id: &str) -> TasksClient<'a, TaskListGetMode> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}/users/@me/lists/{}",
                encode_segment(task_list_id)
            ),
            None,
            None,
        )
    }

    /// Create a new task list for the authenticated user.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let list = TasksClient::new(client)
    ///     .insert_task_list("Groceries")
    ///     .request()
    ///     .await?
    ///     .result;
    /// # Ok(())
    /// # }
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
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let mut list = TasksClient::new(client).get_task_list("list_id").request().await?.result;
    /// list.title = "Renamed".to_string();
    /// TasksClient::new(client).update_task_list("list_id", list).request().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_task_list(
        self,
        task_list_id: &str,
        task_list: TaskList,
    ) -> TasksClient<'a, TaskListUpdateMode> {
        self.into_mode(
            Method::PUT,
            format!(
                "{BASE_URL}/users/@me/lists/{}",
                encode_segment(task_list_id)
            ),
            None,
            Some(task_list),
        )
    }

    /// Partially update a task list. Only the fields set on the builder are sent.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client)
    ///     .patch_task_list("list_id")
    ///     .set_title("Renamed")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_task_list(self, task_list_id: &str) -> TasksClient<'a, TaskListPatchMode> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}/users/@me/lists/{}",
                encode_segment(task_list_id)
            ),
            None,
            Some(TaskList::default()),
        )
    }

    /// Delete a task list. The default task list cannot be deleted.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client).delete_task_list("list_id").request().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_task_list(self, task_list_id: &str) -> TasksClient<'a, TaskListDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}/users/@me/lists/{}",
                encode_segment(task_list_id)
            ),
            None,
            None,
        )
    }

    /// Lists the tasks of the specified task list.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let open_tasks = TasksClient::new(client)
    ///     .list_tasks("@default")
    ///     .show_completed(false)
    ///     .due_max(chrono::Utc::now())
    ///     .request_all()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_tasks(self, task_list_id: &str) -> TasksClient<'a, TasksMode> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}/lists/{}/tasks", encode_segment(task_list_id)),
            None,
            None,
        )
    }

    /// Get a single task.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let task = TasksClient::new(client)
    ///     .get_task("task_id", "@default")
    ///     .request()
    ///     .await?
    ///     .result;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskGetMode> {
        self.into_mode(Method::GET, task_url(task_list_id, task_id), None, None)
    }

    /// Insert a task in the specified task list.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let task = TasksClient::new(client)
    ///     .insert_task("@default")
    ///     .set_title("New task")
    ///     .set_notes("This is a new task")
    ///     .request()
    ///     .await?
    ///     .result;
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert_task(self, task_list_id: &str) -> TasksClient<'a, TaskInsertMode> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}/lists/{}/tasks", encode_segment(task_list_id)),
            Some(Task::new()),
            None,
        )
    }

    /// Replace a task with the provided resource.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let mut task = TasksClient::new(client).get_task("task_id", "@default").request().await?.result;
    /// task.title = "Updated".to_string();
    /// TasksClient::new(client)
    ///     .update_task("task_id", "@default", task)
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_task(
        self,
        task_id: &str,
        task_list_id: &str,
        task: Task,
    ) -> TasksClient<'a, TaskUpdateMode> {
        self.into_mode(
            Method::PUT,
            task_url(task_list_id, task_id),
            Some(task),
            None,
        )
    }

    /// Partially update a task. Only the fields set on the builder are sent.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client)
    ///     .patch_task("task_id", "@default")
    ///     .set_title("New title")
    ///     .set_due(chrono::Utc::now())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn patch_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskPatchMode> {
        self.into_mode(
            Method::PATCH,
            task_url(task_list_id, task_id),
            Some(Task::default()),
            None,
        )
    }

    /// Mark a task as completed.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client)
    ///     .complete_task("task_id", "@default")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn complete_task(
        self,
        task_id: &str,
        task_list_id: &str,
    ) -> TasksClient<'a, TaskPatchMode> {
        self.patch_task(task_id, task_list_id)
            .set_status("completed")
    }

    /// Move a task to another position, parent, or task list.
    /// Without any setters the task is moved to the first position at the top level.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client)
    ///     .move_task("task_id", "@default")
    ///     .parent("parent_task_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn move_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskMoveMode> {
        self.into_mode(
            Method::POST,
            format!("{}/move", task_url(task_list_id, task_id)),
            None,
            None,
        )
    }

    /// Delete a task from the specified task list.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client)
    ///     .delete_task("task_id", "@default")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_task(self, task_id: &str, task_list_id: &str) -> TasksClient<'a, TaskDeleteMode> {
        self.into_mode(Method::DELETE, task_url(task_list_id, task_id), None, None)
    }

    /// Clear all completed tasks from the specified task list.
    /// The affected tasks will be marked as 'hidden' and no longer be returned by default.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{tasks::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// TasksClient::new(client).clear_completed_tasks("@default").request().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn clear_completed_tasks(self, task_list_id: &str) -> TasksClient<'a, TaskClearMode> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}/lists/{}/clear", encode_segment(task_list_id)),
            None,
            None,
        )
    }
}

impl<'a> TasksClient<'a, Uninitialized> {
    #[deprecated(since = "3.0.0", note = "renamed to `list_task_lists`")]
    pub fn get_task_lists(self) -> TasksClient<'a, TaskListMode> {
        self.list_task_lists()
    }

    #[deprecated(since = "3.0.0", note = "renamed to `list_tasks`")]
    pub fn get_tasks(self, task_list_id: &str) -> TasksClient<'a, TasksMode> {
        self.list_tasks(task_list_id)
    }
}

fn task_url(task_list_id: &str, task_id: &str) -> String {
    format!(
        "{BASE_URL}/lists/{}/tasks/{}",
        encode_segment(task_list_id),
        encode_segment(task_id)
    )
}

impl<'a, T> TasksClient<'a, T> {
    pub(super) async fn make_request<R>(mut self) -> Result<SuccessResult<R>, ApiError>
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

impl Paginated for Tasks {
    type Item = Task;

    fn next_page_token(&self) -> Option<&str> {
        Some(self.next_page_token.as_str()).filter(|t| !t.is_empty())
    }

    fn into_items(self) -> Vec<Task> {
        self.items
    }
}

impl Paginated for TaskLists {
    type Item = TaskList;

    fn next_page_token(&self) -> Option<&str> {
        Some(self.next_page_token.as_str()).filter(|t| !t.is_empty())
    }

    fn into_items(self) -> Vec<TaskList> {
        self.items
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
    pub async fn request(self) -> Result<SuccessResult<TaskLists>, ApiError> {
        self.make_request().await
    }

    /// Requests every page and returns the task lists of all pages.
    pub async fn request_all(self) -> Result<Vec<TaskList>, ApiError> {
        self.request.execute_all::<TaskLists>().await
    }
}

impl<'a> TasksClient<'a, TaskListGetMode> {
    /// Makes a request to retrieve the task list.
    pub async fn request(self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListInsertMode> {
    /// Makes a request to create the task list.
    pub async fn request(self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListUpdateMode> {
    /// Makes a request to replace the task list.
    pub async fn request(self) -> Result<SuccessResult<TaskList>, ApiError> {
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
    pub async fn request(self) -> Result<SuccessResult<TaskList>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskListDeleteMode> {
    /// Makes a request to delete the task list.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }
}

/// Filters for listing the tasks of a task list.
impl<'a> TasksClient<'a, TasksMode> {
    /// Makes a request to retrieve the tasks from the specified task list.
    pub async fn request(self) -> Result<SuccessResult<Tasks>, ApiError> {
        self.make_request().await
    }

    /// Requests every page and returns the tasks of all pages.
    pub async fn request_all(self) -> Result<Vec<Task>, ApiError> {
        self.request.execute_all::<Tasks>().await
    }

    /// Upper bound for a task's completion date to filter by.
    pub fn completed_max(mut self, completed_max: DateTime<Utc>) -> Self {
        self.request
            .set_param("completedMax", completed_max.to_rfc3339());
        self
    }

    /// Lower bound for a task's completion date to filter by.
    pub fn completed_min(mut self, completed_min: DateTime<Utc>) -> Self {
        self.request
            .set_param("completedMin", completed_min.to_rfc3339());
        self
    }

    /// Upper bound for a task's due date to filter by.
    pub fn due_max(mut self, due_max: DateTime<Utc>) -> Self {
        self.request.set_param("dueMax", due_max.to_rfc3339());
        self
    }

    /// Lower bound for a task's due date to filter by.
    pub fn due_min(mut self, due_min: DateTime<Utc>) -> Self {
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
    pub fn updated_min(mut self, updated_min: DateTime<Utc>) -> Self {
        self.request
            .set_param("updatedMin", updated_min.to_rfc3339());
        self
    }

    /// Whether tasks assigned to the current user (from Docs or Chat Spaces) are returned.
    pub fn show_assigned(mut self, show_assigned: bool) -> Self {
        self.request.set_param("showAssigned", show_assigned);
        self
    }

    #[deprecated(since = "3.0.0", note = "renamed to `completed_max`")]
    pub fn get_completed_max(self, completed_max: DateTime<Utc>) -> Self {
        self.completed_max(completed_max)
    }

    #[deprecated(since = "3.0.0", note = "renamed to `completed_min`")]
    pub fn get_completed_min(self, completed_min: DateTime<Utc>) -> Self {
        self.completed_min(completed_min)
    }

    #[deprecated(since = "3.0.0", note = "renamed to `due_max`")]
    pub fn get_due_max(self, due_max: DateTime<Utc>) -> Self {
        self.due_max(due_max)
    }

    #[deprecated(since = "3.0.0", note = "renamed to `due_min`")]
    pub fn get_due_min(self, due_min: DateTime<Utc>) -> Self {
        self.due_min(due_min)
    }

    #[deprecated(since = "3.0.0", note = "renamed to `updated_min`")]
    pub fn get_updated_min(self, updated_min: DateTime<Utc>) -> Self {
        self.updated_min(updated_min)
    }
}

impl<'a> TasksClient<'a, TaskGetMode> {
    /// Makes a request to retrieve the task.
    pub async fn request(self) -> Result<SuccessResult<Task>, ApiError> {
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
            pub fn set_title(self, title: &str) -> Self {
                self.modify_task(|task| task.title = title.to_string())
            }

            /// Sets the ETag of the task.
            pub fn set_etag(self, etag: &str) -> Self {
                self.modify_task(|task| task.etag = etag.to_string())
            }

            /// Sets the notes describing the task (max 8192 characters).
            pub fn set_notes(self, notes: &str) -> Self {
                self.modify_task(|task| task.notes = notes.to_string())
            }

            /// Sets the status of the task: `"needsAction"` or `"completed"`.
            pub fn set_status(self, status: &str) -> Self {
                self.modify_task(|task| task.status = status.to_string())
            }

            /// Sets the scheduled date of the task. Only the date is recorded;
            /// the time portion is discarded by the API.
            pub fn set_due(self, due: DateTime<Utc>) -> Self {
                self.modify_task(|task| task.due = Some(due))
            }

            /// Sets the deadline by which the task should be completed.
            pub fn set_deadline(self, deadline: Deadline) -> Self {
                self.modify_task(|task| task.deadline = Some(deadline))
            }

            /// Sets the completion date of the task.
            pub fn set_completed(self, completed: DateTime<Utc>) -> Self {
                self.modify_task(|task| task.completed = Some(completed))
            }

            /// Sets the hidden status of the task.
            pub fn set_hidden(self, hidden: bool) -> Self {
                self.modify_task(|task| task.hidden = hidden)
            }

            /// Sets the links associated with the task.
            /// Note: links are read-only in the Tasks API and are not sent in requests.
            pub fn set_links(self, links: Vec<TaskLink>) -> Self {
                self.modify_task(|task| task.links = links)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_title`")]
            pub fn set_task_title(self, title: &str) -> Self {
                self.set_title(title)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_etag`")]
            pub fn set_task_etag(self, etag: &str) -> Self {
                self.set_etag(etag)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_notes`")]
            pub fn set_task_notes(self, notes: &str) -> Self {
                self.set_notes(notes)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_status`")]
            pub fn set_task_status(self, status: &str) -> Self {
                self.set_status(status)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_due`")]
            pub fn set_task_due(self, due: DateTime<Utc>) -> Self {
                self.set_due(due)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_deadline`")]
            pub fn set_task_deadline(self, deadline: Deadline) -> Self {
                self.set_deadline(deadline)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_completed`")]
            pub fn set_task_completed(self, completed: DateTime<Utc>) -> Self {
                self.set_completed(completed)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_hidden`")]
            pub fn set_task_hidden(self, hidden: bool) -> Self {
                self.set_hidden(hidden)
            }

            #[deprecated(since = "3.0.0", note = "renamed to `set_links`")]
            pub fn set_task_links(self, links: Vec<TaskLink>) -> Self {
                self.set_links(links)
            }

            /// Makes the request and returns the resulting task.
            pub async fn request(self) -> Result<SuccessResult<Task>, ApiError> {
                self.make_request().await
            }
        }
    };
}

task_body_setters!(TaskInsertMode);
task_body_setters!(TaskUpdateMode);
task_body_setters!(TaskPatchMode);

impl<'a> TasksClient<'a, TaskInsertMode> {
    /// Parent task. If omitted, the task is created at the top level.
    pub fn parent(mut self, parent_id: &str) -> Self {
        self.request.set_param("parent", parent_id);
        self
    }

    /// Previous sibling task. If omitted, the task is created at the first position.
    pub fn previous(mut self, previous_id: &str) -> Self {
        self.request.set_param("previous", previous_id);
        self
    }

    #[deprecated(since = "3.0.0", note = "renamed to `parent`")]
    pub fn set_parent(self, parent_id: &str) -> Self {
        self.parent(parent_id)
    }

    #[deprecated(since = "3.0.0", note = "renamed to `previous`")]
    pub fn set_previous(self, previous_id: &str) -> Self {
        self.previous(previous_id)
    }
}

impl<'a> TasksClient<'a, TaskMoveMode> {
    /// New parent task. If omitted, the task is moved to the top level.
    pub fn parent(mut self, parent_id: &str) -> Self {
        self.request.set_param("parent", parent_id);
        self
    }

    /// New previous sibling task. If omitted, the task is moved to the first position.
    pub fn previous(mut self, previous_id: &str) -> Self {
        self.request.set_param("previous", previous_id);
        self
    }

    #[deprecated(since = "3.0.0", note = "renamed to `parent`")]
    pub fn set_parent(self, parent_id: &str) -> Self {
        self.parent(parent_id)
    }

    #[deprecated(since = "3.0.0", note = "renamed to `previous`")]
    pub fn set_previous(self, previous_id: &str) -> Self {
        self.previous(previous_id)
    }

    /// Destination task list. If set, the task is moved to this task list.
    pub fn destination_task_list(mut self, task_list_id: &str) -> Self {
        self.request.set_param("destinationTasklist", task_list_id);
        self
    }

    #[deprecated(since = "3.0.0", note = "renamed to `destination_task_list`")]
    pub fn set_destination_task_list(self, task_list_id: &str) -> Self {
        self.destination_task_list(task_list_id)
    }

    /// Makes a request to move the task.
    pub async fn request(self) -> Result<SuccessResult<Task>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskDeleteMode> {
    /// Makes a request to delete the specified task.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }
}

impl<'a> TasksClient<'a, TaskClearMode> {
    /// Makes a request to clear the completed tasks.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.make_request().await
    }
}
