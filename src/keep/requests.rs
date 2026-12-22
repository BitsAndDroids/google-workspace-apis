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

pub(crate) const BASE_URL: &str = "https://keep.googleapis.com/";

/// Indicates that the client is not yet initialized with a specific request.
pub struct Uninitialized;

/// Request mode for `keep.media.download`.
pub struct MediaDownloadMode;
/// Request mode for `keep.notes.create`.
pub struct NotesCreateMode;
/// Request mode for `keep.notes.delete`.
pub struct NotesDeleteMode;
/// Request mode for `keep.notes.get`.
pub struct NotesGetMode;
/// Request mode for `keep.notes.list`.
pub struct NotesListMode;
/// Request mode for `keep.notes.permissions.batchCreate`.
pub struct NotesPermissionsBatchCreateMode;
/// Request mode for `keep.notes.permissions.batchDelete`.
pub struct NotesPermissionsBatchDeleteMode;

/// Client for the Google Keep API.
///
/// The generic type parameter `T` determines the request mode, which affects which
/// methods are available. `B` is the type of the request body.
pub struct KeepClient<'a, T = Uninitialized, B = ()> {
    pub(super) request: Request<'a>,
    pub(super) body: Option<B>,
    _mode: std::marker::PhantomData<T>,
}

impl<'a> KeepClient<'a, Uninitialized, ()> {
    /// Creates a new client using the provided Google client for authentication.
    pub fn new(client: &'a GoogleClient) -> Self {
        Self {
            request: Request::new(client),
            body: None,
            _mode: std::marker::PhantomData,
        }
    }

    fn into_mode<M, B>(self, method: Method, url: String, body: Option<B>) -> KeepClient<'a, M, B> {
        let mut builder = KeepClient {
            request: self.request,
            body,
            _mode: std::marker::PhantomData,
        };
        builder.request.url = url;
        builder.request.method = method;
        builder
    }

    /// Gets an attachment. To download attachment media via REST requires the alt=media query parameter. Returns a 400 bad request error if attachment media is not available in the requested MIME type.
    ///
    /// `GET v1/{+name}`
    ///
    /// # Arguments
    ///
    /// * `name` - Required. The name of the attachment.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .get_attachment("name")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_attachment(self, name: &str) -> KeepClient<'a, MediaDownloadMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}v1/{}", encode_path(name)),
            None,
        )
    }

    /// Creates a new note.
    ///
    /// `POST v1/notes`
    ///
    /// # Arguments
    ///
    /// * `note` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .create_note(Note::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_note(self, note: Note) -> KeepClient<'a, NotesCreateMode, Note> {
        self.into_mode(Method::POST, format!("{BASE_URL}v1/notes"), Some(note))
    }

    /// Deletes a note. Caller must have the `OWNER` role on the note to delete. Deleting a note removes the resource immediately and cannot be undone. Any collaborators will lose access to the note.
    ///
    /// `DELETE v1/{+name}`
    ///
    /// # Arguments
    ///
    /// * `name` - Required. Name of the note to delete.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .delete_note("name")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_note(self, name: &str) -> KeepClient<'a, NotesDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}v1/{}", encode_path(name)),
            None,
        )
    }

    /// Gets a note.
    ///
    /// `GET v1/{+name}`
    ///
    /// # Arguments
    ///
    /// * `name` - Required. Name of the resource.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .get_note("name")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_note(self, name: &str) -> KeepClient<'a, NotesGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}v1/{}", encode_path(name)),
            None,
        )
    }

    /// Lists notes. Every list call returns a page of results with `page_size` as the upper bound of returned items. A `page_size` of zero allows the server to choose the upper bound. The ListNotesResponse contains at most `page_size` entries. If there are more things left to list, it provides a `next_page_token` value. (Page tokens are opaque values.) To get the next page of results, copy the result's `next_page_token` into the next request's `page_token`. Repeat until the `next_page_token` returned with a page of results is empty. ListNotes return consistent results in the face of concurrent changes, or signals that it cannot with an ABORTED error.
    ///
    /// `GET v1/notes`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .list_notes()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_notes(self) -> KeepClient<'a, NotesListMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}v1/notes"), None)
    }

    /// Creates one or more permissions on the note. Only permissions with the `WRITER` role may be created. If adding any permission fails, then the entire request fails and no changes are made.
    ///
    /// `POST v1/{+parent}/permissions:batchCreate`
    ///
    /// # Arguments
    ///
    /// * `parent` - The parent resource shared by all Permissions being created. Format: `notes/{note}` If this is set, the parent field in the CreatePermission messages must either be empty or match this field.
    /// * `batch_create_permissions_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .batch_create_permissions("parent", BatchCreatePermissionsRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn batch_create_permissions(
        self,
        parent: &str,
        batch_create_permissions_request: BatchCreatePermissionsRequest,
    ) -> KeepClient<'a, NotesPermissionsBatchCreateMode, BatchCreatePermissionsRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}v1/{}/permissions:batchCreate",
                encode_path(parent)
            ),
            Some(batch_create_permissions_request),
        )
    }

    /// Deletes one or more permissions on the note. The specified entities will immediately lose access. A permission with the `OWNER` role can't be removed. If removing a permission fails, then the entire request fails and no changes are made. Returns a 400 bad request error if a specified permission does not exist on the note.
    ///
    /// `POST v1/{+parent}/permissions:batchDelete`
    ///
    /// # Arguments
    ///
    /// * `parent` - The parent resource shared by all permissions being deleted. Format: `notes/{note}` If this is set, the parent of all of the permissions specified in the DeletePermissionRequest messages must match this field.
    /// * `batch_delete_permissions_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{keep::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = KeepClient::new(client)
    ///     .batch_delete_permissions("parent", BatchDeletePermissionsRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn batch_delete_permissions(
        self,
        parent: &str,
        batch_delete_permissions_request: BatchDeletePermissionsRequest,
    ) -> KeepClient<'a, NotesPermissionsBatchDeleteMode, BatchDeletePermissionsRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}v1/{}/permissions:batchDelete",
                encode_path(parent)
            ),
            Some(batch_delete_permissions_request),
        )
    }
}

impl<'a, T, B: Serialize> KeepClient<'a, T, B> {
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

impl<'a> KeepClient<'a, MediaDownloadMode, ()> {
    /// The IANA MIME type format requested. The requested MIME type must be one specified in the attachment.mime_type. Required when downloading attachment media and ignored otherwise.
    pub fn mime_type(mut self, value: &str) -> Self {
        self.request.set_param("mimeType", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Attachment>, ApiError> {
        self.execute().await
    }

    /// Executes the request with `alt=media` and returns the raw content
    /// instead of the metadata.
    pub async fn download(mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        self.request.set_param("alt", "media");
        self.execute_bytes().await
    }
}

impl<'a> KeepClient<'a, NotesCreateMode, Note> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Note>, ApiError> {
        self.execute().await
    }
}

impl<'a> KeepClient<'a, NotesDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Empty>, ApiError> {
        self.execute().await
    }
}

impl<'a> KeepClient<'a, NotesGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Note>, ApiError> {
        self.execute().await
    }
}

impl<'a> KeepClient<'a, NotesListMode, ()> {
    /// Filter for list results. If no filter is supplied, the `trashed` filter is applied by default. Valid fields to filter by are: `create_time`, `update_time`, `trash_time`, and `trashed`. Filter syntax follows the [Google AIP filtering spec](https://aip.dev/160).
    pub fn filter(mut self, value: &str) -> Self {
        self.request.set_param("filter", value);
        self
    }

    /// The maximum number of results to return.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The previous page's `next_page_token` field.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<ListNotesResponse>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(
        self,
    ) -> Result<Vec<<ListNotesResponse as Paginated>::Item>, ApiError> {
        self.request.execute_all::<ListNotesResponse>().await
    }
}

impl<'a> KeepClient<'a, NotesPermissionsBatchCreateMode, BatchCreatePermissionsRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<BatchCreatePermissionsResponse>, ApiError> {
        self.execute().await
    }
}

impl<'a> KeepClient<'a, NotesPermissionsBatchDeleteMode, BatchDeletePermissionsRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Empty>, ApiError> {
        self.execute().await
    }
}
