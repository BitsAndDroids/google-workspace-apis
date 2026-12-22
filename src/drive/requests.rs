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

pub(crate) const BASE_URL: &str = "https://www.googleapis.com/drive/v3/";

/// Indicates that the client is not yet initialized with a specific request.
pub struct Uninitialized;

/// Request mode for `drive.about.get`.
pub struct AboutGetMode;
/// Request mode for `drive.accessproposals.get`.
pub struct AccessproposalsGetMode;
/// Request mode for `drive.accessproposals.list`.
pub struct AccessproposalsListMode;
/// Request mode for `drive.accessproposals.resolve`.
pub struct AccessproposalsResolveMode;
/// Request mode for `drive.approvals.approve`.
pub struct ApprovalsApproveMode;
/// Request mode for `drive.approvals.cancel`.
pub struct ApprovalsCancelMode;
/// Request mode for `drive.approvals.comment`.
pub struct ApprovalsCommentMode;
/// Request mode for `drive.approvals.decline`.
pub struct ApprovalsDeclineMode;
/// Request mode for `drive.approvals.get`.
pub struct ApprovalsGetMode;
/// Request mode for `drive.approvals.list`.
pub struct ApprovalsListMode;
/// Request mode for `drive.approvals.reassign`.
pub struct ApprovalsReassignMode;
/// Request mode for `drive.approvals.start`.
pub struct ApprovalsStartMode;
/// Request mode for `drive.apps.get`.
pub struct AppsGetMode;
/// Request mode for `drive.apps.list`.
pub struct AppsListMode;
/// Request mode for `drive.changes.getStartPageToken`.
pub struct ChangesGetStartPageTokenMode;
/// Request mode for `drive.changes.list`.
pub struct ChangesListMode;
/// Request mode for `drive.changes.watch`.
pub struct ChangesWatchMode;
/// Request mode for `drive.channels.stop`.
pub struct ChannelsStopMode;
/// Request mode for `drive.comments.create`.
pub struct CommentsCreateMode;
/// Request mode for `drive.comments.delete`.
pub struct CommentsDeleteMode;
/// Request mode for `drive.comments.get`.
pub struct CommentsGetMode;
/// Request mode for `drive.comments.list`.
pub struct CommentsListMode;
/// Request mode for `drive.comments.update`.
pub struct CommentsUpdateMode;
/// Request mode for `drive.drives.create`.
pub struct DrivesCreateMode;
/// Request mode for `drive.drives.delete`.
pub struct DrivesDeleteMode;
/// Request mode for `drive.drives.get`.
pub struct DrivesGetMode;
/// Request mode for `drive.drives.hide`.
pub struct DrivesHideMode;
/// Request mode for `drive.drives.list`.
pub struct DrivesListMode;
/// Request mode for `drive.drives.unhide`.
pub struct DrivesUnhideMode;
/// Request mode for `drive.drives.update`.
pub struct DrivesUpdateMode;
/// Request mode for `drive.files.copy`.
pub struct FilesCopyMode;
/// Request mode for `drive.files.create`.
pub struct FilesCreateMode;
/// Request mode for `drive.files.delete`.
pub struct FilesDeleteMode;
/// Request mode for `drive.files.download`.
pub struct FilesDownloadMode;
/// Request mode for `drive.files.emptyTrash`.
pub struct FilesEmptyTrashMode;
/// Request mode for `drive.files.export`.
pub struct FilesExportMode;
/// Request mode for `drive.files.generateCseToken`.
pub struct FilesGenerateCseTokenMode;
/// Request mode for `drive.files.generateIds`.
pub struct FilesGenerateIdsMode;
/// Request mode for `drive.files.get`.
pub struct FilesGetMode;
/// Request mode for `drive.files.list`.
pub struct FilesListMode;
/// Request mode for `drive.files.listLabels`.
pub struct FilesListLabelsMode;
/// Request mode for `drive.files.modifyLabels`.
pub struct FilesModifyLabelsMode;
/// Request mode for `drive.files.update`.
pub struct FilesUpdateMode;
/// Request mode for `drive.files.watch`.
pub struct FilesWatchMode;
/// Request mode for `drive.operations.get`.
pub struct OperationsGetMode;
/// Request mode for `drive.permissions.create`.
pub struct PermissionsCreateMode;
/// Request mode for `drive.permissions.delete`.
pub struct PermissionsDeleteMode;
/// Request mode for `drive.permissions.get`.
pub struct PermissionsGetMode;
/// Request mode for `drive.permissions.list`.
pub struct PermissionsListMode;
/// Request mode for `drive.permissions.update`.
pub struct PermissionsUpdateMode;
/// Request mode for `drive.replies.create`.
pub struct RepliesCreateMode;
/// Request mode for `drive.replies.delete`.
pub struct RepliesDeleteMode;
/// Request mode for `drive.replies.get`.
pub struct RepliesGetMode;
/// Request mode for `drive.replies.list`.
pub struct RepliesListMode;
/// Request mode for `drive.replies.update`.
pub struct RepliesUpdateMode;
/// Request mode for `drive.revisions.delete`.
pub struct RevisionsDeleteMode;
/// Request mode for `drive.revisions.get`.
pub struct RevisionsGetMode;
/// Request mode for `drive.revisions.list`.
pub struct RevisionsListMode;
/// Request mode for `drive.revisions.update`.
pub struct RevisionsUpdateMode;
/// Request mode for `drive.teamdrives.create`.
pub struct TeamdrivesCreateMode;
/// Request mode for `drive.teamdrives.delete`.
pub struct TeamdrivesDeleteMode;
/// Request mode for `drive.teamdrives.get`.
pub struct TeamdrivesGetMode;
/// Request mode for `drive.teamdrives.list`.
pub struct TeamdrivesListMode;
/// Request mode for `drive.teamdrives.update`.
pub struct TeamdrivesUpdateMode;

/// Client for the Google Drive API.
///
/// The generic type parameter `T` determines the request mode, which affects which
/// methods are available. `B` is the type of the request body.
pub struct DriveClient<'a, T = Uninitialized, B = ()> {
    pub(super) request: Request<'a>,
    pub(super) body: Option<B>,
    _mode: std::marker::PhantomData<T>,
}

impl<'a> DriveClient<'a, Uninitialized, ()> {
    /// Creates a new client using the provided Google client for authentication.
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
        url: String,
        body: Option<B>,
    ) -> DriveClient<'a, M, B> {
        let mut builder = DriveClient {
            request: self.request,
            body,
            _mode: std::marker::PhantomData,
        };
        builder.request.url = url;
        builder.request.method = method;
        builder
    }

    /// Gets information about the user, the user's Drive, and system capabilities. For more information, see [Return user info](https://developers.google.com/workspace/drive/api/guides/user-info). Required: The `fields` parameter must be set. To return the exact fields you need, see [Return specific fields](https://developers.google.com/workspace/drive/api/guides/fields-parameter).
    ///
    /// `GET about`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_about()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_about(self) -> DriveClient<'a, AboutGetMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}about"), None)
    }

    /// Retrieves an access proposal by ID. For more information, see [Manage pending access proposals](https://developers.google.com/workspace/drive/api/guides/pending-access).
    ///
    /// `GET files/{fileId}/accessproposals/{proposalId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the item the request is on.
    /// * `proposal_id` - Required. The ID of the access proposal to resolve.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_access_proposal("file_id", "proposal_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_access_proposal(
        self,
        file_id: &str,
        proposal_id: &str,
    ) -> DriveClient<'a, AccessproposalsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/accessproposals/{}",
                encode_segment(file_id),
                encode_segment(proposal_id)
            ),
            None,
        )
    }

    /// List the access proposals on a file. For more information, see [Manage pending access proposals](https://developers.google.com/workspace/drive/api/guides/pending-access). Note: Only approvers are able to list access proposals on a file. If the user isn't an approver, a 403 error is returned.
    ///
    /// `GET files/{fileId}/accessproposals`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the item the request is on.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_access_proposals("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_access_proposals(
        self,
        file_id: &str,
    ) -> DriveClient<'a, AccessproposalsListMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/accessproposals",
                encode_segment(file_id)
            ),
            None,
        )
    }

    /// Approves or denies an access proposal. For more information, see [Manage pending access proposals](https://developers.google.com/workspace/drive/api/guides/pending-access).
    ///
    /// `POST files/{fileId}/accessproposals/{proposalId}:resolve`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the item the request is on.
    /// * `proposal_id` - Required. The ID of the access proposal to resolve.
    /// * `resolve_access_proposal_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .resolve_access_proposal("file_id", "proposal_id", ResolveAccessProposalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn resolve_access_proposal(
        self,
        file_id: &str,
        proposal_id: &str,
        resolve_access_proposal_request: ResolveAccessProposalRequest,
    ) -> DriveClient<'a, AccessproposalsResolveMode, ResolveAccessProposalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/accessproposals/{}:resolve",
                encode_segment(file_id),
                encode_segment(proposal_id)
            ),
            Some(resolve_access_proposal_request),
        )
    }

    /// Approves an approval. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals). This is used to update the ReviewerResponse of the requesting user with a Response of `APPROVED`. If this is the last required reviewer response, this also completes the approval and sets the approval Status to `APPROVED`.
    ///
    /// `POST files/{fileId}/approvals/{approvalId}:approve`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    /// * `approval_id` - Required. The ID of the approval to approve.
    /// * `approve_approval_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .approve_approval("file_id", "approval_id", ApproveApprovalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn approve_approval(
        self,
        file_id: &str,
        approval_id: &str,
        approve_approval_request: ApproveApprovalRequest,
    ) -> DriveClient<'a, ApprovalsApproveMode, ApproveApprovalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/approvals/{}:approve",
                encode_segment(file_id),
                encode_segment(approval_id)
            ),
            Some(approve_approval_request),
        )
    }

    /// Cancels an approval. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals). Updates the approval Status to `CANCELLED`. This can be called by any user with the `writer` permission on the file while the approval Status is `IN_PROGRESS`.
    ///
    /// `POST files/{fileId}/approvals/{approvalId}:cancel`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    /// * `approval_id` - Required. The ID of the approval to cancel.
    /// * `cancel_approval_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .cancel_approval("file_id", "approval_id", CancelApprovalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn cancel_approval(
        self,
        file_id: &str,
        approval_id: &str,
        cancel_approval_request: CancelApprovalRequest,
    ) -> DriveClient<'a, ApprovalsCancelMode, CancelApprovalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/approvals/{}:cancel",
                encode_segment(file_id),
                encode_segment(approval_id)
            ),
            Some(cancel_approval_request),
        )
    }

    /// Comments on an approval. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals). This sends a notification to both the initiator and the reviewers. Additionally, a message is also added to the approval activity log.
    ///
    /// `POST files/{fileId}/approvals/{approvalId}:comment`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    /// * `approval_id` - Required. The ID of the approval to comment on.
    /// * `comment_approval_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .comment_approval("file_id", "approval_id", CommentApprovalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn comment_approval(
        self,
        file_id: &str,
        approval_id: &str,
        comment_approval_request: CommentApprovalRequest,
    ) -> DriveClient<'a, ApprovalsCommentMode, CommentApprovalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/approvals/{}:comment",
                encode_segment(file_id),
                encode_segment(approval_id)
            ),
            Some(comment_approval_request),
        )
    }

    /// Declines an approval. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals). This is used to update the ReviewerResponse of the requesting user with a Response of `DECLINED`. This also completes the approval and sets the approval Status to `DECLINED`.
    ///
    /// `POST files/{fileId}/approvals/{approvalId}:decline`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    /// * `approval_id` - Required. The ID of the approval to decline.
    /// * `decline_approval_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .decline_approval("file_id", "approval_id", DeclineApprovalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn decline_approval(
        self,
        file_id: &str,
        approval_id: &str,
        decline_approval_request: DeclineApprovalRequest,
    ) -> DriveClient<'a, ApprovalsDeclineMode, DeclineApprovalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/approvals/{}:decline",
                encode_segment(file_id),
                encode_segment(approval_id)
            ),
            Some(decline_approval_request),
        )
    }

    /// Gets an approval by ID. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals).
    ///
    /// `GET files/{fileId}/approvals/{approvalId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    /// * `approval_id` - Required. The ID of the approval.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_approval("file_id", "approval_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_approval(
        self,
        file_id: &str,
        approval_id: &str,
    ) -> DriveClient<'a, ApprovalsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/approvals/{}",
                encode_segment(file_id),
                encode_segment(approval_id)
            ),
            None,
        )
    }

    /// Lists the approvals on a file. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals). By default, this method returns a minimal response that may not include the items array. To retrieve approval details, you must explicitly specify the fields you want using the `fields` query parameter. To return the exact fields you need, see [Return specific fields](https://developers.google.com/workspace/drive/api/guides/fields-parameter).
    ///
    /// `GET files/{fileId}/approvals`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_approvals("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_approvals(self, file_id: &str) -> DriveClient<'a, ApprovalsListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}/approvals", encode_segment(file_id)),
            None,
        )
    }

    /// Reassigns the reviewers on an approval. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals). Adds or replaces reviewers in the ReviewerResponse of the approval. This can be called by any user with the `writer` permission on the file while the approval Status is `IN_PROGRESS` and the Response for the reviewer being reassigned is `NO_RESPONSE`. A user with the `reader` permission can only reassign an approval that's assigned to themselves. Removing a reviewer isn't allowed.
    ///
    /// `POST files/{fileId}/approvals/{approvalId}:reassign`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is on.
    /// * `approval_id` - Required. The ID of the approval to reassign.
    /// * `reassign_approval_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .reassign_approval("file_id", "approval_id", ReassignApprovalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn reassign_approval(
        self,
        file_id: &str,
        approval_id: &str,
        reassign_approval_request: ReassignApprovalRequest,
    ) -> DriveClient<'a, ApprovalsReassignMode, ReassignApprovalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/approvals/{}:reassign",
                encode_segment(file_id),
                encode_segment(approval_id)
            ),
            Some(reassign_approval_request),
        )
    }

    /// Starts an approval on a file. For more information, see [Manage approvals](https://developers.google.com/workspace/drive/api/guides/approvals).
    ///
    /// `POST files/{fileId}/approvals:start`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file that the approval is created on.
    /// * `start_approval_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .start_approval("file_id", StartApprovalRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn start_approval(
        self,
        file_id: &str,
        start_approval_request: StartApprovalRequest,
    ) -> DriveClient<'a, ApprovalsStartMode, StartApprovalRequest> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/approvals:start",
                encode_segment(file_id)
            ),
            Some(start_approval_request),
        )
    }

    /// Gets a specific app. For more information, see [Return user info](https://developers.google.com/workspace/drive/api/guides/user-info).
    ///
    /// `GET apps/{appId}`
    ///
    /// # Arguments
    ///
    /// * `app_id` - The ID of the app.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_app("app_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_app(self, app_id: &str) -> DriveClient<'a, AppsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}apps/{}", encode_segment(app_id)),
            None,
        )
    }

    /// Lists a user's installed apps. For more information, see [Return user info](https://developers.google.com/workspace/drive/api/guides/user-info).
    ///
    /// `GET apps`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_apps()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_apps(self) -> DriveClient<'a, AppsListMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}apps"), None)
    }

    /// Gets the starting pageToken for listing future changes. For more information, see [Retrieve changes](https://developers.google.com/workspace/drive/api/guides/manage-changes).
    ///
    /// `GET changes/startPageToken`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_changes_start_page_token()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_changes_start_page_token(self) -> DriveClient<'a, ChangesGetStartPageTokenMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}changes/startPageToken"),
            None,
        )
    }

    /// Lists the changes for a user or shared drive. For more information, see [Retrieve changes](https://developers.google.com/workspace/drive/api/guides/manage-changes).
    ///
    /// `GET changes`
    ///
    /// # Arguments
    ///
    /// * `page_token` - The token for continuing a previous list request on the next page. This should be set to the value of 'nextPageToken' from the previous response or to the response from the getStartPageToken method.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_changes("page_token")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_changes(self, page_token: &str) -> DriveClient<'a, ChangesListMode, ()> {
        let mut builder = self.into_mode(Method::GET, format!("{BASE_URL}changes"), None);
        builder.request.set_param("pageToken", page_token);
        builder
    }

    /// Subscribes to changes for a user. For more information, see [Notifications for resource changes](https://developers.google.com/workspace/drive/api/guides/push).
    ///
    /// `POST changes/watch`
    ///
    /// # Arguments
    ///
    /// * `page_token` - The token for continuing a previous list request on the next page. This should be set to the value of 'nextPageToken' from the previous response or to the response from the getStartPageToken method.
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .watch_changes("page_token", Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn watch_changes(
        self,
        page_token: &str,
        channel: Channel,
    ) -> DriveClient<'a, ChangesWatchMode, Channel> {
        let mut builder = self.into_mode(
            Method::POST,
            format!("{BASE_URL}changes/watch"),
            Some(channel),
        );
        builder.request.set_param("pageToken", page_token);
        builder
    }

    /// Stops watching resources through this channel. For more information, see [Notifications for resource changes](https://developers.google.com/workspace/drive/api/guides/push).
    ///
    /// `POST channels/stop`
    ///
    /// # Arguments
    ///
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .stop_channel(Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn stop_channel(self, channel: Channel) -> DriveClient<'a, ChannelsStopMode, Channel> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}channels/stop"),
            Some(channel),
        )
    }

    /// Creates a comment on a file. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments). Required: The `fields` parameter must be set. To return the exact fields you need, see [Return specific fields](https://developers.google.com/workspace/drive/api/guides/fields-parameter).
    ///
    /// `POST files/{fileId}/comments`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .create_comment("file_id", Comment::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_comment(
        self,
        file_id: &str,
        comment: Comment,
    ) -> DriveClient<'a, CommentsCreateMode, Comment> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}files/{}/comments", encode_segment(file_id)),
            Some(comment),
        )
    }

    /// Deletes a comment. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments).
    ///
    /// `DELETE files/{fileId}/comments/{commentId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_comment("file_id", "comment_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_comment(
        self,
        file_id: &str,
        comment_id: &str,
    ) -> DriveClient<'a, CommentsDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}files/{}/comments/{}",
                encode_segment(file_id),
                encode_segment(comment_id)
            ),
            None,
        )
    }

    /// Gets a comment by ID. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments). Required: The `fields` parameter must be set. To return the exact fields you need, see [Return specific fields](https://developers.google.com/workspace/drive/api/guides/fields-parameter).
    ///
    /// `GET files/{fileId}/comments/{commentId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_comment("file_id", "comment_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_comment(
        self,
        file_id: &str,
        comment_id: &str,
    ) -> DriveClient<'a, CommentsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/comments/{}",
                encode_segment(file_id),
                encode_segment(comment_id)
            ),
            None,
        )
    }

    /// Lists a file's comments. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments). Required: The `fields` parameter must be set. To return the exact fields you need, see [Return specific fields](https://developers.google.com/workspace/drive/api/guides/fields-parameter).
    ///
    /// `GET files/{fileId}/comments`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_comments("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_comments(self, file_id: &str) -> DriveClient<'a, CommentsListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}/comments", encode_segment(file_id)),
            None,
        )
    }

    /// Updates a comment with patch semantics. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments). Required: The `fields` parameter must be set. To return the exact fields you need, see [Return specific fields](https://developers.google.com/workspace/drive/api/guides/fields-parameter).
    ///
    /// `PATCH files/{fileId}/comments/{commentId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    /// * `comment` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_comment("file_id", "comment_id", Comment::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_comment(
        self,
        file_id: &str,
        comment_id: &str,
        comment: Comment,
    ) -> DriveClient<'a, CommentsUpdateMode, Comment> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}files/{}/comments/{}",
                encode_segment(file_id),
                encode_segment(comment_id)
            ),
            Some(comment),
        )
    }

    /// Creates a shared drive. For more information, see [Manage shared drives](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives).
    ///
    /// `POST drives`
    ///
    /// # Arguments
    ///
    /// * `request_id` - Required. An ID, such as a random UUID, which uniquely identifies this user's request for idempotent creation of a shared drive. A repeated request by the same user and with the same request ID will avoid creating duplicates by attempting to create the same shared drive. If the shared drive already exists a 409 error will be returned.
    /// * `drive` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .create_drive("request_id", Drive::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_drive(
        self,
        request_id: &str,
        drive: Drive,
    ) -> DriveClient<'a, DrivesCreateMode, Drive> {
        let mut builder = self.into_mode(Method::POST, format!("{BASE_URL}drives"), Some(drive));
        builder.request.set_param("requestId", request_id);
        builder
    }

    /// Permanently deletes a shared drive for which the user is an `organizer`. The shared drive cannot contain any untrashed items. For more information, see [Manage shared drives](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives).
    ///
    /// `DELETE drives/{driveId}`
    ///
    /// # Arguments
    ///
    /// * `drive_id` - The ID of the shared drive.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_drive("drive_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_drive(self, drive_id: &str) -> DriveClient<'a, DrivesDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}drives/{}", encode_segment(drive_id)),
            None,
        )
    }

    /// Gets a shared drive's metadata by ID. For more information, see [Manage shared drives](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives).
    ///
    /// `GET drives/{driveId}`
    ///
    /// # Arguments
    ///
    /// * `drive_id` - The ID of the shared drive.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_drive("drive_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_drive(self, drive_id: &str) -> DriveClient<'a, DrivesGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}drives/{}", encode_segment(drive_id)),
            None,
        )
    }

    /// Hides a shared drive from the default view. For more information, see [Manage shared drives](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives).
    ///
    /// `POST drives/{driveId}/hide`
    ///
    /// # Arguments
    ///
    /// * `drive_id` - The ID of the shared drive.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .hide_drive("drive_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn hide_drive(self, drive_id: &str) -> DriveClient<'a, DrivesHideMode, ()> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}drives/{}/hide", encode_segment(drive_id)),
            None,
        )
    }

    ///  Lists the user's shared drives. This method accepts the `q` parameter, which is a search query combining one or more search terms. For more information, see the [Search for shared drives](https://developers.google.com/workspace/drive/api/guides/search-shareddrives) guide.
    ///
    /// `GET drives`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_drives()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_drives(self) -> DriveClient<'a, DrivesListMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}drives"), None)
    }

    /// Restores a shared drive to the default view. For more information, see [Manage shared drives](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives).
    ///
    /// `POST drives/{driveId}/unhide`
    ///
    /// # Arguments
    ///
    /// * `drive_id` - The ID of the shared drive.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .unhide_drive("drive_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn unhide_drive(self, drive_id: &str) -> DriveClient<'a, DrivesUnhideMode, ()> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}drives/{}/unhide", encode_segment(drive_id)),
            None,
        )
    }

    /// Updates the metadata for a shared drive. For more information, see [Manage shared drives](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives).
    ///
    /// `PATCH drives/{driveId}`
    ///
    /// # Arguments
    ///
    /// * `drive_id` - The ID of the shared drive.
    /// * `drive` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_drive("drive_id", Drive::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_drive(
        self,
        drive_id: &str,
        drive: Drive,
    ) -> DriveClient<'a, DrivesUpdateMode, Drive> {
        self.into_mode(
            Method::PATCH,
            format!("{BASE_URL}drives/{}", encode_segment(drive_id)),
            Some(drive),
        )
    }

    /// Creates a copy of a file and applies any requested updates with patch semantics. For more information, see [Create and manage files](https://developers.google.com/workspace/drive/api/guides/create-file).
    ///
    /// `POST files/{fileId}/copy`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `file` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .copy_file("file_id", File::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn copy_file(self, file_id: &str, file: File) -> DriveClient<'a, FilesCopyMode, File> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}files/{}/copy", encode_segment(file_id)),
            Some(file),
        )
    }

    ///  Creates a file. For more information, see [Create and manage files](https://developers.google.com/workspace/drive/api/guides/create-file). This method supports an */upload* URI and accepts uploaded media with the following characteristics: - *Maximum file size:* 5,120 GB - *Accepted Media MIME types:* `*/*` (Specify a valid MIME type, rather than the literal `*/*` value. The literal `*/*` is only used to indicate that any valid MIME type can be uploaded. For more information, see [Google Workspace and Google Drive supported MIME types](https://developers.google.com/workspace/drive/api/guides/mime-types).) For more information on uploading files, see [Upload file data](https://developers.google.com/workspace/drive/api/guides/manage-uploads). Apps creating shortcuts with the `create` method must specify the MIME type `application/vnd.google-apps.shortcut`. Apps should specify a file extension in the `name` property when inserting files with the API. For example, an operation to insert a JPEG file should specify something like `"name": "cat.jpg"` in the metadata. Subsequent `GET` requests include the read-only `fileExtension` property populated with the extension originally specified in the `name` property. When a Google Drive user requests to download a file, or when the file is downloaded through the sync client, Drive builds a full filename (with extension) based on the name. In cases where the extension is missing, Drive attempts to determine the extension based on the file's MIME type.
    ///
    /// `POST files`
    ///
    /// # Arguments
    ///
    /// * `file` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .create_file(File::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_file(self, file: File) -> DriveClient<'a, FilesCreateMode, File> {
        self.into_mode(Method::POST, format!("{BASE_URL}files"), Some(file))
    }

    /// Permanently deletes a file owned by the user without moving it to the trash. For more information, see [Trash or delete files and folders](https://developers.google.com/workspace/drive/api/guides/delete). If the file belongs to a shared drive, the user must be an `organizer` on the parent folder. If the target is a folder, all descendants owned by the user are also deleted.
    ///
    /// `DELETE files/{fileId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_file("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_file(self, file_id: &str) -> DriveClient<'a, FilesDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}files/{}", encode_segment(file_id)),
            None,
        )
    }

    /// Downloads the content of a file. For more information, see [Download and export files](https://developers.google.com/workspace/drive/api/guides/manage-downloads). Operations are valid for 24 hours from the time of creation.
    ///
    /// `POST files/{fileId}/download`
    ///
    /// # Arguments
    ///
    /// * `file_id` - Required. The ID of the file to download.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .download_file("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn download_file(self, file_id: &str) -> DriveClient<'a, FilesDownloadMode, ()> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}files/{}/download", encode_segment(file_id)),
            None,
        )
    }

    /// Permanently deletes all of the user's trashed files. For more information, see [Trash or delete files and folders](https://developers.google.com/workspace/drive/api/guides/delete).
    ///
    /// `DELETE files/trash`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .empty_trash()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn empty_trash(self) -> DriveClient<'a, FilesEmptyTrashMode, ()> {
        self.into_mode(Method::DELETE, format!("{BASE_URL}files/trash"), None)
    }

    /// Exports a Google Workspace document to the requested MIME type and returns exported byte content. For more information, see [Download and export files](https://developers.google.com/workspace/drive/api/guides/manage-downloads). Note that the exported content is limited to 10 MB.
    ///
    /// `GET files/{fileId}/export`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `mime_type` - Required. The MIME type of the format requested for this export. For a list of supported MIME types, see [Export MIME types for Google Workspace documents](/workspace/drive/api/guides/ref-export-formats).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .export_file("file_id", "mime_type")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn export_file(
        self,
        file_id: &str,
        mime_type: &str,
    ) -> DriveClient<'a, FilesExportMode, ()> {
        let mut builder = self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}/export", encode_segment(file_id)),
            None,
        );
        builder.request.set_param("mimeType", mime_type);
        builder
    }

    /// Generates a CSE token which can be used to create or update CSE files.
    ///
    /// `GET files/generateCseToken`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .generate_cse_token()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn generate_cse_token(self) -> DriveClient<'a, FilesGenerateCseTokenMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/generateCseToken"),
            None,
        )
    }

    /// Generates a set of file IDs which can be provided in create or copy requests. For more information, see [Create and manage files](https://developers.google.com/workspace/drive/api/guides/create-file).
    ///
    /// `GET files/generateIds`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .generate_file_ids()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn generate_file_ids(self) -> DriveClient<'a, FilesGenerateIdsMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}files/generateIds"), None)
    }

    ///  Gets a file's metadata or content by ID. For more information, see [Search for files and folders](https://developers.google.com/workspace/drive/api/guides/search-files). If you provide the URL parameter `alt=media`, then the response includes the file contents in the response body. Downloading content with `alt=media` only works if the file is stored in Drive. To download Google Docs, Sheets, and Slides use [`files.export`](https://developers.google.com/workspace/drive/api/reference/rest/v3/files/export) instead. For more information, see [Download and export files](https://developers.google.com/workspace/drive/api/guides/manage-downloads).
    ///
    /// `GET files/{fileId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_file("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_file(self, file_id: &str) -> DriveClient<'a, FilesGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}", encode_segment(file_id)),
            None,
        )
    }

    ///  Lists the user's files. For more information, see [Search for files and folders](https://developers.google.com/workspace/drive/api/guides/search-files). This method accepts the `q` parameter, which is a search query combining one or more search terms. This method returns *all* files by default, including trashed files. If you don't want trashed files to appear in the list, use the `trashed=false` query parameter to remove trashed files from the results.
    ///
    /// `GET files`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_files()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_files(self) -> DriveClient<'a, FilesListMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}files"), None)
    }

    /// Lists the labels on a file. For more information, see [List labels on a file](https://developers.google.com/workspace/drive/api/guides/list-labels).
    ///
    /// `GET files/{fileId}/listLabels`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID for the file.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_file_labels("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_file_labels(self, file_id: &str) -> DriveClient<'a, FilesListLabelsMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}/listLabels", encode_segment(file_id)),
            None,
        )
    }

    /// Modifies the set of labels applied to a file. For more information, see [Set a label field on a file](https://developers.google.com/workspace/drive/api/guides/set-label). Returns a list of the labels that were added or modified.
    ///
    /// `POST files/{fileId}/modifyLabels`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file to which the labels belong.
    /// * `modify_labels_request` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .modify_file_labels("file_id", ModifyLabelsRequest::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn modify_file_labels(
        self,
        file_id: &str,
        modify_labels_request: ModifyLabelsRequest,
    ) -> DriveClient<'a, FilesModifyLabelsMode, ModifyLabelsRequest> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}files/{}/modifyLabels", encode_segment(file_id)),
            Some(modify_labels_request),
        )
    }

    ///  Updates a file's metadata, content, or both. When calling this method, only populate fields in the request that you want to modify. When updating fields, some fields might be changed automatically, such as `modifiedDate`. This method supports patch semantics. This method supports an */upload* URI and accepts uploaded media with the following characteristics: - *Maximum file size:* 5,120 GB - *Accepted Media MIME types:* `*/*` (Specify a valid MIME type, rather than the literal `*/*` value. The literal `*/*` is only used to indicate that any valid MIME type can be uploaded. For more information, see [Google Workspace and Google Drive supported MIME types](https://developers.google.com/workspace/drive/api/guides/mime-types).) For more information on uploading files, see [Upload file data](https://developers.google.com/workspace/drive/api/guides/manage-uploads).
    ///
    /// `PATCH files/{fileId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `file` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_file("file_id", File::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_file(self, file_id: &str, file: File) -> DriveClient<'a, FilesUpdateMode, File> {
        self.into_mode(
            Method::PATCH,
            format!("{BASE_URL}files/{}", encode_segment(file_id)),
            Some(file),
        )
    }

    /// Subscribes to changes to a file. For more information, see [Notifications for resource changes](https://developers.google.com/workspace/drive/api/guides/push).
    ///
    /// `POST files/{fileId}/watch`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `channel` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .watch_file("file_id", Channel::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn watch_file(
        self,
        file_id: &str,
        channel: Channel,
    ) -> DriveClient<'a, FilesWatchMode, Channel> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}files/{}/watch", encode_segment(file_id)),
            Some(channel),
        )
    }

    /// Gets the latest state of a long-running operation. Clients can use this method to poll the operation result at intervals as recommended by the API service.
    ///
    /// `GET operations/{name}`
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the operation resource.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_operation("name")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_operation(self, name: &str) -> DriveClient<'a, OperationsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}operations/{}", encode_segment(name)),
            None,
        )
    }

    /// Creates a permission for a file or shared drive. For more information, see [Share files, folders, and drives](https://developers.google.com/workspace/drive/api/guides/manage-sharing). **Warning:** Concurrent permission modifications (such as update or delete) on the same file, folder, or shared drive aren't supported across any users or clients; only the last update is applied.
    ///
    /// `POST files/{fileId}/permissions`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file or shared drive.
    /// * `permission` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .create_permission("file_id", Permission::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_permission(
        self,
        file_id: &str,
        permission: Permission,
    ) -> DriveClient<'a, PermissionsCreateMode, Permission> {
        self.into_mode(
            Method::POST,
            format!("{BASE_URL}files/{}/permissions", encode_segment(file_id)),
            Some(permission),
        )
    }

    /// Deletes a permission. For more information, see [Share files, folders, and drives](https://developers.google.com/workspace/drive/api/guides/manage-sharing). **Warning:** Concurrent permission modifications (such as update or delete) on the same file, folder, or shared drive aren't supported across any users or clients; only the last update is applied.
    ///
    /// `DELETE files/{fileId}/permissions/{permissionId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file or shared drive.
    /// * `permission_id` - The ID of the permission.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_permission("file_id", "permission_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_permission(
        self,
        file_id: &str,
        permission_id: &str,
    ) -> DriveClient<'a, PermissionsDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}files/{}/permissions/{}",
                encode_segment(file_id),
                encode_segment(permission_id)
            ),
            None,
        )
    }

    /// Gets a permission by ID. For more information, see [Share files, folders, and drives](https://developers.google.com/workspace/drive/api/guides/manage-sharing).
    ///
    /// `GET files/{fileId}/permissions/{permissionId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `permission_id` - The ID of the permission.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_permission("file_id", "permission_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_permission(
        self,
        file_id: &str,
        permission_id: &str,
    ) -> DriveClient<'a, PermissionsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/permissions/{}",
                encode_segment(file_id),
                encode_segment(permission_id)
            ),
            None,
        )
    }

    /// Lists a file's or shared drive's permissions. For more information, see [Share files, folders, and drives](https://developers.google.com/workspace/drive/api/guides/manage-sharing).
    ///
    /// `GET files/{fileId}/permissions`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file or shared drive.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_permissions("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_permissions(self, file_id: &str) -> DriveClient<'a, PermissionsListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}/permissions", encode_segment(file_id)),
            None,
        )
    }

    /// Updates a permission with patch semantics. For more information, see [Share files, folders, and drives](https://developers.google.com/workspace/drive/api/guides/manage-sharing). **Warning:** Concurrent permission modifications (such as update or delete) on the same file, folder, or shared drive aren't supported across any users or clients; only the last update is applied.
    ///
    /// `PATCH files/{fileId}/permissions/{permissionId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file or shared drive.
    /// * `permission_id` - The ID of the permission.
    /// * `permission` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_permission("file_id", "permission_id", Permission::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_permission(
        self,
        file_id: &str,
        permission_id: &str,
        permission: Permission,
    ) -> DriveClient<'a, PermissionsUpdateMode, Permission> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}files/{}/permissions/{}",
                encode_segment(file_id),
                encode_segment(permission_id)
            ),
            Some(permission),
        )
    }

    /// Creates a reply to a comment. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments).
    ///
    /// `POST files/{fileId}/comments/{commentId}/replies`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    /// * `reply` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .create_reply("file_id", "comment_id", Reply::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_reply(
        self,
        file_id: &str,
        comment_id: &str,
        reply: Reply,
    ) -> DriveClient<'a, RepliesCreateMode, Reply> {
        self.into_mode(
            Method::POST,
            format!(
                "{BASE_URL}files/{}/comments/{}/replies",
                encode_segment(file_id),
                encode_segment(comment_id)
            ),
            Some(reply),
        )
    }

    /// Deletes a reply. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments).
    ///
    /// `DELETE files/{fileId}/comments/{commentId}/replies/{replyId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    /// * `reply_id` - The ID of the reply.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_reply("file_id", "comment_id", "reply_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_reply(
        self,
        file_id: &str,
        comment_id: &str,
        reply_id: &str,
    ) -> DriveClient<'a, RepliesDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}files/{}/comments/{}/replies/{}",
                encode_segment(file_id),
                encode_segment(comment_id),
                encode_segment(reply_id)
            ),
            None,
        )
    }

    /// Gets a reply by ID. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments).
    ///
    /// `GET files/{fileId}/comments/{commentId}/replies/{replyId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    /// * `reply_id` - The ID of the reply.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_reply("file_id", "comment_id", "reply_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_reply(
        self,
        file_id: &str,
        comment_id: &str,
        reply_id: &str,
    ) -> DriveClient<'a, RepliesGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/comments/{}/replies/{}",
                encode_segment(file_id),
                encode_segment(comment_id),
                encode_segment(reply_id)
            ),
            None,
        )
    }

    /// Lists a comment's replies. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments).
    ///
    /// `GET files/{fileId}/comments/{commentId}/replies`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_replies("file_id", "comment_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_replies(
        self,
        file_id: &str,
        comment_id: &str,
    ) -> DriveClient<'a, RepliesListMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/comments/{}/replies",
                encode_segment(file_id),
                encode_segment(comment_id)
            ),
            None,
        )
    }

    /// Updates a reply with patch semantics. For more information, see [Manage comments and replies](https://developers.google.com/workspace/drive/api/guides/manage-comments).
    ///
    /// `PATCH files/{fileId}/comments/{commentId}/replies/{replyId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `comment_id` - The ID of the comment.
    /// * `reply_id` - The ID of the reply.
    /// * `reply` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_reply("file_id", "comment_id", "reply_id", Reply::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_reply(
        self,
        file_id: &str,
        comment_id: &str,
        reply_id: &str,
        reply: Reply,
    ) -> DriveClient<'a, RepliesUpdateMode, Reply> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}files/{}/comments/{}/replies/{}",
                encode_segment(file_id),
                encode_segment(comment_id),
                encode_segment(reply_id)
            ),
            Some(reply),
        )
    }

    /// Permanently deletes a file version. You can only delete revisions for files with binary content in Google Drive, like images or videos. Revisions for other files, like Google Docs or Sheets, and the last remaining file version can't be deleted. For more information, see [Manage file revisions](https://developers.google.com/drive/api/guides/manage-revisions).
    ///
    /// `DELETE files/{fileId}/revisions/{revisionId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `revision_id` - The ID of the revision.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_revision("file_id", "revision_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_revision(
        self,
        file_id: &str,
        revision_id: &str,
    ) -> DriveClient<'a, RevisionsDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!(
                "{BASE_URL}files/{}/revisions/{}",
                encode_segment(file_id),
                encode_segment(revision_id)
            ),
            None,
        )
    }

    /// Gets a revision's metadata or content by ID. For more information, see [Manage file revisions](https://developers.google.com/workspace/drive/api/guides/manage-revisions).
    ///
    /// `GET files/{fileId}/revisions/{revisionId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `revision_id` - The ID of the revision.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_revision("file_id", "revision_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_revision(
        self,
        file_id: &str,
        revision_id: &str,
    ) -> DriveClient<'a, RevisionsGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!(
                "{BASE_URL}files/{}/revisions/{}",
                encode_segment(file_id),
                encode_segment(revision_id)
            ),
            None,
        )
    }

    /// Lists a file's revisions. For more information, see [Manage file revisions](https://developers.google.com/workspace/drive/api/guides/manage-revisions). **Important:** The list of revisions returned by this method might be incomplete for files with a large revision history, including frequently edited Google Docs, Sheets, and Slides. Older revisions might be omitted from the response, meaning the first revision returned may not be the oldest existing revision. The revision history visible in the Workspace editor user interface might be more complete than the list returned by the API.
    ///
    /// `GET files/{fileId}/revisions`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_revisions("file_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_revisions(self, file_id: &str) -> DriveClient<'a, RevisionsListMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}files/{}/revisions", encode_segment(file_id)),
            None,
        )
    }

    /// Updates a revision with patch semantics. For more information, see [Manage file revisions](https://developers.google.com/workspace/drive/api/guides/manage-revisions).
    ///
    /// `PATCH files/{fileId}/revisions/{revisionId}`
    ///
    /// # Arguments
    ///
    /// * `file_id` - The ID of the file.
    /// * `revision_id` - The ID of the revision.
    /// * `revision` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_revision("file_id", "revision_id", Revision::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_revision(
        self,
        file_id: &str,
        revision_id: &str,
        revision: Revision,
    ) -> DriveClient<'a, RevisionsUpdateMode, Revision> {
        self.into_mode(
            Method::PATCH,
            format!(
                "{BASE_URL}files/{}/revisions/{}",
                encode_segment(file_id),
                encode_segment(revision_id)
            ),
            Some(revision),
        )
    }

    /// Deprecated: Use `drives.create` instead.
    ///
    /// `POST teamdrives`
    ///
    /// # Arguments
    ///
    /// * `request_id` - Required. An ID, such as a random UUID, which uniquely identifies this user's request for idempotent creation of a Team Drive. A repeated request by the same user and with the same request ID will avoid creating duplicates by attempting to create the same Team Drive. If the Team Drive already exists a 409 error will be returned.
    /// * `team_drive` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .create_team_drive("request_id", TeamDrive::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[deprecated(note = "Deprecated: Use `drives.create` instead.")]
    pub fn create_team_drive(
        self,
        request_id: &str,
        team_drive: TeamDrive,
    ) -> DriveClient<'a, TeamdrivesCreateMode, TeamDrive> {
        let mut builder = self.into_mode(
            Method::POST,
            format!("{BASE_URL}teamdrives"),
            Some(team_drive),
        );
        builder.request.set_param("requestId", request_id);
        builder
    }

    /// Deprecated: Use `drives.delete` instead.
    ///
    /// `DELETE teamdrives/{teamDriveId}`
    ///
    /// # Arguments
    ///
    /// * `team_drive_id` - The ID of the Team Drive
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .delete_team_drive("team_drive_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[deprecated(note = "Deprecated: Use `drives.delete` instead.")]
    pub fn delete_team_drive(
        self,
        team_drive_id: &str,
    ) -> DriveClient<'a, TeamdrivesDeleteMode, ()> {
        self.into_mode(
            Method::DELETE,
            format!("{BASE_URL}teamdrives/{}", encode_segment(team_drive_id)),
            None,
        )
    }

    /// Deprecated: Use `drives.get` instead.
    ///
    /// `GET teamdrives/{teamDriveId}`
    ///
    /// # Arguments
    ///
    /// * `team_drive_id` - The ID of the Team Drive
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .get_team_drive("team_drive_id")
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[deprecated(note = "Deprecated: Use `drives.get` instead.")]
    pub fn get_team_drive(self, team_drive_id: &str) -> DriveClient<'a, TeamdrivesGetMode, ()> {
        self.into_mode(
            Method::GET,
            format!("{BASE_URL}teamdrives/{}", encode_segment(team_drive_id)),
            None,
        )
    }

    /// Deprecated: Use `drives.list` instead.
    ///
    /// `GET teamdrives`
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .list_team_drives()
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[deprecated(note = "Deprecated: Use `drives.list` instead.")]
    pub fn list_team_drives(self) -> DriveClient<'a, TeamdrivesListMode, ()> {
        self.into_mode(Method::GET, format!("{BASE_URL}teamdrives"), None)
    }

    /// Deprecated: Use `drives.update` instead.
    ///
    /// `PATCH teamdrives/{teamDriveId}`
    ///
    /// # Arguments
    ///
    /// * `team_drive_id` - The ID of the Team Drive
    /// * `team_drive` - The request body.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use google_workspace_apis::{drive::prelude::*, ApiError, GoogleClient};
    /// # #[allow(deprecated)]
    /// # async fn example(client: &GoogleClient) -> Result<(), ApiError> {
    /// let res = DriveClient::new(client)
    ///     .update_team_drive("team_drive_id", TeamDrive::default())
    ///     .request()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[deprecated(note = "Deprecated: Use `drives.update` instead.")]
    pub fn update_team_drive(
        self,
        team_drive_id: &str,
        team_drive: TeamDrive,
    ) -> DriveClient<'a, TeamdrivesUpdateMode, TeamDrive> {
        self.into_mode(
            Method::PATCH,
            format!("{BASE_URL}teamdrives/{}", encode_segment(team_drive_id)),
            Some(team_drive),
        )
    }
}

impl<'a, T, B: Serialize> DriveClient<'a, T, B> {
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

impl<'a> DriveClient<'a, AboutGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<About>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, AccessproposalsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<AccessProposal>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, AccessproposalsListMode, ()> {
    /// Optional. The number of results per page.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// Optional. The continuation token on the list of access requests.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<ListAccessProposalsResponse>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(
        self,
    ) -> Result<Vec<<ListAccessProposalsResponse as Paginated>::Item>, ApiError> {
        self.request
            .execute_all::<ListAccessProposalsResponse>()
            .await
    }
}

impl<'a> DriveClient<'a, AccessproposalsResolveMode, ResolveAccessProposalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsApproveMode, ApproveApprovalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsCancelMode, CancelApprovalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsCommentMode, CommentApprovalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsDeclineMode, DeclineApprovalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsListMode, ()> {
    /// The maximum number of approvals to return. When not set, at most 100 approvals are returned.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of `nextPageToken` from a previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<ApprovalList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<ApprovalList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<ApprovalList>().await
    }
}

impl<'a> DriveClient<'a, ApprovalsReassignMode, ReassignApprovalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ApprovalsStartMode, StartApprovalRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Approval>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, AppsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<App>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, AppsListMode, ()> {
    /// A comma-separated list of file extensions to limit returned results. All results within the given app query scope which can open any of the given file extensions are included in the response. If `appFilterMimeTypes` are provided as well, the result is a union of the two resulting app lists.
    pub fn app_filter_extensions(mut self, value: &str) -> Self {
        self.request.set_param("appFilterExtensions", value);
        self
    }

    /// A comma-separated list of file extensions to limit returned results. All results within the given app query scope which can open any of the given MIME types will be included in the response. If `appFilterExtensions` are provided as well, the result is a union of the two resulting app lists.
    pub fn app_filter_mime_types(mut self, value: &str) -> Self {
        self.request.set_param("appFilterMimeTypes", value);
        self
    }

    /// A language or locale code, as defined by BCP 47, with some extensions from Unicode's LDML format (http://www.unicode.org/reports/tr35/).
    pub fn language_code(mut self, value: &str) -> Self {
        self.request.set_param("languageCode", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<AppList>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ChangesGetStartPageTokenMode, ()> {
    /// The ID of the shared drive for which the starting pageToken for listing future changes from that shared drive will be returned.
    pub fn drive_id(mut self, value: &str) -> Self {
        self.request.set_param("driveId", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Deprecated: Use `driveId` instead.
    #[deprecated]
    pub fn team_drive_id(mut self, value: &str) -> Self {
        self.request.set_param("teamDriveId", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<StartPageToken>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ChangesListMode, ()> {
    /// The shared drive from which changes will be returned. If specified the change IDs will be reflective of the shared drive; use the combined drive ID and change ID as an identifier.
    pub fn drive_id(mut self, value: &str) -> Self {
        self.request.set_param("driveId", value);
        self
    }

    /// Whether changes should include the file resource if the file is still accessible by the user at the time of the request, even when a file was removed from the list of changes and there will be no further change entries for this file.
    pub fn include_corpus_removals(mut self, value: bool) -> Self {
        self.request.set_param("includeCorpusRemovals", value);
        self
    }

    /// Whether both My Drive and shared drive items should be included in results.
    pub fn include_items_from_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("includeItemsFromAllDrives", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only 'published' is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether to include changes indicating that items have been removed from the list of changes, for example by deletion or loss of access.
    pub fn include_removed(mut self, value: bool) -> Self {
        self.request.set_param("includeRemoved", value);
        self
    }

    /// Deprecated: Use `includeItemsFromAllDrives` instead.
    #[deprecated]
    pub fn include_team_drive_items(mut self, value: bool) -> Self {
        self.request.set_param("includeTeamDriveItems", value);
        self
    }

    /// The maximum number of changes to return. The service may return fewer than this value. If unspecified, at most 100 changes will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// Whether to restrict the results to changes inside the My Drive hierarchy. This omits changes to files such as those in the Application Data folder or shared files which have not been added to My Drive.
    pub fn restrict_to_my_drive(mut self, value: bool) -> Self {
        self.request.set_param("restrictToMyDrive", value);
        self
    }

    /// A comma-separated list of spaces to query within the corpora. Supported values are 'drive' and 'appDataFolder'.
    pub fn spaces(mut self, value: &str) -> Self {
        self.request.set_param("spaces", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Deprecated: Use `driveId` instead.
    #[deprecated]
    pub fn team_drive_id(mut self, value: &str) -> Self {
        self.request.set_param("teamDriveId", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<ChangeList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<ChangeList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<ChangeList>().await
    }
}

impl<'a> DriveClient<'a, ChangesWatchMode, Channel> {
    /// The shared drive from which changes will be returned. If specified the change IDs will be reflective of the shared drive; use the combined drive ID and change ID as an identifier.
    pub fn drive_id(mut self, value: &str) -> Self {
        self.request.set_param("driveId", value);
        self
    }

    /// Whether changes should include the file resource if the file is still accessible by the user at the time of the request, even when a file was removed from the list of changes and there will be no further change entries for this file.
    pub fn include_corpus_removals(mut self, value: bool) -> Self {
        self.request.set_param("includeCorpusRemovals", value);
        self
    }

    /// Whether both My Drive and shared drive items should be included in results.
    pub fn include_items_from_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("includeItemsFromAllDrives", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only 'published' is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether to include changes indicating that items have been removed from the list of changes, for example by deletion or loss of access.
    pub fn include_removed(mut self, value: bool) -> Self {
        self.request.set_param("includeRemoved", value);
        self
    }

    /// Deprecated: Use `includeItemsFromAllDrives` instead.
    #[deprecated]
    pub fn include_team_drive_items(mut self, value: bool) -> Self {
        self.request.set_param("includeTeamDriveItems", value);
        self
    }

    /// The maximum number of changes to return. The service may return fewer than this value. If unspecified, at most 100 changes will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// Whether to restrict the results to changes inside the My Drive hierarchy. This omits changes to files such as those in the Application Data folder or shared files which have not been added to My Drive.
    pub fn restrict_to_my_drive(mut self, value: bool) -> Self {
        self.request.set_param("restrictToMyDrive", value);
        self
    }

    /// A comma-separated list of spaces to query within the corpora. Supported values are 'drive' and 'appDataFolder'.
    pub fn spaces(mut self, value: &str) -> Self {
        self.request.set_param("spaces", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Deprecated: Use `driveId` instead.
    #[deprecated]
    pub fn team_drive_id(mut self, value: &str) -> Self {
        self.request.set_param("teamDriveId", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Channel>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, ChannelsStopMode, Channel> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, CommentsCreateMode, Comment> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Comment>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, CommentsDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, CommentsGetMode, ()> {
    /// Whether to return deleted comments. Deleted comments will not include their original content.
    pub fn include_deleted(mut self, value: bool) -> Self {
        self.request.set_param("includeDeleted", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Comment>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, CommentsListMode, ()> {
    /// Whether to include deleted comments. Deleted comments will not include their original content.
    pub fn include_deleted(mut self, value: bool) -> Self {
        self.request.set_param("includeDeleted", value);
        self
    }

    /// The maximum number of comments to return. The service may return fewer than this value. If unspecified, at most 20 comments will be returned. The maximum value is 100; values above 100 will be coerced to 100.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of 'nextPageToken' from the previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// The minimum value of 'modifiedTime' for the result comments (RFC 3339 date-time).
    pub fn start_modified_time(mut self, value: &str) -> Self {
        self.request.set_param("startModifiedTime", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<CommentList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<CommentList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<CommentList>().await
    }
}

impl<'a> DriveClient<'a, CommentsUpdateMode, Comment> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Comment>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, DrivesCreateMode, Drive> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Drive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, DrivesDeleteMode, ()> {
    /// Whether any items inside the shared drive should also be deleted. This option is only supported when `useDomainAdminAccess` is also set to `true`.
    pub fn allow_item_deletion(mut self, value: bool) -> Self {
        self.request.set_param("allowItemDeletion", value);
        self
    }

    /// Issue the request as a domain administrator; if set to true, then the requester will be granted access if they are an administrator of the domain to which the shared drive belongs.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, DrivesGetMode, ()> {
    /// Issue the request as a domain administrator; if set to true, then the requester will be granted access if they are an administrator of the domain to which the shared drive belongs.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Drive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, DrivesHideMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Drive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, DrivesListMode, ()> {
    /// The maximum number of shared drives to return. The service may return fewer than this value. If unspecified, at most 10 shared drives will be returned. The maximum value is 100; values above 100 will be coerced to 100.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// Page token for shared drives.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Query string for searching shared drives.
    pub fn query(mut self, value: &str) -> Self {
        self.request.set_param("q", value);
        self
    }

    /// Issue the request as a domain administrator; if set to true, then all shared drives of the domain in which the requester is an administrator are returned.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<DriveList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<DriveList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<DriveList>().await
    }
}

impl<'a> DriveClient<'a, DrivesUnhideMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Drive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, DrivesUpdateMode, Drive> {
    /// Issue the request as a domain administrator; if set to true, then the requester will be granted access if they are an administrator of the domain to which the shared drive belongs.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Drive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesCopyMode, File> {
    /// Whether to copy the open (unresolved) comments associated with the file.
    pub fn copy_comments(mut self, value: bool) -> Self {
        self.request.set_param("copyComments", value);
        self
    }

    /// Deprecated: Copying files into multiple folders is no longer supported. Use shortcuts instead.
    #[deprecated]
    pub fn enforce_single_parent(mut self, value: bool) -> Self {
        self.request.set_param("enforceSingleParent", value);
        self
    }

    /// Whether to ignore the domain's default visibility settings for the created file. Domain administrators can choose to make all uploaded files visible to the domain by default; this parameter bypasses that behavior for the request. Permissions are still inherited from parent folders.
    pub fn ignore_default_visibility(mut self, value: bool) -> Self {
        self.request.set_param("ignoreDefaultVisibility", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether to set the `keepForever` field in the new head revision. This is only applicable to files with binary content in Google Drive. Only 200 revisions for the file can be kept forever. If the limit is reached, try deleting pinned revisions.
    pub fn keep_revision_forever(mut self, value: bool) -> Self {
        self.request.set_param("keepRevisionForever", value);
        self
    }

    /// A language hint for OCR processing during image import (ISO 639-1 code).
    pub fn ocr_language(mut self, value: &str) -> Self {
        self.request.set_param("ocrLanguage", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<File>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesCreateMode, File> {
    /// Deprecated: Creating files in multiple folders is no longer supported.
    #[deprecated]
    pub fn enforce_single_parent(mut self, value: bool) -> Self {
        self.request.set_param("enforceSingleParent", value);
        self
    }

    /// Whether to ignore the domain's default visibility settings for the created file. Domain administrators can choose to make all uploaded files visible to the domain by default; this parameter bypasses that behavior for the request. Permissions are still inherited from parent folders.
    pub fn ignore_default_visibility(mut self, value: bool) -> Self {
        self.request.set_param("ignoreDefaultVisibility", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether to set the `keepForever` field in the new head revision. This is only applicable to files with binary content in Google Drive. Only 200 revisions for the file can be kept forever. If the limit is reached, try deleting pinned revisions.
    pub fn keep_revision_forever(mut self, value: bool) -> Self {
        self.request.set_param("keepRevisionForever", value);
        self
    }

    /// A language hint for OCR processing during image import (ISO 639-1 code).
    pub fn ocr_language(mut self, value: &str) -> Self {
        self.request.set_param("ocrLanguage", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Whether to use the uploaded content as indexable text.
    pub fn use_content_as_indexable_text(mut self, value: bool) -> Self {
        self.request.set_param("useContentAsIndexableText", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<File>, ApiError> {
        self.execute().await
    }

    /// Executes the request as a multipart upload: the request body is sent as metadata
    /// together with the provided content.
    ///
    /// Maximum file size: 5497558138880 bytes. Accepted MIME types: */*.
    ///
    /// # Arguments
    ///
    /// * `content` - The file content
    /// * `mime_type` - The MIME type of the content
    pub async fn upload(
        mut self,
        content: &[u8],
        mime_type: &str,
    ) -> Result<SuccessResult<File>, ApiError> {
        self.request.url =
            self.request
                .url
                .replacen(BASE_URL, "https://www.googleapis.com/upload/drive/v3/", 1);
        self.request.set_param("uploadType", "multipart");
        match &self.body {
            Some(body) => self.request.set_multipart_body(body, content, mime_type)?,
            None => self
                .request
                .set_multipart_body(&serde_json::json!({}), content, mime_type)?,
        }
        self.request.execute().await
    }
}

impl<'a> DriveClient<'a, FilesDeleteMode, ()> {
    /// Deprecated: If an item isn't in a shared drive and its last parent is deleted but the item itself isn't, the item will be placed under its owner's root.
    #[deprecated]
    pub fn enforce_single_parent(mut self, value: bool) -> Self {
        self.request.set_param("enforceSingleParent", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesDownloadMode, ()> {
    /// Optional. The MIME type the file should be downloaded as. This field can only be set when downloading Google Workspace documents. For a list of supported MIME types, see [Export MIME types for Google Workspace documents](https://developers.google.com/workspace/drive/api/guides/ref-export-formats). If not set, a Google Workspace document is downloaded with a default MIME type. The default MIME type might change in the future.
    pub fn mime_type(mut self, value: &str) -> Self {
        self.request.set_param("mimeType", value);
        self
    }

    /// Optional. The revision ID of the file to download. This field can only be set when downloading blob files, Google Docs, and Google Sheets. Returns `INVALID_ARGUMENT` if downloading a specific revision on the file is unsupported.
    pub fn revision_id(mut self, value: &str) -> Self {
        self.request.set_param("revisionId", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Operation>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesEmptyTrashMode, ()> {
    /// If set, empties the trash of the provided shared drive.
    pub fn drive_id(mut self, value: &str) -> Self {
        self.request.set_param("driveId", value);
        self
    }

    /// Deprecated: If an item isn't in a shared drive and its last parent is deleted but the item itself isn't, the item will be placed under its owner's root.
    #[deprecated]
    pub fn enforce_single_parent(mut self, value: bool) -> Self {
        self.request.set_param("enforceSingleParent", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesExportMode, ()> {
    /// Executes the request and returns the raw content.
    pub async fn request(self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        self.execute_bytes().await
    }
}

impl<'a> DriveClient<'a, FilesGenerateCseTokenMode, ()> {
    /// The ID of the file for which the JWT should be generated. If not provided, an id will be generated.
    pub fn file_id(mut self, value: &str) -> Self {
        self.request.set_param("fileId", value);
        self
    }

    /// The ID of the expected parent of the file. Used when generating a JWT for a new CSE file. If specified, the parent will be fetched, and if the parent is a shared drive item, the shared drive's policy will be used to determine the KACLS that should be used. It is invalid to specify both file_id and parent in a single request.
    pub fn parent(mut self, value: &str) -> Self {
        self.request.set_param("parent", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<GenerateCseTokenResponse>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesGenerateIdsMode, ()> {
    /// The number of IDs to return.
    pub fn count(mut self, value: i32) -> Self {
        self.request.set_param("count", value);
        self
    }

    /// The space in which the IDs can be used to create files. Supported values are `drive` and `appDataFolder`. (Default: `drive`.) For more information, see [File organization](https://developers.google.com/workspace/drive/api/guides/about-files#file-organization).
    pub fn space(mut self, value: &str) -> Self {
        self.request.set_param("space", value);
        self
    }

    /// The type of items which the IDs can be used for. Supported values are `files` and `shortcuts`. Note that `shortcuts` are only supported in the `drive` `space`. (Default: `files`.) For more information, see [File organization](https://developers.google.com/workspace/drive/api/guides/about-files#file-organization).
    pub fn r#type(mut self, value: &str) -> Self {
        self.request.set_param("type", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<GeneratedIds>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesGetMode, ()> {
    /// Whether the user is acknowledging the risk of downloading known malware or other abusive files. This is only applicable when the `alt` parameter is set to `media` and the user is the owner of the file or an organizer of the shared drive in which the file resides.
    pub fn acknowledge_abuse(mut self, value: bool) -> Self {
        self.request.set_param("acknowledgeAbuse", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<File>, ApiError> {
        self.execute().await
    }

    /// Executes the request with `alt=media` and returns the raw content
    /// instead of the metadata.
    pub async fn download(mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        self.request.set_param("alt", "media");
        self.execute_bytes().await
    }
}

impl<'a> DriveClient<'a, FilesListMode, ()> {
    /// Specifies a collection of items (files or documents) to which the query applies. Supported items include: * `user` * `domain` * `drive` * `allDrives` Prefer `user` or `drive` to `allDrives` for efficiency. By default, corpora is set to `user`. However, this can change depending on the filter set through the `q` parameter. For more information, see [File organization](https://developers.google.com/workspace/drive/api/guides/about-files#file-organization).
    pub fn corpora(mut self, value: &str) -> Self {
        self.request.set_param("corpora", value);
        self
    }

    /// Deprecated: The source of files to list. Use `corpora` instead.
    ///
    /// Possible values:
    /// * `domain` - Files shared to the user's domain.
    /// * `user` - Files owned by or shared to the user.
    #[deprecated]
    pub fn corpus(mut self, value: &str) -> Self {
        self.request.set_param("corpus", value);
        self
    }

    /// ID of the shared drive to search.
    pub fn drive_id(mut self, value: &str) -> Self {
        self.request.set_param("driveId", value);
        self
    }

    /// Whether both My Drive and shared drive items should be included in results.
    pub fn include_items_from_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("includeItemsFromAllDrives", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Deprecated: Use `includeItemsFromAllDrives` instead.
    #[deprecated]
    pub fn include_team_drive_items(mut self, value: bool) -> Self {
        self.request.set_param("includeTeamDriveItems", value);
        self
    }

    /// A comma-separated list of sort keys. Valid keys are: * `createdTime`: When the file was created. Avoid using this key for queries on large item collections as it might result in timeouts or other issues. For time-related sorting on large item collections, use `modifiedTime desc` instead. * `folder`: The folder ID. This field is sorted using alphabetical ordering. * `modifiedByMeTime`: The last time the file was modified by the user. * `modifiedTime`: The last time the file was modified by anyone. * `name`: The name of the file. This field is sorted using alphabetical ordering, so 1, 12, 2, 22. * `name_natural`: The name of the file. This field is sorted using natural sort ordering, so 1, 2, 12, 22. * `quotaBytesUsed`: The number of storage quota bytes used by the file. * `recency`: The most recent timestamp from the file's date-time fields. * `sharedWithMeTime`: When the file was shared with the user, if applicable. * `starred`: Whether the user has starred the file. * `viewedByMeTime`: The last time the file was viewed by the user. Each key sorts ascending by default, but can be reversed with the `desc` modifier. Example usage: `?orderBy=folder,modifiedTime desc,name`.
    pub fn order_by(mut self, value: &str) -> Self {
        self.request.set_param("orderBy", value);
        self
    }

    /// The maximum number of files to return. The service may return fewer than this value. If unspecified, at most 100 files will be returned for shared drives, and the entire list of files for non-shared drives. The maximum value is 1000; values above 1000 will be coerced to 1000.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of `nextPageToken` from the previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// A query for filtering the file results. For supported syntax, see [Search for files and folders](https://developers.google.com/workspace/drive/api/guides/search-files).
    pub fn query(mut self, value: &str) -> Self {
        self.request.set_param("q", value);
        self
    }

    /// A comma-separated list of spaces to query within the corpora. Supported values are `drive` and `appDataFolder`. For more information, see [File organization](https://developers.google.com/workspace/drive/api/guides/about-files#file-organization).
    pub fn spaces(mut self, value: &str) -> Self {
        self.request.set_param("spaces", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Deprecated: Use `driveId` instead.
    #[deprecated]
    pub fn team_drive_id(mut self, value: &str) -> Self {
        self.request.set_param("teamDriveId", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<FileList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<FileList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<FileList>().await
    }
}

impl<'a> DriveClient<'a, FilesListLabelsMode, ()> {
    /// The maximum number of labels to return per page. When not set, defaults to 100.
    pub fn max_results(mut self, value: i32) -> Self {
        self.request.set_param("maxResults", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of `nextPageToken` from the previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<LabelList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<LabelList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<LabelList>().await
    }
}

impl<'a> DriveClient<'a, FilesModifyLabelsMode, ModifyLabelsRequest> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<ModifyLabelsResponse>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, FilesUpdateMode, File> {
    /// A comma-separated list of parent IDs to add.
    pub fn add_parents(mut self, value: &str) -> Self {
        self.request.set_param("addParents", value);
        self
    }

    /// Deprecated: Adding files to multiple folders is no longer supported. Use shortcuts instead.
    #[deprecated]
    pub fn enforce_single_parent(mut self, value: bool) -> Self {
        self.request.set_param("enforceSingleParent", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether to set the `keepForever` field in the new head revision. This is only applicable to files with binary content in Google Drive. Only 200 revisions for the file can be kept forever. If the limit is reached, try deleting pinned revisions.
    pub fn keep_revision_forever(mut self, value: bool) -> Self {
        self.request.set_param("keepRevisionForever", value);
        self
    }

    /// A language hint for OCR processing during image import (ISO 639-1 code).
    pub fn ocr_language(mut self, value: &str) -> Self {
        self.request.set_param("ocrLanguage", value);
        self
    }

    /// A comma-separated list of parent IDs to remove.
    pub fn remove_parents(mut self, value: &str) -> Self {
        self.request.set_param("removeParents", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Whether to use the uploaded content as indexable text.
    pub fn use_content_as_indexable_text(mut self, value: bool) -> Self {
        self.request.set_param("useContentAsIndexableText", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<File>, ApiError> {
        self.execute().await
    }

    /// Executes the request as a multipart upload: the request body is sent as metadata
    /// together with the provided content.
    ///
    /// Maximum file size: 5497558138880 bytes. Accepted MIME types: */*.
    ///
    /// # Arguments
    ///
    /// * `content` - The file content
    /// * `mime_type` - The MIME type of the content
    pub async fn upload(
        mut self,
        content: &[u8],
        mime_type: &str,
    ) -> Result<SuccessResult<File>, ApiError> {
        self.request.url =
            self.request
                .url
                .replacen(BASE_URL, "https://www.googleapis.com/upload/drive/v3/", 1);
        self.request.set_param("uploadType", "multipart");
        match &self.body {
            Some(body) => self.request.set_multipart_body(body, content, mime_type)?,
            None => self
                .request
                .set_multipart_body(&serde_json::json!({}), content, mime_type)?,
        }
        self.request.execute().await
    }
}

impl<'a> DriveClient<'a, FilesWatchMode, Channel> {
    /// Whether the user is acknowledging the risk of downloading known malware or other abusive files. This is only applicable when the `alt` parameter is set to `media` and the user is the owner of the file or an organizer of the shared drive in which the file resides.
    pub fn acknowledge_abuse(mut self, value: bool) -> Self {
        self.request.set_param("acknowledgeAbuse", value);
        self
    }

    /// A comma-separated list of IDs of labels to include in the `labelInfo` part of the response.
    pub fn include_labels(mut self, value: &str) -> Self {
        self.request.set_param("includeLabels", value);
        self
    }

    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Channel>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, OperationsGetMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Operation>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, PermissionsCreateMode, Permission> {
    /// A plain text custom message to include in the notification email.
    pub fn email_message(mut self, value: &str) -> Self {
        self.request.set_param("emailMessage", value);
        self
    }

    /// Deprecated: All requests use the expansive access rules.
    #[deprecated]
    pub fn enforce_expansive_access(mut self, value: bool) -> Self {
        self.request.set_param("enforceExpansiveAccess", value);
        self
    }

    /// Deprecated: See `moveToNewOwnersRoot` for details.
    #[deprecated]
    pub fn enforce_single_parent(mut self, value: bool) -> Self {
        self.request.set_param("enforceSingleParent", value);
        self
    }

    /// This parameter only takes effect if the item isn't in a shared drive and the request is attempting to transfer the ownership of the item. If set to `true`, the item is moved to the new owner's My Drive root folder and all prior parents removed. If set to `false`, parents aren't changed.
    pub fn move_to_new_owners_root(mut self, value: bool) -> Self {
        self.request.set_param("moveToNewOwnersRoot", value);
        self
    }

    /// Whether to send a notification email when sharing to users or groups. This defaults to `true` for users and groups, and is not allowed for other requests. It must not be disabled for ownership transfers.
    pub fn send_notification_email(mut self, value: bool) -> Self {
        self.request.set_param("sendNotificationEmail", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Whether to transfer ownership to the specified user and downgrade the current owner to a writer. This parameter is required as an acknowledgement of the side effect. For more information, see [Transfer file ownership](https://developers.google.com/workspace/drive/api/guides/transfer-file).
    pub fn transfer_ownership(mut self, value: bool) -> Self {
        self.request.set_param("transferOwnership", value);
        self
    }

    /// Issue the request as a domain administrator. If set to `true`, and if the following additional conditions are met, the requester is granted access: 1. The file ID parameter refers to a shared drive. 2. The requester is an administrator of the domain to which the shared drive belongs. For more information, see [Manage shared drives as domain administrators](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives#manage-administrators).
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Permission>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, PermissionsDeleteMode, ()> {
    /// Deprecated: All requests use the expansive access rules.
    #[deprecated]
    pub fn enforce_expansive_access(mut self, value: bool) -> Self {
        self.request.set_param("enforceExpansiveAccess", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Issue the request as a domain administrator. If set to `true`, and if the following additional conditions are met, the requester is granted access: 1. The file ID parameter refers to a shared drive. 2. The requester is an administrator of the domain to which the shared drive belongs. For more information, see [Manage shared drives as domain administrators](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives#manage-administrators).
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, PermissionsGetMode, ()> {
    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Issue the request as a domain administrator. If set to `true`, and if the following additional conditions are met, the requester is granted access: 1. The file ID parameter refers to a shared drive. 2. The requester is an administrator of the domain to which the shared drive belongs. For more information, see [Manage shared drives as domain administrators](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives#manage-administrators).
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Permission>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, PermissionsListMode, ()> {
    /// Specifies which additional view's permissions to include in the response. Only `published` is supported.
    pub fn include_permissions_for_view(mut self, value: &str) -> Self {
        self.request.set_param("includePermissionsForView", value);
        self
    }

    /// The maximum number of permissions to return. The service may return fewer than this value. If unspecified, at most 100 permissions will be returned for shared drives, and the entire list of permissions for non-shared drives. The maximum value is 100; values above 100 will be coerced to 100.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of `nextPageToken` from the previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Issue the request as a domain administrator. If set to `true`, and if the following additional conditions are met, the requester is granted access: 1. The file ID parameter refers to a shared drive. 2. The requester is an administrator of the domain to which the shared drive belongs. For more information, see [Manage shared drives as domain administrators](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives#manage-administrators).
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<PermissionList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<PermissionList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<PermissionList>().await
    }
}

impl<'a> DriveClient<'a, PermissionsUpdateMode, Permission> {
    /// Deprecated: All requests use the expansive access rules.
    #[deprecated]
    pub fn enforce_expansive_access(mut self, value: bool) -> Self {
        self.request.set_param("enforceExpansiveAccess", value);
        self
    }

    /// Whether to remove the expiration date.
    pub fn remove_expiration(mut self, value: bool) -> Self {
        self.request.set_param("removeExpiration", value);
        self
    }

    /// Whether the requesting application supports both My Drives and shared drives.
    pub fn supports_all_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsAllDrives", value);
        self
    }

    /// Deprecated: Use `supportsAllDrives` instead.
    #[deprecated]
    pub fn supports_team_drives(mut self, value: bool) -> Self {
        self.request.set_param("supportsTeamDrives", value);
        self
    }

    /// Whether to transfer ownership to the specified user and downgrade the current owner to a writer. This parameter is required as an acknowledgement of the side effect. For more information, see [Transfer file ownership](https://developers.google.com//workspace/drive/api/guides/transfer-file).
    pub fn transfer_ownership(mut self, value: bool) -> Self {
        self.request.set_param("transferOwnership", value);
        self
    }

    /// Issue the request as a domain administrator. If set to `true`, and if the following additional conditions are met, the requester is granted access: 1. The file ID parameter refers to a shared drive. 2. The requester is an administrator of the domain to which the shared drive belongs. For more information, see [Manage shared drives as domain administrators](https://developers.google.com/workspace/drive/api/guides/manage-shareddrives#manage-administrators).
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Permission>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, RepliesCreateMode, Reply> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Reply>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, RepliesDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, RepliesGetMode, ()> {
    /// Whether to return deleted replies. Deleted replies don't include their original content.
    pub fn include_deleted(mut self, value: bool) -> Self {
        self.request.set_param("includeDeleted", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Reply>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, RepliesListMode, ()> {
    /// Whether to include deleted replies. Deleted replies don't include their original content.
    pub fn include_deleted(mut self, value: bool) -> Self {
        self.request.set_param("includeDeleted", value);
        self
    }

    /// The maximum number of replies to return. The service may return fewer than this value. If unspecified, at most 20 replies will be returned. The maximum value is 100; values above 100 will be coerced to 100.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of `nextPageToken` from the previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<ReplyList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<ReplyList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<ReplyList>().await
    }
}

impl<'a> DriveClient<'a, RepliesUpdateMode, Reply> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Reply>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, RevisionsDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, RevisionsGetMode, ()> {
    /// Whether the user is acknowledging the risk of downloading known malware or other abusive files. This is only applicable when the `alt` parameter is set to `media` and the user is the owner of the file or an organizer of the shared drive in which the file resides.
    pub fn acknowledge_abuse(mut self, value: bool) -> Self {
        self.request.set_param("acknowledgeAbuse", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Revision>, ApiError> {
        self.execute().await
    }

    /// Executes the request with `alt=media` and returns the raw content
    /// instead of the metadata.
    pub async fn download(mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {
        self.request.set_param("alt", "media");
        self.execute_bytes().await
    }
}

impl<'a> DriveClient<'a, RevisionsListMode, ()> {
    /// The maximum number of revisions to return. The service may return fewer than this value. If unspecified, at most 200 revisions will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// The token for continuing a previous list request on the next page. This should be set to the value of 'nextPageToken' from the previous response.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<RevisionList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<RevisionList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<RevisionList>().await
    }
}

impl<'a> DriveClient<'a, RevisionsUpdateMode, Revision> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<Revision>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, TeamdrivesCreateMode, TeamDrive> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<TeamDrive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, TeamdrivesDeleteMode, ()> {
    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<()>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, TeamdrivesGetMode, ()> {
    /// Issue the request as a domain administrator; if set to true, then the requester will be granted access if they are an administrator of the domain to which the Team Drive belongs.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<TeamDrive>, ApiError> {
        self.execute().await
    }
}

impl<'a> DriveClient<'a, TeamdrivesListMode, ()> {
    /// Maximum number of Team Drives to return.
    pub fn page_size(mut self, value: i32) -> Self {
        self.request.set_param("pageSize", value);
        self
    }

    /// Page token for Team Drives.
    pub fn page_token(mut self, value: &str) -> Self {
        self.request.set_param("pageToken", value);
        self
    }

    /// Query string for searching Team Drives.
    pub fn query(mut self, value: &str) -> Self {
        self.request.set_param("q", value);
        self
    }

    /// Issue the request as a domain administrator; if set to true, then all Team Drives of the domain in which the requester is an administrator are returned.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<TeamDriveList>, ApiError> {
        self.execute().await
    }

    /// Requests every page and returns the items of all pages.
    pub async fn request_all(self) -> Result<Vec<<TeamDriveList as Paginated>::Item>, ApiError> {
        self.request.execute_all::<TeamDriveList>().await
    }
}

impl<'a> DriveClient<'a, TeamdrivesUpdateMode, TeamDrive> {
    /// Issue the request as a domain administrator; if set to true, then the requester will be granted access if they are an administrator of the domain to which the Team Drive belongs.
    pub fn use_domain_admin_access(mut self, value: bool) -> Self {
        self.request.set_param("useDomainAdminAccess", value);
        self
    }

    /// Executes the request.
    pub async fn request(self) -> Result<SuccessResult<TeamDrive>, ApiError> {
        self.execute().await
    }
}
