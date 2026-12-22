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

1. Open `http://localhost:8080/api/v1/google/auth`, follow the returned URL and authorize the app.
2. Call the endpoints, for example `curl -G localhost:8080/api/v1/google/drive/files --data-urlencode "q=name contains 'report'"`.

## Quickstart

```toml
google-workspace-apis = { version = "2.0", features = ["calendar", "tasks"] } # or ["full"]
```

```rust
use google_workspace_apis::{ClientCredentials, ClientTokenData, GoogleClient, RetryPolicy, Scope};
use google_workspace_apis::auth::get_oauth_url;
use google_workspace_apis::calendar::prelude::*;
use google_workspace_apis::tasks::prelude::*;

// 1. Send the user to Google's consent screen.
let url = get_oauth_url(&client_id, &redirect_uri, [Scope::Calendar, Scope::Tasks]);

// 2. In your redirect handler, exchange the code for a client.
let credentials = ClientCredentials::new(client_id, client_secret, redirect_uri);
let client = GoogleClient::from_auth_code(credentials, &code).await?;

// Or restore a client later from a stored refresh token, with retries and a refresh hook:
let client = GoogleClient::builder(
    ClientCredentials::new(client_id, client_secret, redirect_uri).with_refresh_token(stored),
)
.retry_policy(RetryPolicy::new(3))
.on_token_refresh(|token: &ClientTokenData| save_token(token))
.build_from_refresh_token()
.await?;

// `GoogleClient` is cheap to clone and shared between tasks; builders take `&GoogleClient`.
let task = TasksClient::new(&client)
    .insert_task("@default")
    .set_title("test api")
    .set_notes("hello")
    .request()
    .await?;
println!("Created task {}", task.result.id);

// `request_all()` follows `nextPageToken` and returns the items of every page.
let birthdays: Vec<Event> = CalendarEventsClient::new(&client)
    .list_events("primary")
    .single_events(true)
    .event_type(EventType::Birthday)
    .order_by(EventOrderBy::StartTime)
    .time_min(chrono::Utc::now())
    .time_max(chrono::Utc::now() + chrono::Duration::days(365))
    .request_all()
    .await?;

// The full Calendar API (calendars, ACL, settings, free/busy, ...) is in `CalendarClient`.
let calendars = CalendarClient::new(&client).list_calendar_list().request_all().await?;
```

Each API module has a `prelude` that re-exports its client, types and the shared traits. The
client, credentials, `Scope`, `ApiError` and `RetryPolicy` are also re-exported from the crate root.

### Responses and errors

Every `request()` returns `Result<SuccessResult<T>, ApiError>`. `SuccessResult` contains the HTTP
`status` and the deserialized `result`. Non-2xx responses are returned as
`ApiError::HttpError { status, body, message, reason }`, where `message` and `reason` are parsed
from Google's error body. Helpers such as `status()`, `reason()`, `is_not_found()`,
`is_unauthorized()`, `is_forbidden()`, `is_rate_limited()` and `is_server_error()` make matching easy:

```rust
match TasksClient::new(&client).get_task("missing", "@default").request().await {
    Err(e) if e.is_not_found() => println!("no such task"),
    other => { other?; }
}
```

### Token refresh and retries

With auto refresh enabled (the default for `from_auth_code`, `from_refresh_token` and the builder),
the client refreshes the access token shortly before it expires, and once more if Google answers
`401`. Concurrent requests share a single refresh. Registered `TokenRefreshHandler`s (closures
`Fn(&ClientTokenData)`) are called with the new token so you can persist it.

Retries are opt-in through `RetryPolicy::new(max_retries)` (optionally
`.with_backoff(initial, max)`). Rate limits (`429`, or `403` with a rate-limit reason) are retried
for all requests and honor `Retry-After`; `5xx` responses and timeouts are retried only for
idempotent methods.

## Supported APIs

I'm currently working on the following APIs (more will be added soon):

### Auth

- Get OAuth url
- Get access token / create a client from an authorization code
- Refresh token (automatic, with refresh handlers)

### Calendar

For the API documentation, see the [Calendar API documentation](https://developers.google.com/workspace/calendar/api/guides/overview).

The full Calendar v3 API is supported by `CalendarClient`: ACL rules, calendar list, calendars
(including clear and ownership transfer), channels, colors, events (list, instances, get, insert,
import, move, patch, update, delete, quick add, watch), free/busy and settings.

`CalendarEventsClient` is a hand-written events builder with typed filters (`EventType`,
`EventOrderBy`, `time_min`/`time_max`).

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

Each API is behind a feature. Enable the ones you use, or `full` for all of them:

| Feature    | Clients                                  |
| ---------- | ---------------------------------------- |
| `calendar` | `CalendarClient`, `CalendarEventsClient` |
| `tasks`    | `TasksClient`                            |
| `gmail`    | `GmailClient`                            |
| `drive`    | `DriveClient`                            |
| `keep`     | `KeepClient`                             |
| `full`     | all of the above                         |

```toml
google-workspace-apis = { version = "2.0", features = ["full"] }
```

## Generated code

The `CalendarClient`, the Drive and Keep clients and part of the Gmail types are generated from Google's discovery
documents by `tools/gen.py`. To update them to the latest API revision, run:

```sh
./tools/regenerate.sh
cargo test --all-features
```

## Migrating from 1.x to 2.0

Renamed methods keep their old name as a deprecated alias, so most code compiles with warnings
that point to the new name.

### Client and auth

- `GoogleClient` is now cheap to `Clone` and thread-safe. Builders take `&GoogleClient` instead of
  `&mut GoogleClient`; drop the `mut` and share the client (no more `Arc<Mutex<GoogleClient>>`).
- Create clients with `GoogleClient::from_auth_code`, `GoogleClient::from_refresh_token` or
  `GoogleClient::builder`. `ClientCredentials::new(id, secret, redirect_uri)` replaces the struct
  literal. `GoogleClient::new` still works.
- `TokenRefreshHandler` closures receive `&ClientTokenData` instead of
  `(String, String, DateTime<Utc>)`.
- `get_acces_token`/`refresh_acces_token` are renamed to `get_access_token`/`refresh_access_token`
  and return `ApiError` (`ApiError::Auth` for OAuth errors) instead of `anyhow::Error`.
- `get_oauth_url` takes any `IntoIterator<Item = Scope>` (arrays work, `Vec` still does) and
  percent-encodes its parameters. `get_validity_token_secs` returns a `Result` instead of
  panicking.
- `Scope::Mail` now includes the trailing slash (`https://mail.google.com/`) and
  `Scope::CalendarEventsPublicReadonly` maps to the correct scope.

### Requests and responses

- `request()` and the other executors take `self` instead of `&mut self`.
- `request()` returns `Result<SuccessResult<T>, ApiError>` instead of
  `Result<Option<T>, anyhow::Error>`. Use `.result` to get the response. Errors that were
  previously `Ok(None)` are now `Err(ApiError::HttpError { status, body, message, reason })`; use
  helpers such as `is_not_found()` to inspect them. Delete requests return `SuccessResult<()>`
  instead of `bool`/`()`.
- Path parameters (calendar, task, message IDs, ...) are percent-encoded, so IDs such as email
  addresses work. Don't encode them yourself.
- reqwest is updated to 0.13.

### Renamed methods

- Calendar: `get_events` → `list_events`, `set_type` → `set_event_type`,
  `set_birtday_properties` → `set_birthday_properties`, `set_transparancy` → `set_transparency`,
  `set_send_updates`/`set_conference_data_version`/`set_max_attendees` → `send_updates`/
  `conference_data_version`/`max_attendees`.
- Tasks: `get_tasks`/`get_task_lists` → `list_tasks`/`list_task_lists`; `set_task_title` →
  `set_title` (likewise for the other `set_task_*` setters); `get_completed_max` →
  `completed_max` (likewise for the other `get_*` filters); `set_parent`/`set_previous` →
  `parent`/`previous`.
- Gmail: `get_emails` → `list_emails`.

### Types and API changes

- The `calendar::requests` and `calendar::types` modules now contain the generated `CalendarClient`
  and its types.
- `Task` has a new `deadline` field and `TaskLists` a new `next_page_token` field.
- Gmail:
  - `trash_email`/`untrash_email` now send a `POST` and return the `Message`.
  - `send_draft` is no longer `async` and posts to `drafts/send`.
  - `get_and_send_draft_by_id` is replaced by `send_draft_by_id`.
  - `page_token` takes a `&str`.
  - `GetMessageFormat` is replaced by `MessageFormat`.
  - `MessageBody` and `CreateMessageRequest` have new fields; construct them with `MessageBody::new` or
    `..Default::default()`.
  - `send_email_message` now sends the message directly instead of wrapping it as `{"message": ...}`.
