// Generated from the discovery document; see the module documentation.
#![allow(deprecated)]
#![allow(
    rustdoc::bare_urls,
    rustdoc::invalid_html_tags,
    rustdoc::broken_intra_doc_links
)]
#![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An attachment to a note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Attachment {
    /// The MIME types (IANA media types) in which the attachment is available.
    #[serde(rename = "mimeType", default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<Vec<String>>,
    /// The resource name;
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The request to add one or more permissions on the note. Currently, only the `WRITER` role may be specified. If adding a permission fails, then the entire request fails and no changes are made.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct BatchCreatePermissionsRequest {
    /// The request message specifying the resources to create.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requests: Option<Vec<CreatePermissionRequest>>,
}

/// The request to add a single permission on the note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct CreatePermissionRequest {
    /// Required. The parent note where this permission will be created. Format: `notes/{note}`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Required. The permission to create. One of Permission.email, User.email or Group.email must be supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<Permission>,
}

/// A single permission on the note. Associates a `member` with a `role`.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Permission {
    /// Output only. Whether this member has been deleted. If the member is recovered, this value is set to false and the recovered member retains the role on the note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted: Option<bool>,
    /// The email associated with the member. If set on create, the `email` field in the `User` or `Group` message must either be empty or match this field. On read, may be unset if the member does not have an associated email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Output only. The Google Family to which this role applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<Family>,
    /// Output only. The group to which this role applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Group>,
    /// Output only. The resource name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The role granted by this permission. The role determines the entity’s ability to read, write, and share notes.
    ///
    /// Possible values:
    /// * `ROLE_UNSPECIFIED` - An undefined role.
    /// * `OWNER` - A role granting full access. This role cannot be added or removed. Defined by the creator of the note.
    /// * `WRITER` - A role granting the ability to contribute content and modify note permissions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Output only. The user to whom this role applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// Describes a single Google Family.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Family {}

/// Describes a single Group.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Group {
    /// The group email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// Describes a single user.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct User {
    /// The user's email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// The response for creating permissions on a note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct BatchCreatePermissionsResponse {
    /// Permissions created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<Permission>>,
}

/// The request to remove one or more permissions from a note. A permission with the `OWNER` role can't be removed. If removing a permission fails, then the entire request fails and no changes are made. Returns a 400 bad request error if a specified permission does not exist on the note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct BatchDeletePermissionsRequest {
    /// Required. The names of the permissions to delete. Format: `notes/{note}/permissions/{permission}`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<String>>,
}

/// A generic empty message that you can re-use to avoid defining duplicated empty messages in your APIs. A typical example is to use it as the request or the response type of an API method. For instance: service Foo { rpc Bar(google.protobuf.Empty) returns (google.protobuf.Empty); }
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Empty {}

/// The list of items for a single list note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ListContent {
    /// The items in the list. The number of items must be less than 1,000.
    #[serde(rename = "listItems", default, skip_serializing_if = "Option::is_none")]
    pub list_items: Option<Vec<ListItem>>,
}

/// A single list item in a note's list.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ListItem {
    /// Whether this item has been checked off or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    /// If set, list of list items nested under this list item. Only one level of nesting is allowed.
    #[serde(
        rename = "childListItems",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub child_list_items: Option<Vec<ListItem>>,
    /// The text of this item. Length must be less than 1,000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextContent>,
}

/// The block of text for a single text section or list item.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct TextContent {
    /// The text of the note. The limits on this vary with the specific field using this type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The response when listing a page of notes.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct ListNotesResponse {
    /// Next page's `page_token` field.
    #[serde(
        rename = "nextPageToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_page_token: Option<String>,
    /// A page of notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<Note>>,
}

impl crate::utils::request::Paginated for ListNotesResponse {
    type Item = Note;

    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }

    fn into_items(self) -> Vec<Note> {
        self.notes.unwrap_or_default()
    }
}

/// A single note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Note {
    /// Output only. The attachments attached to this note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<Attachment>>,
    /// The body of the note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Section>,
    /// Output only. When this note was created.
    #[serde(
        rename = "createTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Output only. The resource name of this note. See general note on identifiers in KeepService.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Output only. The list of permissions set on the note. Contains at least one entry for the note owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<Permission>>,
    /// The title of the note. Length must be less than 1,000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Output only. When this note was trashed. If `trashed`, the note is eventually deleted. If the note is not trashed, this field is not set (and the trashed field is `false`).
    #[serde(rename = "trashTime", default, skip_serializing_if = "Option::is_none")]
    pub trash_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Output only. `true` if this note has been trashed. If trashed, the note is eventually deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trashed: Option<bool>,
    /// Output only. When this note was last modified.
    #[serde(
        rename = "updateTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// The content of the note.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]
pub struct Section {
    /// Used if this section's content is a list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<ListContent>,
    /// Used if this section's content is a block of text. The length of the text content must be less than 20,000 characters when creating a note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextContent>,
}
