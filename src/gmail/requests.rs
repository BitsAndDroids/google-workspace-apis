use reqwest::Method;
use serde::{de::DeserializeOwned, Serialize};

use crate::{
    auth::client::GoogleClient,
    gmail::helpers::{build_encoded_email_message, MessageInput},
    utils::{
        path::encode_segment,
        request::{ApiError, Paginated, Request, SuccessResult},
    },
};

use super::types::*;

const BASE_URL: &str = "https://gmail.googleapis.com/gmail/v1/users";

/// Indicates that the client is not yet initialized with a specific request.
pub struct Uninitialized;

/// Mode for listing messages (`messages.list`).
pub struct EmailListMode;
/// Mode for retrieving a message (`messages.get`).
pub struct EmailGetMode;
/// Mode for sending a message (`messages.send`).
pub struct EmailSendMode;
/// Mode for inserting a message into the mailbox (`messages.insert`).
pub struct EmailInsertMode;
/// Mode for importing a message into the mailbox (`messages.import`).
pub struct EmailImportMode;
/// Mode for modifying the labels of a message (`messages.modify`).
pub struct EmailModifyMode;
/// Mode for modifying the labels of multiple messages (`messages.batchModify`).
pub struct EmailBatchModifyMode;
/// Mode for permanently deleting multiple messages (`messages.batchDelete`).
pub struct EmailBatchDeleteMode;
/// Mode for permanently deleting a message (`messages.delete`).
pub struct EmailDeleteMode;
/// Mode for moving a message to or from the trash (`messages.trash`/`messages.untrash`).
pub struct EmailTrashMode;
/// Mode for retrieving a message attachment (`messages.attachments.get`).
pub struct AttachmentGetMode;
/// Mode for listing drafts (`drafts.list`).
pub struct DraftListMode;
/// Mode for retrieving a draft (`drafts.get`).
pub struct DraftGetMode;
/// Mode for creating a draft (`drafts.create`).
pub struct DraftCreateMode;
/// Mode for replacing the content of a draft (`drafts.update`).
pub struct DraftUpdateMode;
/// Mode for deleting a draft (`drafts.delete`).
pub struct DraftDeleteMode;
/// Mode for sending a draft (`drafts.send`).
pub struct DraftSendMode;
/// Mode for listing labels (`labels.list`).
pub struct LabelListMode;
/// Mode for retrieving a label (`labels.get`).
pub struct LabelGetMode;
/// Mode for creating, updating or patching a label (`labels.create`/`update`/`patch`).
pub struct LabelWriteMode;
/// Mode for deleting a label (`labels.delete`).
pub struct LabelDeleteMode;
/// Mode for listing threads (`threads.list`).
pub struct ThreadListMode;
/// Mode for retrieving a thread (`threads.get`).
pub struct ThreadGetMode;
/// Mode for modifying the labels of a thread (`threads.modify`).
pub struct ThreadModifyMode;
/// Mode for permanently deleting a thread (`threads.delete`).
pub struct ThreadDeleteMode;
/// Mode for moving a thread to or from the trash (`threads.trash`/`threads.untrash`).
pub struct ThreadTrashMode;
/// Mode for listing the mailbox history (`history.list`).
pub struct HistoryListMode;
/// Mode for retrieving the user's profile (`getProfile`).
pub struct ProfileGetMode;

/// Client for the Gmail API.
///
/// The generic type parameter `T` determines the request mode, which affects which methods are
/// available. `B` is the type of the request body.
///
/// Every request takes a `user_id`. The special value `"me"` refers to the authenticated user.
pub struct GmailClient<'a, T = Uninitialized, B = ()> {
    pub(super) request: Request<'a>,
    pub(super) body: Option<B>,
    _mode: std::marker::PhantomData<T>,
}

impl<'a> GmailClient<'a, Uninitialized, ()> {
    /// Creates a new Gmail client using the provided Google client for authentication.
    pub fn new(client: &'a GoogleClient) -> Self {
        Self {
            request: Request::new(client),
            body: None,
            _mode: std::marker::PhantomData,
        }
    }

    fn into_mode<M, B>(
        self,
        method: Method,
        path: String,
        body: Option<B>,
    ) -> GmailClient<'a, M, B> {
        let mut builder = GmailClient {
            request: self.request,
            body,
            _mode: std::marker::PhantomData,
        };
        builder.request.url = format!("{BASE_URL}/{path}");
        builder.request.method = method;
        builder
    }

    // ----- Messages -----

    /// Lists the messages in the user's mailbox.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = GmailClient::new(client)
    ///     .list_emails("me")
    ///     .query("from:someone@example.com is:unread")
    ///     .max_results(10)
    ///     .request()
    ///     .await?;
    /// for message in res.result.messages {
    ///     // only `id` and `thread_id` are set
    ///     println!("{}", message.id);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_emails(self, user_id: &str) -> GmailClient<'a, EmailListMode> {
        self.into_mode(
            Method::GET,
            format!("{}/messages", encode_segment(user_id)),
            None,
        )
    }

    #[deprecated(since = "2.0.0", note = "renamed to `list_emails`")]
    pub fn get_emails(self, user_id: &str) -> GmailClient<'a, EmailListMode> {
        self.list_emails(user_id)
    }

    /// Gets the specified message.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = GmailClient::new(client)
    ///     .get_email("me", "message_id")
    ///     .format(MessageFormat::Metadata)
    ///     .metadata_headers("Subject")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_email(self, user_id: &str, email_id: &str) -> GmailClient<'a, EmailGetMode> {
        self.into_mode(
            Method::GET,
            format!(
                "{}/messages/{}",
                encode_segment(user_id),
                encode_segment(email_id)
            ),
            None,
        )
    }

    /// Builds an RFC 2822 message from the provided input and sends it to the recipients in the
    /// `To`, `Cc`, and `Bcc` headers.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let input = MessageInput {
    ///     from: "me@example.com".into(),
    ///     to: "you@example.com".into(),
    ///     subject: "Hello".into(),
    ///     body: "Hi there!".into(),
    ///     attachments: vec![],
    /// };
    /// let sent = GmailClient::new(client)
    ///     .create_and_send_email("me", input)
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_and_send_email(
        self,
        user_id: &str,
        message: MessageInput,
    ) -> GmailClient<'a, EmailSendMode, MessageBody> {
        self.send_email_message(
            user_id,
            MessageBody::new(build_encoded_email_message(message)),
        )
    }

    /// Sends an already encoded message. Set `thread_id` on the body to send a reply in an
    /// existing thread.
    pub fn send_email_message(
        self,
        user_id: &str,
        message: MessageBody,
    ) -> GmailClient<'a, EmailSendMode, MessageBody> {
        self.into_mode(
            Method::POST,
            format!("{}/messages/send", encode_segment(user_id)),
            Some(message),
        )
    }

    /// Directly inserts a message into the user's mailbox, similar to IMAP APPEND, bypassing
    /// most scanning and classification. Does not send a message.
    pub fn insert_email(
        self,
        user_id: &str,
        message: MessageBody,
    ) -> GmailClient<'a, EmailInsertMode, MessageBody> {
        self.into_mode(
            Method::POST,
            format!("{}/messages", encode_segment(user_id)),
            Some(message),
        )
    }

    /// Imports a message into the user's mailbox, with standard email delivery scanning and
    /// classification similar to receiving via SMTP. Does not send a message.
    pub fn import_email(
        self,
        user_id: &str,
        message: MessageBody,
    ) -> GmailClient<'a, EmailImportMode, MessageBody> {
        self.into_mode(
            Method::POST,
            format!("{}/messages/import", encode_segment(user_id)),
            Some(message),
        )
    }

    /// Modifies the labels on the specified message.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = GmailClient::new(client)
    ///     .modify_email("me", "message_id", ModifyMessageRequest {
    ///         add_label_ids: vec!["STARRED".into()],
    ///         remove_label_ids: vec!["UNREAD".into()],
    ///     })
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn modify_email(
        self,
        user_id: &str,
        email_id: &str,
        modify: ModifyMessageRequest,
    ) -> GmailClient<'a, EmailModifyMode, ModifyMessageRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{}/messages/{}/modify",
                encode_segment(user_id),
                encode_segment(email_id)
            ),
            Some(modify),
        )
    }

    /// Modifies the labels on the specified messages.
    pub fn batch_modify_emails(
        self,
        user_id: &str,
        modify: BatchModifyMessagesRequest,
    ) -> GmailClient<'a, EmailBatchModifyMode, BatchModifyMessagesRequest> {
        self.into_mode(
            Method::POST,
            format!("{}/messages/batchModify", encode_segment(user_id)),
            Some(modify),
        )
    }

    /// Permanently deletes multiple messages by message ID. Provides no guarantees that messages
    /// were not already deleted or even existed at all.
    pub fn batch_delete_emails(
        self,
        user_id: &str,
        delete: BatchDeleteMessagesRequest,
    ) -> GmailClient<'a, EmailBatchDeleteMode, BatchDeleteMessagesRequest> {
        self.into_mode(
            Method::POST,
            format!("{}/messages/batchDelete", encode_segment(user_id)),
            Some(delete),
        )
    }

    /// Immediately and permanently deletes the specified message. This operation cannot be
    /// undone. Use [`trash_email`](Self::trash_email) instead to move it to the trash.
    pub fn delete_email(self, user_id: &str, email_id: &str) -> GmailClient<'a, EmailDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{}/messages/{}",
                encode_segment(user_id),
                encode_segment(email_id)
            ),
            None,
        )
    }

    /// Moves the specified message to the trash.
    pub fn trash_email(self, user_id: &str, email_id: &str) -> GmailClient<'a, EmailTrashMode> {
        self.into_mode(
            Method::POST,
            format!(
                "{}/messages/{}/trash",
                encode_segment(user_id),
                encode_segment(email_id)
            ),
            None,
        )
    }

    /// Removes the specified message from the trash.
    pub fn untrash_email(self, user_id: &str, email_id: &str) -> GmailClient<'a, EmailTrashMode> {
        self.into_mode(
            Method::POST,
            format!(
                "{}/messages/{}/untrash",
                encode_segment(user_id),
                encode_segment(email_id)
            ),
            None,
        )
    }

    /// Gets the specified message attachment. Use
    /// [`MessagePartBody::decode_data`] to get the raw bytes.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = GmailClient::new(client)
    ///     .get_attachment("me", "message_id", "attachment_id")
    ///     .request()
    ///     .await?;
    /// let bytes = res.result.decode_data();
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_attachment(
        self,
        user_id: &str,
        message_id: &str,
        attachment_id: &str,
    ) -> GmailClient<'a, AttachmentGetMode> {
        self.into_mode(
            Method::GET,
            format!(
                "{}/messages/{}/attachments/{}",
                encode_segment(user_id),
                encode_segment(message_id),
                encode_segment(attachment_id)
            ),
            None,
        )
    }

    // ----- Drafts -----

    /// Lists the drafts in the user's mailbox.
    pub fn list_drafts(self, user_id: &str) -> GmailClient<'a, DraftListMode> {
        self.into_mode(
            Method::GET,
            format!("{}/drafts", encode_segment(user_id)),
            None,
        )
    }

    /// Gets the specified draft.
    pub fn get_draft(self, user_id: &str, draft_id: &str) -> GmailClient<'a, DraftGetMode> {
        self.into_mode(
            Method::GET,
            format!(
                "{}/drafts/{}",
                encode_segment(user_id),
                encode_segment(draft_id)
            ),
            None,
        )
    }

    /// Creates a new draft with the `DRAFT` label from the provided input.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let input = MessageInput {
    ///     from: "me@example.com".into(),
    ///     to: "you@example.com".into(),
    ///     subject: "Draft".into(),
    ///     body: "Not finished yet".into(),
    ///     attachments: vec![],
    /// };
    /// let draft = GmailClient::new(client)
    ///     .create_draft("me", input)
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_draft(
        self,
        user_id: &str,
        message: MessageInput,
    ) -> GmailClient<'a, DraftCreateMode, CreateMessageRequest> {
        self.create_draft_message(
            user_id,
            MessageBody::new(build_encoded_email_message(message)),
        )
    }

    /// Creates a new draft from an already encoded message.
    pub fn create_draft_message(
        self,
        user_id: &str,
        message: MessageBody,
    ) -> GmailClient<'a, DraftCreateMode, CreateMessageRequest> {
        let body = CreateMessageRequest { id: None, message };
        self.into_mode(
            Method::POST,
            format!("{}/drafts", encode_segment(user_id)),
            Some(body),
        )
    }

    /// Replaces the content of a draft with the provided input.
    pub fn update_draft(
        self,
        user_id: &str,
        draft_id: &str,
        message: MessageInput,
    ) -> GmailClient<'a, DraftUpdateMode, CreateMessageRequest> {
        self.update_draft_message(
            user_id,
            draft_id,
            MessageBody::new(build_encoded_email_message(message)),
        )
    }

    /// Replaces the content of a draft with an already encoded message.
    pub fn update_draft_message(
        self,
        user_id: &str,
        draft_id: &str,
        message: MessageBody,
    ) -> GmailClient<'a, DraftUpdateMode, CreateMessageRequest> {
        let body = CreateMessageRequest {
            id: Some(draft_id.to_string()),
            message,
        };
        self.into_mode(
            Method::PUT,
            format!(
                "{}/drafts/{}",
                encode_segment(user_id),
                encode_segment(draft_id)
            ),
            Some(body),
        )
    }

    /// Immediately and permanently deletes the specified draft. Does not simply trash it.
    pub fn delete_draft(self, user_id: &str, draft_id: &str) -> GmailClient<'a, DraftDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{}/drafts/{}",
                encode_segment(user_id),
                encode_segment(draft_id)
            ),
            None,
        )
    }

    /// Sends the specified draft to the recipients in the `To`, `Cc`, and `Bcc` headers.
    ///
    /// The draft must have its `id` set. To update the draft while sending, also set
    /// `message.raw` to the new base64url encoded MIME message.
    pub fn send_draft(self, user_id: &str, draft: Draft) -> GmailClient<'a, DraftSendMode, Draft> {
        self.into_mode(
            Method::POST,
            format!("{}/drafts/send", encode_segment(user_id)),
            Some(draft),
        )
    }

    /// Sends an existing draft as-is.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let sent = GmailClient::new(client)
    ///     .send_draft_by_id("me", "draft_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn send_draft_by_id(
        self,
        user_id: &str,
        draft_id: &str,
    ) -> GmailClient<'a, DraftSendMode, serde_json::Value> {
        self.into_mode(
            Method::POST,
            format!("{}/drafts/send", encode_segment(user_id)),
            Some(serde_json::json!({ "id": draft_id })),
        )
    }

    // ----- Labels -----

    /// Lists all labels in the user's mailbox.
    pub fn list_labels(self, user_id: &str) -> GmailClient<'a, LabelListMode> {
        self.into_mode(
            Method::GET,
            format!("{}/labels", encode_segment(user_id)),
            None,
        )
    }

    /// Gets the specified label.
    pub fn get_label(self, user_id: &str, label_id: &str) -> GmailClient<'a, LabelGetMode> {
        self.into_mode(
            Method::GET,
            format!(
                "{}/labels/{}",
                encode_segment(user_id),
                encode_segment(label_id)
            ),
            None,
        )
    }

    /// Creates a new label.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{gmail::prelude::*, ApiError, GoogleClient};
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let label = GmailClient::new(client)
    ///     .create_label("me", Label { name: Some("Receipts".into()), ..Default::default() })
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_label(
        self,
        user_id: &str,
        label: Label,
    ) -> GmailClient<'a, LabelWriteMode, Label> {
        self.into_mode(
            Method::POST,
            format!("{}/labels", encode_segment(user_id)),
            Some(label),
        )
    }

    /// Replaces the specified label.
    pub fn update_label(
        self,
        user_id: &str,
        label_id: &str,
        label: Label,
    ) -> GmailClient<'a, LabelWriteMode, Label> {
        self.into_mode(
            Method::PUT,
            format!(
                "{}/labels/{}",
                encode_segment(user_id),
                encode_segment(label_id)
            ),
            Some(label),
        )
    }

    /// Updates only the fields that are set on the provided label.
    pub fn patch_label(
        self,
        user_id: &str,
        label_id: &str,
        label: Label,
    ) -> GmailClient<'a, LabelWriteMode, Label> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{}/labels/{}",
                encode_segment(user_id),
                encode_segment(label_id)
            ),
            Some(label),
        )
    }

    /// Immediately and permanently deletes the specified label and removes it from any messages
    /// and threads that it is applied to.
    pub fn delete_label(self, user_id: &str, label_id: &str) -> GmailClient<'a, LabelDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{}/labels/{}",
                encode_segment(user_id),
                encode_segment(label_id)
            ),
            None,
        )
    }

    // ----- Threads -----

    /// Lists the threads in the user's mailbox.
    pub fn list_threads(self, user_id: &str) -> GmailClient<'a, ThreadListMode> {
        self.into_mode(
            Method::GET,
            format!("{}/threads", encode_segment(user_id)),
            None,
        )
    }

    /// Gets the specified thread including its messages.
    pub fn get_thread(self, user_id: &str, thread_id: &str) -> GmailClient<'a, ThreadGetMode> {
        self.into_mode(
            Method::GET,
            format!(
                "{}/threads/{}",
                encode_segment(user_id),
                encode_segment(thread_id)
            ),
            None,
        )
    }

    /// Modifies the labels applied to the thread. This applies to all messages in the thread.
    pub fn modify_thread(
        self,
        user_id: &str,
        thread_id: &str,
        modify: ModifyThreadRequest,
    ) -> GmailClient<'a, ThreadModifyMode, ModifyThreadRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{}/threads/{}/modify",
                encode_segment(user_id),
                encode_segment(thread_id)
            ),
            Some(modify),
        )
    }

    /// Immediately and permanently deletes the specified thread and its messages. This
    /// operation cannot be undone. Use [`trash_thread`](Self::trash_thread) instead.
    pub fn delete_thread(
        self,
        user_id: &str,
        thread_id: &str,
    ) -> GmailClient<'a, ThreadDeleteMode> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{}/threads/{}",
                encode_segment(user_id),
                encode_segment(thread_id)
            ),
            None,
        )
    }

    /// Moves the specified thread to the trash. Any messages that belong to the thread are also
    /// moved to the trash.
    pub fn trash_thread(self, user_id: &str, thread_id: &str) -> GmailClient<'a, ThreadTrashMode> {
        self.into_mode(
            Method::POST,
            format!(
                "{}/threads/{}/trash",
                encode_segment(user_id),
                encode_segment(thread_id)
            ),
            None,
        )
    }

    /// Removes the specified thread and its messages from the trash.
    pub fn untrash_thread(
        self,
        user_id: &str,
        thread_id: &str,
    ) -> GmailClient<'a, ThreadTrashMode> {
        self.into_mode(
            Method::POST,
            format!(
                "{}/threads/{}/untrash",
                encode_segment(user_id),
                encode_segment(thread_id)
            ),
            None,
        )
    }

    // ----- History & profile -----

    /// Lists the history of all changes to the mailbox since `start_history_id`, in
    /// chronological order.
    ///
    /// `start_history_id` is typically the `history_id` of a previously retrieved message,
    /// thread or profile. An HTTP 404 is returned if it is too old.
    pub fn list_history(
        self,
        user_id: &str,
        start_history_id: &str,
    ) -> GmailClient<'a, HistoryListMode> {
        let mut builder: GmailClient<'a, HistoryListMode> = self.into_mode(
            Method::GET,
            format!("{}/history", encode_segment(user_id)),
            None,
        );
        builder
            .request
            .set_param("startHistoryId", start_history_id);
        builder
    }

    /// Gets the current user's Gmail profile.
    pub fn get_profile(self, user_id: &str) -> GmailClient<'a, ProfileGetMode> {
        self.into_mode(
            Method::GET,
            format!("{}/profile", encode_segment(user_id)),
            None,
        )
    }
}

impl<'a, T, B: Serialize> GmailClient<'a, T, B> {
    /// Selector specifying which fields to include in a partial response.
    pub fn fields(mut self, fields: &str) -> Self {
        self.request.set_param("fields", fields);
        self
    }

    async fn execute<R: DeserializeOwned>(mut self) -> Result<SuccessResult<R>, ApiError> {
        if let Some(body) = &self.body {
            self.request.set_json_body(body)?;
        }
        self.request.execute().await
    }
}

macro_rules! request_impl {
    ($mode:ty, $body:ty, $resp:ty) => {
        impl<'a> GmailClient<'a, $mode, $body> {
            /// Executes the request.
            pub async fn request(self) -> Result<SuccessResult<$resp>, ApiError> {
                self.execute().await
            }
        }
    };
}

macro_rules! request_all_impl {
    ($mode:ty, $resp:ty) => {
        impl<'a> GmailClient<'a, $mode> {
            /// Requests every page and returns the items of all pages.
            pub async fn request_all(self) -> Result<Vec<<$resp as Paginated>::Item>, ApiError> {
                self.request.execute_all::<$resp>().await
            }
        }
    };
}

impl Paginated for MessageList {
    type Item = Message;

    fn next_page_token(&self) -> Option<&str> {
        Some(self.next_page_token.as_str()).filter(|t| !t.is_empty())
    }

    fn into_items(self) -> Vec<Message> {
        self.messages
    }
}

impl Paginated for DraftList {
    type Item = Draft;

    fn next_page_token(&self) -> Option<&str> {
        Some(self.next_page_token.as_str()).filter(|t| !t.is_empty())
    }

    fn into_items(self) -> Vec<Draft> {
        self.drafts
    }
}

/// Pagination and filter setters shared by the list requests.
macro_rules! list_setters {
    ($($mode:ty),*) => {$(
        impl<'a> GmailClient<'a, $mode> {
            /// Maximum number of results to return.
            pub fn max_results(mut self, max: u32) -> Self {
                self.request.set_param("maxResults", max);
                self
            }

            /// Page token to retrieve a specific page of results in the list.
            pub fn page_token(mut self, token: &str) -> Self {
                self.request.set_param("pageToken", token);
                self
            }
        }
    )*};
}

/// Search setters shared by the messages, threads and drafts list requests.
macro_rules! search_setters {
    ($($mode:ty),*) => {$(
        impl<'a> GmailClient<'a, $mode> {
            /// Only return results matching the specified query. Supports the same query format
            /// as the Gmail search box, for example `"from:someuser@example.com is:unread"`.
            pub fn query(mut self, query: &str) -> Self {
                self.request.set_param("q", query);
                self
            }

            /// Include results from `SPAM` and `TRASH` in the results.
            pub fn include_spam_trash(mut self, include: bool) -> Self {
                self.request.set_param("includeSpamTrash", include);
                self
            }
        }
    )*};
}

/// Format setters shared by the get requests.
macro_rules! format_setters {
    ($($mode:ty),*) => {$(
        impl<'a> GmailClient<'a, $mode> {
            /// The format to return the message in. Defaults to [`MessageFormat::Full`].
            pub fn format(mut self, format: MessageFormat) -> Self {
                self.request.set_param("format", format.as_str());
                self
            }
        }
    )*};
}

/// Label filter shared by the messages and threads list requests.
macro_rules! label_filter_setters {
    ($($mode:ty),*) => {$(
        impl<'a> GmailClient<'a, $mode> {
            /// Only return results with labels that match all of the specified label IDs.
            /// Can be called multiple times to add multiple labels.
            pub fn label_ids(mut self, label_id: &str) -> Self {
                self.request.add_repeated_param("labelIds", label_id);
                self
            }
        }
    )*};
}

/// Metadata header filter shared by the messages and threads get requests.
macro_rules! metadata_header_setters {
    ($($mode:ty),*) => {$(
        impl<'a> GmailClient<'a, $mode> {
            /// When given and format is [`MessageFormat::Metadata`], only include the specified
            /// headers. Can be called multiple times to add multiple headers.
            pub fn metadata_headers(mut self, header: &str) -> Self {
                self.request.add_repeated_param("metadataHeaders", header);
                self
            }
        }
    )*};
}

/// Setters shared by `messages.insert` and `messages.import`.
macro_rules! insert_setters {
    ($($mode:ty),*) => {$(
        impl<'a> GmailClient<'a, $mode, MessageBody> {
            /// Source for Gmail's internal date of the message.
            pub fn internal_date_source(mut self, source: InternalDateSource) -> Self {
                self.request.set_param("internalDateSource", source.as_str());
                self
            }

            /// Mark the message as permanently deleted (not `TRASH`) and only visible in Google
            /// Vault to a Vault administrator. Only used for Google Workspace accounts.
            pub fn deleted(mut self, deleted: bool) -> Self {
                self.request.set_param("deleted", deleted);
                self
            }
        }
    )*};
}

list_setters!(
    EmailListMode,
    DraftListMode,
    ThreadListMode,
    HistoryListMode
);
search_setters!(EmailListMode, DraftListMode, ThreadListMode);
label_filter_setters!(EmailListMode, ThreadListMode);
format_setters!(EmailGetMode, DraftGetMode, ThreadGetMode);
metadata_header_setters!(EmailGetMode, ThreadGetMode);
insert_setters!(EmailInsertMode, EmailImportMode);

impl<'a> GmailClient<'a, EmailImportMode, MessageBody> {
    /// Ignore the Gmail spam classifier decision and never mark this email as SPAM in the
    /// mailbox.
    pub fn never_mark_spam(mut self, never: bool) -> Self {
        self.request.set_param("neverMarkSpam", never);
        self
    }

    /// Process calendar invites in the email and add any extracted meetings to the Google
    /// Calendar for this user.
    pub fn process_for_calendar(mut self, process: bool) -> Self {
        self.request.set_param("processForCalendar", process);
        self
    }
}

impl<'a> GmailClient<'a, HistoryListMode> {
    /// Only return messages with a label matching the ID.
    pub fn label_id(mut self, label_id: &str) -> Self {
        self.request.set_param("labelId", label_id);
        self
    }

    /// History types to be returned by the function. Can be called multiple times to add
    /// multiple types.
    pub fn history_types(mut self, history_type: HistoryType) -> Self {
        self.request
            .add_repeated_param("historyTypes", history_type.as_str());
        self
    }
}

request_impl!(EmailListMode, (), MessageList);
request_all_impl!(EmailListMode, MessageList);
request_all_impl!(DraftListMode, DraftList);
request_all_impl!(ThreadListMode, ListThreadsResponse);
request_all_impl!(HistoryListMode, ListHistoryResponse);
request_impl!(EmailGetMode, (), Message);
request_impl!(EmailSendMode, MessageBody, Message);
request_impl!(EmailInsertMode, MessageBody, Message);
request_impl!(EmailImportMode, MessageBody, Message);
request_impl!(EmailModifyMode, ModifyMessageRequest, Message);
request_impl!(EmailBatchModifyMode, BatchModifyMessagesRequest, ());
request_impl!(EmailBatchDeleteMode, BatchDeleteMessagesRequest, ());
request_impl!(EmailDeleteMode, (), ());
request_impl!(EmailTrashMode, (), Message);
request_impl!(AttachmentGetMode, (), MessagePartBody);
request_impl!(DraftListMode, (), DraftList);
request_impl!(DraftGetMode, (), Draft);
request_impl!(DraftCreateMode, CreateMessageRequest, Draft);
request_impl!(DraftUpdateMode, CreateMessageRequest, Draft);
request_impl!(DraftDeleteMode, (), ());
request_impl!(DraftSendMode, Draft, Message);
request_impl!(DraftSendMode, serde_json::Value, Message);
request_impl!(LabelListMode, (), ListLabelsResponse);
request_impl!(LabelGetMode, (), Label);
request_impl!(LabelWriteMode, Label, Label);
request_impl!(LabelDeleteMode, (), ());
request_impl!(ThreadListMode, (), ListThreadsResponse);
request_impl!(ThreadGetMode, (), Thread);
request_impl!(ThreadModifyMode, ModifyThreadRequest, Thread);
request_impl!(ThreadDeleteMode, (), ());
request_impl!(ThreadTrashMode, (), Thread);
request_impl!(HistoryListMode, (), ListHistoryResponse);
request_impl!(ProfileGetMode, (), Profile);
