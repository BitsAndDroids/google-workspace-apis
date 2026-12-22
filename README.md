# Google workspace API client

[![Crates.io Version](https://img.shields.io/crates/v/google-workspace-apis)](https://crates.io/crates/google-workspace-apis)

This crate is an unofficial opinionated library
that unifies the Google Workspace API clients.
The current workspace crate landscape is highly fragmented,
with each API employing a distinct approach.
This library aims to provide a unified interface for all Google Workspace APIs.

Current supported APIs include: Google Calendar, Google Tasks, Gmail, Google Drive and Google Keep.

## Examples

The `examples/` directory has an Axum server for each API. Each one exposes the OAuth routes and a
set of REST endpoints that call the API. The routes are listed at the top of each example file.

1. Create an OAuth client in the [Google Cloud console](https://developers.google.com/workspace/guides/get-started)
   and enable the APIs you want to use.
2. Copy `.env-example` to `.env` and fill in `google_client_id`, `google_client_secret` and
   `google_redirect_uri` (`http://localhost:8080/api/v1/google/oauth2callback`).
3. Run an example with its feature:

```sh
cargo run --example axum_calendar_example --features calendar
cargo run --example axum_tasks_example --features tasks
cargo run --example axum_gmail_example --features gmail
cargo run --example axum_drive_example --features drive
cargo run --example axum_keep_example --features keep   # Keep API: Google Workspace accounts only
```

4. Open `http://localhost:8080/api/v1/google/auth`, follow the returned URL and authorize the app.
5. Call the endpoints, for example `curl -G localhost:8080/api/v1/google/drive/files --data-urlencode "q=name contains 'report'"`.

## Example

```rust
    // If the last parameter is set to true the client
    // will automatically refresh the access token if it expires
    // The access token is retrieved by the Google auth callback
    // See the axum_calendar_example.rs example for a full example
    let new_client = GoogleClient::new(client_credentials, access_token, true);

    // Insert a task
    let task = TasksClient::new(client)
        .insert_task("{TASKLIST_ID}")
        .set_task_title("test api")
        .set_task_notes("hello")
        .request()
        .await?;
    println!("Created task {}", task.result.id);

    //Get a list of events from the primary calendar
    let events = CalendarEventsClient::new(client)
        .get_events("primary")
        .single_events(true)
        .event_type(EventType::Birthday)
        .max_results(10)
        .order_by(google_workspace_apis::calendar::events::requests::EventOrderBy::StartTime)
        //To avoid retrieving past events we set the time_min to now
        .time_min(chrono::Utc::now())
        //Since we retrieve single events add all birthdays for the next year
        .time_max(chrono::Utc::now() + chrono::Duration::days(365))
        .request()
        .await?;
    for event in events.result.items { /* ... */ }

    // Upload a file to Google Drive
    let file = DriveClient::new(client)
        .create_file(File { name: Some("hello.txt".into()), ..Default::default() })
        .upload(b"Hello world", "text/plain")
        .await?;
```

Every `request()` returns `Result<SuccessResult<T>, ApiError>`. `SuccessResult` contains the HTTP
`status` and the deserialized `result`. Non-2xx responses are returned as
`ApiError::HttpError { status, body }`.

## Supported APIs

I'm currently working on the following APIs (more will be added soon):

### Auth

- Get OAuth url
- Get Access token
- Refresh token

### Calendar

For the API documentation, see the [Calender API documentation](https://developers.google.com/workspace/calendar/api/guides/overview).

#### Events

- Get, List, Insert, Patch, Delete

### Tasks

For the API documentation, see the [Tasks API documentation](https://developers.google.com/workspace/tasks/reference/rest).

#### Tasklists

- Get, List, Insert, Update, Patch, Delete

#### Tasks

- Get, List, Insert, Update, Patch (including `complete_task`), Move, Delete, Clear completed

### Gmail

For the API documentation, see the [Gmail API documentation](https://developers.google.com/workspace/gmail/api/guides).

- **Messages:** List, Get, Send, Insert, Import, Modify, Batch modify, Batch delete, Delete, Trash, Untrash
- **Attachments:** Get (with `MessagePartBody::decode_data`)
- **Drafts:** List, Get, Create, Update, Delete, Send (as-is by ID or with updates)
- **Labels:** List, Get, Create, Update, Patch, Delete
- **Threads:** List, Get, Modify, Delete, Trash, Untrash
- **History:** List
- **Profile:** Get

Gmail settings (filters, forwarding, send-as, ...) are not supported yet.

### Drive

For the API documentation, see the [Drive API documentation](https://developers.google.com/workspace/drive/api/reference/rest/v3).

The full Drive v3 API is supported: about, access proposals, approvals, apps, changes, channels,
comments, drives, files, operations, permissions, replies, revisions and the deprecated team
drives. Every optional query parameter has a setter. Files and revisions can be downloaded with
`download()`, files can be exported with `export_file`, and `create_file`/`update_file` support
multipart uploads with `upload(content, mime_type)`.

### Keep

For the API documentation, see the [Keep API documentation](https://developers.google.com/workspace/keep/api/reference/rest).

- **Notes:** Create, Get, List, Delete
- **Permissions:** Batch create, Batch delete
- **Attachments:** Download

The Keep API is only available for Google Workspace (enterprise) accounts.

## Features

To include the correct API client,
you need to define the feature in your `Cargo.toml` file:

```toml
google-workspace-apis = { version = "2.0", features = ["calendar", "tasks", "gmail", "drive", "keep"] }
```

## Generated code

The Drive and Keep clients and part of the Gmail types are generated from Google's discovery
documents by `tools/gen.py`. To update them to the latest API revision, run:

```sh
./tools/regenerate.sh
cargo test --all-features
```

## Migrating from 1.x to 2.0

- Calendar and Tasks `request()` now return `Result<SuccessResult<T>, ApiError>` instead of
  `Result<Option<T>, anyhow::Error>`. Use `.result` to get the response. Errors that were
  previously `Ok(None)` are now `Err(ApiError::HttpError { .. })`. Delete requests return
  `SuccessResult<()>` instead of `bool`/`()`.
- Gmail:
  - `trash_email`/`untrash_email` now send a `POST` and return the `Message`.
  - `send_draft` is no longer `async` and posts to `drafts/send`.
  - `get_and_send_draft_by_id` is replaced by `send_draft_by_id`.
  - `page_token` takes a `&str`.
  - `GetMessageFormat` is replaced by `MessageFormat`.
  - `MessageBody` and `CreateMessageRequest` have new fields; construct them with `MessageBody::new` or
    `..Default::default()`.
  - `send_email_message` now sends the message directly instead of wrapping it as `{"message": ...}`.
- `Task` has a new `deadline` field and `TaskLists` a new `next_page_token` field.
- `Scope::Mail` now includes the trailing slash (`https://mail.google.com/`) and
  `Scope::CalendarEventsPublicReadonly` maps to the correct scope.
