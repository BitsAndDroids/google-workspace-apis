use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Message {
    /**
     * The immutable ID of the message.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub id: String,

    /**
     * The ID of the thread the message belongs to.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "threadId"
    )]
    pub thread_id: String,

    /**
     * List of IDs of labels applied to this message.
     */
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_vec::deserialize",
        rename = "labelIds"
    )]
    pub label_ids: Vec<String>,

    /**
     * A short part of the message text.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub snippet: String,

    /**
     * The ID of the last history record that modified this message.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "historyId"
    )]
    pub history_id: String,

    /**
     * The internal message creation timestamp (epoch ms), which determines ordering in the inbox.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "internalDate"
    )]
    pub internal_date: String,

    /**
     * The parsed email structure in the message parts.
     */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<MessagePart>,

    /**
     * Estimated size in bytes of the message.
     */
    #[serde(
        default,
        skip_serializing_if = "crate::utils::validation::zero_i64",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_i64::deserialize",
        rename = "sizeEstimate"
    )]
    pub size_estimate: i64,

    /**
     * The entire email message in an RFC 2822 formatted and base64url encoded string.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub raw: String,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, JsonSchema)]
pub struct MessagePart {
    /**
     * The immutable ID of the message part.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "partId"
    )]
    pub part_id: String,

    /**
     * The MIME type of the message part.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "mimeType"
    )]
    pub mime_type: String,

    /**
     * The filename of the attachment. Only present if this message part represents an attachment.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub filename: String,

    /**
     * List of headers on this message part.
     */
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_vec::deserialize"
    )]
    pub headers: Vec<Header>,

    /**
     * The message part body for this part, which may be empty for container MIME message parts.
     */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<MessagePartBody>,

    /**
     * The child MIME message parts of this part. This only applies to container MIME message parts.
     */
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_vec::deserialize"
    )]
    pub parts: Vec<MessagePart>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Header {
    /**
     * The name of the header before the : separator. For example, To.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub name: String,

    /**
     * The value of the header after the : separator. For example, someuser@example.com.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub value: String,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, JsonSchema)]
pub struct MessagePartBody {
    /**
     * The body data of the message part as a base64url encoded string.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub data: String,

    /**
     * Size of the body data.
     */
    #[serde(
        default,
        skip_serializing_if = "crate::utils::validation::zero_i64",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_i64::deserialize"
    )]
    pub size: i64,

    /**
     * When present, contains the ID of the attachment.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "attachmentId"
    )]
    pub attachment_id: String,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct MessageList {
    /**
     * List of messages.
     */
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_vec::deserialize"
    )]
    pub messages: Vec<Message>,

    /**
     * Token to retrieve the next page of results.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "nextPageToken"
    )]
    pub next_page_token: String,

    /**
     * Estimated total number of results.
     */
    #[serde(
        default,
        skip_serializing_if = "crate::utils::validation::zero_i64",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_i64::deserialize",
        rename = "resultSizeEstimate"
    )]
    pub result_size_estimate: i64,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct DraftList {
    /**
     * List of drafts.
     */
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_vec::deserialize"
    )]
    pub drafts: Vec<Draft>,

    /**
     * Token to retrieve the next page of results.
     */
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize",
        rename = "nextPageToken"
    )]
    pub next_page_token: String,

    /**
     * Estimated total number of results.
     */
    #[serde(
        default,
        skip_serializing_if = "crate::utils::validation::zero_i64",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_i64::deserialize",
        rename = "resultSizeEstimate"
    )]
    pub result_size_estimate: i64,
}

/// A draft email in the user's mailbox.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Draft {
    /// The immutable ID of the draft.
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub id: String,
    /// The message content of the draft.
    #[serde(default)]
    pub message: Message,
}

/// Request body for `messages.modify`.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ModifyMessageRequest {
    /**
     * Label IDs to add to the message.
     */
    #[serde(skip_serializing_if = "Vec::is_empty", default, rename = "addLabelIds")]
    pub add_label_ids: Vec<String>,

    /**
     * Label IDs to remove from the message.
     */
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        default,
        rename = "removeLabelIds"
    )]
    pub remove_label_ids: Vec<String>,
}

impl MessagePartBody {
    pub fn new() -> Self {
        MessagePartBody {
            data: String::new(),
            size: 0,
            attachment_id: String::new(),
        }
    }
}

impl Default for MessagePartBody {
    fn default() -> Self {
        Self::new()
    }
}

impl MessagePart {
    pub fn new() -> Self {
        MessagePart {
            part_id: String::new(),
            mime_type: String::new(),
            filename: String::new(),
            headers: Vec::new(),
            body: None,
            parts: Vec::new(),
        }
    }
}

impl Default for MessagePart {
    fn default() -> Self {
        Self::new()
    }
}

impl MessagePartBody {
    /// Decodes the base64url encoded `data` field into raw bytes.
    pub fn decode_data(&self) -> Result<Vec<u8>, base64::DecodeError> {
        use base64::Engine as _;
        let data = self.data.trim_end_matches('=');
        base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(data)
    }
}

/// The format to return a message, draft or thread in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageFormat {
    /// Returns only email message ID and labels; does not return the email headers, body, or payload.
    Minimal,
    /// Returns the full email message data with body content parsed in the `payload` field.
    Full,
    /// Returns the full email message data with body content in the `raw` field as a base64url
    /// encoded string. Not supported for threads.
    Raw,
    /// Returns only email message ID, labels, and email headers.
    Metadata,
}

impl MessageFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            MessageFormat::Minimal => "minimal",
            MessageFormat::Full => "full",
            MessageFormat::Raw => "raw",
            MessageFormat::Metadata => "metadata",
        }
    }
}

/// Source for Gmail's internal date of an inserted or imported message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternalDateSource {
    /// Internal message date set to current time when received by Gmail.
    ReceivedTime,
    /// Internal message time based on 'Date' header in email, when valid.
    DateHeader,
}

impl InternalDateSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            InternalDateSource::ReceivedTime => "receivedTime",
            InternalDateSource::DateHeader => "dateHeader",
        }
    }
}

/// History types to filter on when listing the mailbox history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryType {
    MessageAdded,
    MessageDeleted,
    LabelAdded,
    LabelRemoved,
}

impl HistoryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            HistoryType::MessageAdded => "messageAdded",
            HistoryType::MessageDeleted => "messageDeleted",
            HistoryType::LabelAdded => "labelAdded",
            HistoryType::LabelRemoved => "labelRemoved",
        }
    }
}

/// A message to send, insert or import, or to use as the content of a draft.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct MessageBody {
    /// The entire email message in an RFC 2822 formatted and base64url encoded string.
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "crate::utils::deserialize::deserialize_nullable_string::deserialize"
    )]
    pub raw: String,

    /// The ID of the thread the message belongs to. To add a message or draft to a thread, the
    /// `References` and `In-Reply-To` headers must be set and the `Subject` headers must match.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "threadId")]
    pub thread_id: Option<String>,

    /// List of IDs of labels to apply to the message (used by `messages.insert` and `messages.import`).
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "labelIds")]
    pub label_ids: Vec<String>,
}

impl MessageBody {
    /// Creates a message body from an already base64url encoded RFC 2822 message.
    pub fn new(raw: impl Into<String>) -> Self {
        Self {
            raw: raw.into(),
            ..Default::default()
        }
    }
}

/// Request body for creating or updating a draft.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CreateMessageRequest {
    /// The ID of the draft. Only used when updating a draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The message content of the draft.
    pub message: MessageBody,
}

// ---- Generated by tools/regenerate.sh from the Gmail discovery document; do not edit below this line ----

/// Profile for a Gmail user.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Profile {
    /// The user's email address.
    #[serde(
        rename = "emailAddress",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub email_address: Option<String>,
    /// The ID of the mailbox's current history record.
    #[serde(
        rename = "historyId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize",
        serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"
    )]
    pub history_id: Option<i64>,
    /// The total number of messages in the mailbox.
    #[serde(
        rename = "messagesTotal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub messages_total: Option<i32>,
    /// The total number of threads in the mailbox.
    #[serde(
        rename = "threadsTotal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub threads_total: Option<i32>,
}

/// Labels are used to categorize messages and threads within the user's mailbox. The maximum number of labels supported for a user's mailbox is 10,000.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Label {
    /// The color to assign to the label. Color is only available for labels that have their `type` set to `user`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<LabelColor>,
    /// The immutable ID of the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The visibility of the label in the label list in the Gmail web interface.
    ///
    /// Possible values:
    /// * `labelShow` - Show the label in the label list.
    /// * `labelShowIfUnread` - Show the label if there are any unread messages with that label.
    /// * `labelHide` - Do not show the label in the label list.
    #[serde(
        rename = "labelListVisibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub label_list_visibility: Option<String>,
    /// The visibility of messages with this label in the message list in the Gmail web interface.
    ///
    /// Possible values:
    /// * `show` - Show the label in the message list.
    /// * `hide` - Do not show the label in the message list.
    #[serde(
        rename = "messageListVisibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub message_list_visibility: Option<String>,
    /// The total number of messages with the label.
    #[serde(
        rename = "messagesTotal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub messages_total: Option<i32>,
    /// The number of unread messages with the label.
    #[serde(
        rename = "messagesUnread",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub messages_unread: Option<i32>,
    /// The display name of the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The total number of threads with the label.
    #[serde(
        rename = "threadsTotal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub threads_total: Option<i32>,
    /// The number of unread threads with the label.
    #[serde(
        rename = "threadsUnread",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub threads_unread: Option<i32>,
    /// The owner type for the label. User labels are created by the user and can be modified and deleted by the user and can be applied to any message or thread. System labels are internally created and cannot be added, modified, or deleted. System labels may be able to be applied to or removed from messages and threads under some circumstances but this is not guaranteed. For example, users can apply and remove the `INBOX` and `UNREAD` labels from messages and threads, but cannot apply or remove the `DRAFTS` or `SENT` labels from messages or threads.
    ///
    /// Possible values:
    /// * `system` - Labels created by Gmail.
    /// * `user` - Custom labels created by the user or application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct LabelColor {
    /// The background color represented as hex string #RRGGBB (ex #000000). This field is required in order to set the color of a label. Only the following predefined set of color values are allowed: \#000000, #434343, #666666, #999999, #cccccc, #efefef, #f3f3f3, #ffffff, \#fb4c2f, #ffad47, #fad165, #16a766, #43d692, #4a86e8, #a479e2, #f691b3, \#f6c5be, #ffe6c7, #fef1d1, #b9e4d0, #c6f3de, #c9daf8, #e4d7f5, #fcdee8, \#efa093, #ffd6a2, #fce8b3, #89d3b2, #a0eac9, #a4c2f4, #d0bcf1, #fbc8d9, \#e66550, #ffbc6b, #fcda83, #44b984, #68dfa9, #6d9eeb, #b694e8, #f7a7c0, \#cc3a21, #eaa041, #f2c960, #149e60, #3dc789, #3c78d8, #8e63ce, #e07798, \#ac2b16, #cf8933, #d5ae49, #0b804b, #2a9c68, #285bac, #653e9b, #b65775, \#822111, #a46a21, #aa8831, #076239, #1a764d, #1c4587, #41236d, #83334c, \#464646, #e7e7e7, #0d3472, #b6cff5, #0d3b44, #98d7e4, #3d188e, #e3d7ff, \#711a36, #fbd3e0, #8a1c0a, #f2b2a8, #7a2e0b, #ffc8af, #7a4706, #ffdeb5, \#594c05, #fbe983, #684e07, #fdedc1, #0b4f30, #b3efd3, #04502e, #a2dcc1, \#c2c2c2, #4986e7, #2da2bb, #b99aff, #994a64, #f691b2, #ff7537, #ffad46, \#662e37, #ebdbde, #cca6ac, #094228, #42d692, #16a765, #757575, #1e53b8, \#007286, #7858c3, #c2185b, #d93025, #54240e, #633e04, #521d28, #202124, \#083018
    #[serde(
        rename = "backgroundColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_color: Option<String>,
    /// The text color of the label, represented as hex string. This field is required in order to set the color of a label. Only the following predefined set of color values are allowed: \#000000, #434343, #666666, #999999, #cccccc, #efefef, #f3f3f3, #ffffff, \#fb4c2f, #ffad47, #fad165, #16a766, #43d692, #4a86e8, #a479e2, #f691b3, \#f6c5be, #ffe6c7, #fef1d1, #b9e4d0, #c6f3de, #c9daf8, #e4d7f5, #fcdee8, \#efa093, #ffd6a2, #fce8b3, #89d3b2, #a0eac9, #a4c2f4, #d0bcf1, #fbc8d9, \#e66550, #ffbc6b, #fcda83, #44b984, #68dfa9, #6d9eeb, #b694e8, #f7a7c0, \#cc3a21, #eaa041, #f2c960, #149e60, #3dc789, #3c78d8, #8e63ce, #e07798, \#ac2b16, #cf8933, #d5ae49, #0b804b, #2a9c68, #285bac, #653e9b, #b65775, \#822111, #a46a21, #aa8831, #076239, #1a764d, #1c4587, #41236d, #83334c, \#464646, #e7e7e7, #0d3472, #b6cff5, #0d3b44, #98d7e4, #3d188e, #e3d7ff, \#711a36, #fbd3e0, #8a1c0a, #f2b2a8, #7a2e0b, #ffc8af, #7a4706, #ffdeb5, \#594c05, #fbe983, #684e07, #fdedc1, #0b4f30, #b3efd3, #04502e, #a2dcc1, \#c2c2c2, #4986e7, #2da2bb, #b99aff, #994a64, #f691b2, #ff7537, #ffad46, \#662e37, #ebdbde, #cca6ac, #094228, #42d692, #16a765, #757575, #1e53b8, \#007286, #7858c3, #c2185b, #d93025, #54240e, #633e04, #521d28, #202124, \#083018
    #[serde(rename = "textColor", default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ListLabelsResponse {
    /// List of labels. Note that each label resource only contains an `id`, `name`, `messageListVisibility`, `labelListVisibility`, and `type`. The [`labels.get`](https://developers.google.com/workspace/gmail/api/v1/reference/users/labels/get) method can fetch additional label details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<Label>>,
}

/// A collection of messages representing a conversation.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Thread {
    /// The ID of the last history record that modified this thread.
    #[serde(
        rename = "historyId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize",
        serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"
    )]
    pub history_id: Option<i64>,
    /// The unique ID of the thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The list of messages in the thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<Message>>,
    /// A short part of the message text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ListThreadsResponse {
    /// Page token to retrieve the next page of results in the list.
    #[serde(
        rename = "nextPageToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_page_token: Option<String>,
    /// Estimated total number of results.
    #[serde(
        rename = "resultSizeEstimate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub result_size_estimate: Option<u32>,
    /// List of threads. Note that each thread resource does not contain a list of `messages`. The list of `messages` for a given thread can be fetched using the [`threads.get`](https://developers.google.com/workspace/gmail/api/v1/reference/users/threads/get) method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threads: Option<Vec<Thread>>,
}

impl crate::utils::request::Paginated for ListThreadsResponse {
    type Item = Thread;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<Thread> {
        self.threads.unwrap_or_default()
    }
}

/// A record of a change to the user's mailbox. Each history change may affect multiple messages in multiple ways.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct History {
    /// The mailbox sequence ID.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize",
        serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"
    )]
    pub id: Option<i64>,
    /// Labels added to messages in this history record.
    #[serde(
        rename = "labelsAdded",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub labels_added: Option<Vec<HistoryLabelAdded>>,
    /// Labels removed from messages in this history record.
    #[serde(
        rename = "labelsRemoved",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub labels_removed: Option<Vec<HistoryLabelRemoved>>,
    /// List of messages changed in this history record. The fields for specific change types, such as `messagesAdded` may duplicate messages in this field. We recommend using the specific change-type fields instead of this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<Message>>,
    /// Messages added to the mailbox in this history record.
    #[serde(
        rename = "messagesAdded",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub messages_added: Option<Vec<HistoryMessageAdded>>,
    /// Messages deleted (not Trashed) from the mailbox in this history record.
    #[serde(
        rename = "messagesDeleted",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub messages_deleted: Option<Vec<HistoryMessageDeleted>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct HistoryLabelAdded {
    /// Label IDs added to the message.
    #[serde(rename = "labelIds", default, skip_serializing_if = "Option::is_none")]
    pub label_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct HistoryLabelRemoved {
    /// Label IDs removed from the message.
    #[serde(rename = "labelIds", default, skip_serializing_if = "Option::is_none")]
    pub label_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct HistoryMessageAdded {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct HistoryMessageDeleted {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ListHistoryResponse {
    /// List of history records. Any `messages` contained in the response will typically only have `id` and `threadId` fields populated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<History>>,
    /// The ID of the mailbox's current history record.
    #[serde(
        rename = "historyId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize",
        serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"
    )]
    pub history_id: Option<i64>,
    /// Page token to retrieve the next page of results in the list.
    #[serde(
        rename = "nextPageToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_page_token: Option<String>,
}

impl crate::utils::request::Paginated for ListHistoryResponse {
    type Item = History;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<History> {
        self.history.unwrap_or_default()
    }
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct BatchModifyMessagesRequest {
    /// A list of Classification Label values to add. If a Classification Label with the same label ID is already applied to the message, fields with existing field IDs will be updated and fields with new field IDs will be added. There's a limit of 20 Classification Label values per request. If the message is already classified and the final total number of Classification Label values exceeds the maximum allowed number of Classification Label values per message, the modification fails.
    #[serde(
        rename = "addClassificationLabels",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub add_classification_labels: Option<Vec<ClassificationLabelValue>>,
    /// A list of label IDs to add to messages.
    #[serde(
        rename = "addLabelIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub add_label_ids: Option<Vec<String>>,
    /// The IDs of the messages to modify. There is a limit of 1000 ids per request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
    /// A list of Classification Label values to remove from messages.
    #[serde(
        rename = "removeClassificationLabelIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub remove_classification_label_ids: Option<Vec<String>>,
    /// A list of label IDs to remove from messages.
    #[serde(
        rename = "removeLabelIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub remove_label_ids: Option<Vec<String>>,
}

/// Classification Labels applied to the email message. Classification Labels are different from Gmail inbox labels. Only used for Google Workspace accounts. [Learn more about classification labels](https://support.google.com/a/answer/9292382).
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ClassificationLabelValue {
    /// Field values for the given classification label ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<ClassificationLabelFieldValue>>,
    /// Required. The canonical or raw alphanumeric classification label ID. Maps to the ID field of the Google Drive Label resource.
    #[serde(rename = "labelId", default, skip_serializing_if = "Option::is_none")]
    pub label_id: Option<String>,
}

/// Field values for a classification label.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ClassificationLabelFieldValue {
    /// Required. The field ID for the Classification Label Value. Maps to the ID field of the Google Drive `Label.Field` object.
    #[serde(rename = "fieldId", default, skip_serializing_if = "Option::is_none")]
    pub field_id: Option<String>,
    /// Selection choice ID for the selection option. Should only be set if the field type is `SELECTION` in the Google Drive `Label.Field` object. Maps to the id field of the Google Drive `Label.Field.SelectionOptions` resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct BatchDeleteMessagesRequest {
    /// The IDs of the messages to delete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ModifyThreadRequest {
    /// A list of IDs of labels to add to this thread. You can add up to 100 labels with each update.
    #[serde(
        rename = "addLabelIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub add_label_ids: Option<Vec<String>>,
    /// A list of IDs of labels to remove from this thread. You can remove up to 100 labels with each update.
    #[serde(
        rename = "removeLabelIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub remove_label_ids: Option<Vec<String>>,
}
