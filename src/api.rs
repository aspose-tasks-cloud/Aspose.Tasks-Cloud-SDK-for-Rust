/*
* MIT License

* Copyright (c) 2026 Aspose Pty Ltd

* Permission is hereby granted, free of charge, to any person obtaining a copy
* of this software and associated documentation files (the "Software"), to deal
* in the Software without restriction, including without limitation the rights
* to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
* copies of the Software, and to permit persons to whom the Software is
* furnished to do so, subject to the following conditions:

* The above copyright notice and this permission notice shall be included in all
* copies or substantial portions of the Software.

* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
* IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
* FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
* AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
* LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
* OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
* SOFTWARE.
*/

//! Client for communicating with the Aspose.Tasks Cloud API.

use crate::internal::configuration::Configuration;
use crate::internal::dates;
use crate::internal::error::Error;
use crate::internal::request_helper::{
    add_query_param, http_method, invoke_binary, invoke_empty, invoke_json, ApiContext, ApiRequest,
};
use crate::models::*;

/// Library for communicating with the Aspose.Tasks Cloud API.
pub struct TasksApi {
    ctx: ApiContext,
}

impl TasksApi {
    /// Creates a new instance of the API client with the given configuration.
    pub fn new(configuration: Configuration) -> TasksApi {
        TasksApi {
            ctx: ApiContext::new(configuration),
        }
    }

    /// Creates a new instance of the API client from application credentials.
    pub fn from_credentials(app_sid: impl Into<String>, app_key: impl Into<String>) -> TasksApi {
        TasksApi::new(Configuration::new(app_sid, app_key))
    }

    /// Returns the API configuration.
    pub fn configuration(&self) -> &Configuration {
        &self.ctx.configuration
    }

    /// Copy file
    pub async fn copy_file(&self, request: CopyFileRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/file/copy/{srcPath}".to_string();
        path = path.replace(concat!("{", "srcPath", "}"), &request.src_path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "destPath",
            Some(request.dest_path.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "srcStorageName",
            request
                .src_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "destStorageName",
            request
                .dest_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "versionId",
            request.version_id.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Delete file
    pub async fn delete_file(&self, request: DeleteFileRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/file/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "versionId",
            request.version_id.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Download file
    pub async fn download_file(&self, request: DownloadFileRequest) -> Result<Vec<u8>, Error> {
        let mut path = "/tasks/storage/file/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "versionId",
            request.version_id.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_binary(&self.ctx, api_request).await
    }

    /// Move file
    pub async fn move_file(&self, request: MoveFileRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/file/move/{srcPath}".to_string();
        path = path.replace(concat!("{", "srcPath", "}"), &request.src_path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "destPath",
            Some(request.dest_path.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "srcStorageName",
            request
                .src_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "destStorageName",
            request
                .dest_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "versionId",
            request.version_id.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Upload file
    pub async fn upload_file(
        &self,
        request: UploadFileRequest,
    ) -> Result<FilesUploadResult, Error> {
        let mut path = "/tasks/storage/file/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_file("File", request.file.clone());

        invoke_json::<FilesUploadResult>(&self.ctx, api_request).await
    }

    /// Copy folder
    pub async fn copy_folder(&self, request: CopyFolderRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/folder/copy/{srcPath}".to_string();
        path = path.replace(concat!("{", "srcPath", "}"), &request.src_path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "destPath",
            Some(request.dest_path.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "srcStorageName",
            request
                .src_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "destStorageName",
            request
                .dest_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Create the folder
    pub async fn create_folder(&self, request: CreateFolderRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/folder/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Delete folder
    pub async fn delete_folder(&self, request: DeleteFolderRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/folder/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "recursive",
            request.recursive.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Get all files and folders within a folder
    pub async fn get_files_list(&self, request: GetFilesListRequest) -> Result<FilesList, Error> {
        let mut path = "/tasks/storage/folder/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<FilesList>(&self.ctx, api_request).await
    }

    /// Move folder
    pub async fn move_folder(&self, request: MoveFolderRequest) -> Result<(), Error> {
        let mut path = "/tasks/storage/folder/move/{srcPath}".to_string();
        path = path.replace(concat!("{", "srcPath", "}"), &request.src_path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "destPath",
            Some(request.dest_path.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "srcStorageName",
            request
                .src_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "destStorageName",
            request
                .dest_storage_name
                .as_ref()
                .map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_empty(&self.ctx, api_request).await
    }

    /// Get disc usage
    pub async fn get_disc_usage(&self, request: GetDiscUsageRequest) -> Result<DiscUsage, Error> {
        let mut path = "/tasks/storage/disc".to_string();
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<DiscUsage>(&self.ctx, api_request).await
    }

    /// Get file versions
    pub async fn get_file_versions(
        &self,
        request: GetFileVersionsRequest,
    ) -> Result<FileVersions, Error> {
        let mut path = "/tasks/storage/version/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<FileVersions>(&self.ctx, api_request).await
    }

    /// Check if file or folder exists
    pub async fn object_exists(&self, request: ObjectExistsRequest) -> Result<ObjectExist, Error> {
        let mut path = "/tasks/storage/exist/{path}".to_string();
        path = path.replace(concat!("{", "path", "}"), &request.path.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storageName",
            request.storage_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "versionId",
            request.version_id.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ObjectExist>(&self.ctx, api_request).await
    }

    /// Check if storage exists
    pub async fn storage_exists(
        &self,
        request: StorageExistsRequest,
    ) -> Result<StorageExist, Error> {
        let mut path = "/tasks/storage/{storageName}/exist".to_string();
        path = path.replace(
            concat!("{", "storageName", "}"),
            &request.storage_name.to_string(),
        );
        let query: Vec<(String, String)> = Vec::new();

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<StorageExist>(&self.ctx, api_request).await
    }

    /// Deletes a project assignment with all references to it.
    pub async fn delete_assignment(
        &self,
        request: DeleteAssignmentRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/assignments/{assignmentUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "assignmentUid", "}"),
            &request.assignment_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Read project assignment with the specified Uid.
    pub async fn get_assignment(
        &self,
        request: GetAssignmentRequest,
    ) -> Result<AssignmentResponse, Error> {
        let mut path = "/tasks/{name}/assignments/{assignmentUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "assignmentUid", "}"),
            &request.assignment_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<AssignmentResponse>(&self.ctx, api_request).await
    }

    /// Get timescaled data for an assignment with the specified Uid.
    pub async fn get_assignment_timephased_data(
        &self,
        request: GetAssignmentTimephasedDataRequest,
    ) -> Result<TimephasedDataResponse, Error> {
        let mut path = "/tasks/{name}/assignments/{assignmentUid}/timeScaleData".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "assignmentUid", "}"),
            &request.assignment_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "type",
            request.type_.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "startDate",
            request
                .start_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "endDate",
            request
                .end_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TimephasedDataResponse>(&self.ctx, api_request).await
    }

    /// Get project's assignment items.
    pub async fn get_assignments(
        &self,
        request: GetAssignmentsRequest,
    ) -> Result<AssignmentItemsResponse, Error> {
        let mut path = "/tasks/{name}/assignments".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<AssignmentItemsResponse>(&self.ctx, api_request).await
    }

    /// Adds a new assignment to a project and returns assignment item in a response.
    pub async fn post_assignment(
        &self,
        request: PostAssignmentRequest,
    ) -> Result<AssignmentItemResponse, Error> {
        let mut path = "/tasks/{name}/assignments".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "taskUid",
            Some(request.task_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "resourceUid",
            Some(request.resource_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "units",
            request.units.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "cost",
            request.cost.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query);

        invoke_json::<AssignmentItemResponse>(&self.ctx, api_request).await
    }

    /// Updates resources assignment with the specified Uid.
    pub async fn put_assignment(
        &self,
        request: PutAssignmentRequest,
    ) -> Result<AssignmentResponse, Error> {
        let mut path = "/tasks/{name}/assignments/{assignmentUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "assignmentUid", "}"),
            &request.assignment_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "mode",
            request.mode.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "recalculate",
            request.recalculate.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.assignment).map_err(Error::Serialization)?);

        invoke_json::<AssignmentResponse>(&self.ctx, api_request).await
    }

    /// Deletes a project calendar
    pub async fn delete_calendar(
        &self,
        request: DeleteCalendarRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/calendars/{calendarUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Deletes calendar exception from calendar exceptions collection.
    pub async fn delete_calendar_exception(
        &self,
        request: DeleteCalendarExceptionRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path =
            "/tasks/{name}/calendars/{calendarUid}/calendarExceptions/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get a project's calendar with the specified Uid.
    pub async fn get_calendar(
        &self,
        request: GetCalendarRequest,
    ) -> Result<CalendarResponse, Error> {
        let mut path = "/tasks/{name}/calendars/{calendarUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<CalendarResponse>(&self.ctx, api_request).await
    }

    /// Get a list of calendar's exceptions.
    pub async fn get_calendar_exceptions(
        &self,
        request: GetCalendarExceptionsRequest,
    ) -> Result<CalendarExceptionsResponse, Error> {
        let mut path = "/tasks/{name}/calendars/{calendarUid}/calendarExceptions".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<CalendarExceptionsResponse>(&self.ctx, api_request).await
    }

    /// Gets the collection of work weeks of the specified calendar.
    pub async fn get_calendar_work_weeks(
        &self,
        request: GetCalendarWorkWeeksRequest,
    ) -> Result<CalendarWorkWeeksResponse, Error> {
        let mut path = "/tasks/{name}/calendars/{calendarUid}/workWeeks".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<CalendarWorkWeeksResponse>(&self.ctx, api_request).await
    }

    /// Read project calendar items.
    pub async fn get_calendars(
        &self,
        request: GetCalendarsRequest,
    ) -> Result<CalendarItemsResponse, Error> {
        let mut path = "/tasks/{name}/calendars".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<CalendarItemsResponse>(&self.ctx, api_request).await
    }

    /// Adds a new calendar to project file.
    pub async fn post_calendar(
        &self,
        request: PostCalendarRequest,
    ) -> Result<CalendarItemResponse, Error> {
        let mut path = "/tasks/{name}/calendars".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_body(serde_json::to_value(request.calendar).map_err(Error::Serialization)?);

        invoke_json::<CalendarItemResponse>(&self.ctx, api_request).await
    }

    /// Adds a new calendar exception to a calendar.
    pub async fn post_calendar_exception(
        &self,
        request: PostCalendarExceptionRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/calendars/{calendarUid}/calendarExceptions".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query).with_body(
            serde_json::to_value(request.calendar_exception).map_err(Error::Serialization)?,
        );

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Edits an existing project calendar.
    pub async fn put_calendar(&self, request: PutCalendarRequest) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/calendars".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "calendarUid",
            Some(request.calendar_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.calendar).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Updates calendar exception.
    pub async fn put_calendar_exception(
        &self,
        request: PutCalendarExceptionRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path =
            "/tasks/{name}/calendars/{calendarUid}/calendarExceptions/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "calendarUid", "}"),
            &request.calendar_uid.to_string(),
        );
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query).with_body(
            serde_json::to_value(request.calendar_exception).map_err(Error::Serialization)?,
        );

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Returns the list of the tasks which must be completed on time for a project to finish on schedule. Each task of the project is represented as a task item here, which is light-weighted task representation of the project task..
    pub async fn get_critical_path(
        &self,
        request: GetCriticalPathRequest,
    ) -> Result<TaskItemsResponse, Error> {
        let mut path = "/tasks/{name}/criticalPath".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TaskItemsResponse>(&self.ctx, api_request).await
    }

    /// Returns page count for the project to be rendered using given Timescale and PresentationFormat  or specified PageSize.
    pub async fn get_page_count(
        &self,
        request: GetPageCountRequest,
    ) -> Result<PageCountResponse, Error> {
        let mut path = "/tasks/{name}/pagecount".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "pageSize",
            request.page_size.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "presentationFormat",
            request
                .presentation_format
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "timescale",
            request.timescale.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "startDate",
            request
                .start_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "endDate",
            request
                .end_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<PageCountResponse>(&self.ctx, api_request).await
    }

    /// Get Uids of projects contained in the file.
    pub async fn get_project_ids(
        &self,
        request: GetProjectIdsRequest,
    ) -> Result<ProjectIdsResponse, Error> {
        let mut path = "/tasks/{name}/projectids".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ProjectIdsResponse>(&self.ctx, api_request).await
    }

    /// Get a project document.
    pub async fn get_task_document(
        &self,
        request: GetTaskDocumentRequest,
    ) -> Result<Vec<u8>, Error> {
        let mut path = "/tasks/{name}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_binary(&self.ctx, api_request).await
    }

    /// Get a project document in the specified format
    pub async fn get_task_document_with_format(
        &self,
        request: GetTaskDocumentWithFormatRequest,
    ) -> Result<Vec<u8>, Error> {
        let mut path = "/tasks/{name}/format".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "format",
            Some(request.format.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "returnAsZipArchive",
            request
                .return_as_zip_archive
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_binary(&self.ctx, api_request).await
    }

    /// Imports project from database with the specified connection string and saves it to specified file with the specified format.
    pub async fn put_import_project_from_db(
        &self,
        request: PutImportProjectFromDbRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/importfromdb".to_string();
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "databaseType",
            Some(request.database_type.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "projectUid",
            Some(request.project_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "filename",
            Some(request.filename.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "format",
            request.format.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "databaseSchema",
            request
                .database_schema
                .as_ref()
                .map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query).with_body(
            serde_json::to_value(request.connection_string).map_err(Error::Serialization)?,
        );

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Imports project from primavera db formats (Primavera SQLite .db or Primavera xml) and saves it to specified file with the specified format.
    pub async fn put_import_project_from_file(
        &self,
        request: PutImportProjectFromFileRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/import".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "projectUid",
            Some(request.project_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "filename",
            Some(request.filename.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileType",
            request.file_type.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "outputFileFormat",
            request
                .output_file_format
                .as_ref()
                .map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Imports project from Project Online and saves it to specified file.
    pub async fn put_import_project_from_project_online(
        &self,
        request: PutImportProjectFromProjectOnlineRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/importfromprojectonline".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "siteUrl",
            Some(request.site_url.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "userName",
            request.user_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "format",
            request.format.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_header(
                "x-project-online-token",
                request
                    .x_project_online_token
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_header(
                "x-sharepoint-password",
                request
                    .x_sharepoint_password
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_body(serde_json::to_value(request.guid).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get a collection of a project's document properties.
    pub async fn get_document_properties(
        &self,
        request: GetDocumentPropertiesRequest,
    ) -> Result<DocumentPropertiesResponse, Error> {
        let mut path = "/tasks/{name}/documentproperties".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<DocumentPropertiesResponse>(&self.ctx, api_request).await
    }

    /// Get a document property by name.
    pub async fn get_document_property(
        &self,
        request: GetDocumentPropertyRequest,
    ) -> Result<DocumentPropertyResponse, Error> {
        let mut path = "/tasks/{name}/documentproperties/{propertyName}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "propertyName", "}"),
            &request.property_name.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<DocumentPropertyResponse>(&self.ctx, api_request).await
    }

    /// Set/create document property.
    pub async fn post_document_property(
        &self,
        request: PostDocumentPropertyRequest,
    ) -> Result<DocumentPropertyResponse, Error> {
        let mut path = "/tasks/{name}/documentproperties/{propertyName}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "propertyName", "}"),
            &request.property_name.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "filename",
            request.filename.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_body(serde_json::to_value(request.property).map_err(Error::Serialization)?);

        invoke_json::<DocumentPropertyResponse>(&self.ctx, api_request).await
    }

    /// Set/create document property.
    pub async fn put_document_property(
        &self,
        request: PutDocumentPropertyRequest,
    ) -> Result<DocumentPropertyResponse, Error> {
        let mut path = "/tasks/{name}/documentproperties/{propertyName}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "propertyName", "}"),
            &request.property_name.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "filename",
            request.filename.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.property).map_err(Error::Serialization)?);

        invoke_json::<DocumentPropertyResponse>(&self.ctx, api_request).await
    }

    /// Delete a project extended attribute.
    pub async fn delete_extended_attribute_by_index(
        &self,
        request: DeleteExtendedAttributeByIndexRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/extendedAttributes/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get a project extended attribute definition with the specified index.
    pub async fn get_extended_attribute_by_index(
        &self,
        request: GetExtendedAttributeByIndexRequest,
    ) -> Result<ExtendedAttributeResponse, Error> {
        let mut path = "/tasks/{name}/extendedAttributes/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ExtendedAttributeResponse>(&self.ctx, api_request).await
    }

    /// Get a project's extended attributes.
    pub async fn get_extended_attributes(
        &self,
        request: GetExtendedAttributesRequest,
    ) -> Result<ExtendedAttributeItemsResponse, Error> {
        let mut path = "/tasks/{name}/extendedAttributes".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ExtendedAttributeItemsResponse>(&self.ctx, api_request).await
    }

    /// Add a new extended attribute definition to a project or  updates existing attribute definition (with the same FieldId).
    pub async fn put_extended_attribute(
        &self,
        request: PutExtendedAttributeRequest,
    ) -> Result<ExtendedAttributeItemResponse, Error> {
        let mut path = "/tasks/{name}/extendedAttributes".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query).with_body(
            serde_json::to_value(request.extended_attribute).map_err(Error::Serialization)?,
        );

        invoke_json::<ExtendedAttributeItemResponse>(&self.ctx, api_request).await
    }

    /// Returns the project resources grouped according to the specified resource group definition.
    pub async fn get_grouped_resources(
        &self,
        request: GetGroupedResourcesRequest,
    ) -> Result<GroupedResourcesResponse, Error> {
        let mut path = "/tasks/{name}/resourceGroups/{groupUid}/resources".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "groupUid", "}"),
            &request.group_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<GroupedResourcesResponse>(&self.ctx, api_request).await
    }

    /// Returns the project tasks grouped according to the specified task group definition.
    pub async fn get_grouped_tasks(
        &self,
        request: GetGroupedTasksRequest,
    ) -> Result<GroupedTasksResponse, Error> {
        let mut path = "/tasks/{name}/taskGroups/{groupUid}/tasks".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "groupUid", "}"),
            &request.group_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<GroupedTasksResponse>(&self.ctx, api_request).await
    }

    /// Read a project's resource group definition with the specified Uid.
    pub async fn get_resource_group(
        &self,
        request: GetResourceGroupRequest,
    ) -> Result<GroupResponse, Error> {
        let mut path = "/tasks/{name}/resourceGroups/{groupUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "groupUid", "}"),
            &request.group_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<GroupResponse>(&self.ctx, api_request).await
    }

    /// Read the resource group definitions of a project.
    pub async fn get_resource_groups(
        &self,
        request: GetResourceGroupsRequest,
    ) -> Result<GroupItemsResponse, Error> {
        let mut path = "/tasks/{name}/resourceGroups".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<GroupItemsResponse>(&self.ctx, api_request).await
    }

    /// Read a project's task group definition with the specified Uid.
    pub async fn get_task_group(
        &self,
        request: GetTaskGroupRequest,
    ) -> Result<GroupResponse, Error> {
        let mut path = "/tasks/{name}/taskGroups/{groupUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "groupUid", "}"),
            &request.group_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<GroupResponse>(&self.ctx, api_request).await
    }

    /// Read the task group definitions of a project.
    pub async fn get_task_groups(
        &self,
        request: GetTaskGroupsRequest,
    ) -> Result<GroupItemsResponse, Error> {
        let mut path = "/tasks/{name}/taskGroups".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<GroupItemsResponse>(&self.ctx, api_request).await
    }

    /// Deletes a project outline code
    pub async fn delete_outline_code_by_index(
        &self,
        request: DeleteOutlineCodeByIndexRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/outlineCodes/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get outline code by index.
    pub async fn get_outline_code_by_index(
        &self,
        request: GetOutlineCodeByIndexRequest,
    ) -> Result<OutlineCodeResponse, Error> {
        let mut path = "/tasks/{name}/outlineCodes/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<OutlineCodeResponse>(&self.ctx, api_request).await
    }

    /// Get a project's outline codes.
    pub async fn get_outline_codes(
        &self,
        request: GetOutlineCodesRequest,
    ) -> Result<OutlineCodeItemsResponse, Error> {
        let mut path = "/tasks/{name}/outlineCodes".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<OutlineCodeItemsResponse>(&self.ctx, api_request).await
    }

    /// Creates new project in Project Server\\Project Online instance.
    pub async fn create_new_project(
        &self,
        request: CreateNewProjectRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/projectOnline/{siteUrl}/{name}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "siteUrl", "}"), &request.site_url.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "userName",
            request.user_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_header(
                "x-project-online-token",
                request
                    .x_project_online_token
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_header(
                "x-sharepoint-password",
                request
                    .x_sharepoint_password
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_body(serde_json::to_value(request.save_options).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Gets the list of published projects in the current Project Online account.
    pub async fn get_project_list(
        &self,
        request: GetProjectListRequest,
    ) -> Result<ProjectListResponse, Error> {
        let mut path = "/tasks/projectOnline/projectList".to_string();
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "siteUrl",
            Some(request.site_url.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "userName",
            request.user_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query)
            .with_header(
                "x-project-online-token",
                request
                    .x_project_online_token
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_header(
                "x-sharepoint-password",
                request
                    .x_sharepoint_password
                    .as_ref()
                    .map(|value| value.to_string()),
            );

        invoke_json::<ProjectListResponse>(&self.ctx, api_request).await
    }

    /// Updates existing project in Project Server\\Project Online instance. The existing project will be overwritten.
    pub async fn update_project(
        &self,
        request: UpdateProjectRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/projectOnline/{siteUrl}/{name}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "siteUrl", "}"), &request.site_url.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "userName",
            request.user_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_header(
                "x-project-online-token",
                request
                    .x_project_online_token
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_header(
                "x-sharepoint-password",
                request
                    .x_sharepoint_password
                    .as_ref()
                    .map(|value| value.to_string()),
            )
            .with_body(serde_json::to_value(request.save_options).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Reschedules all project tasks ids, outline levels, start/finish dates, sets early/late dates, calculates slacks, work and cost fields.
    pub async fn put_recalculate_project(
        &self,
        request: PutRecalculateProjectRequest,
    ) -> Result<ProjectRecalculateResponse, Error> {
        let mut path = "/tasks/{name}/recalculate/project".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "mode",
            request.mode.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "validate",
            request.validate.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_json::<ProjectRecalculateResponse>(&self.ctx, api_request).await
    }

    /// Recalculate project resource fields
    pub async fn put_recalculate_project_resource_fields(
        &self,
        request: PutRecalculateProjectResourceFieldsRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/recalculate/resourceFields".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Recalculate project uncomplete work
    pub async fn put_recalculate_project_uncomplete_work_to_start_after(
        &self,
        request: PutRecalculateProjectUncompleteWorkToStartAfterRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/recalculate/uncompleteWorkToStartAfter".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.after).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Recalculate project work as complete
    pub async fn put_recalculate_project_work_as_complete(
        &self,
        request: PutRecalculateProjectWorkAsCompleteRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/recalculate/projectWorkAsComplete".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "setZeroOrHundredPercentCompleteOnly",
            request
                .set_zero_or_hundred_percent_complete_only
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query).with_body(
            serde_json::to_value(request.complete_through).map_err(Error::Serialization)?,
        );

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Returns created report in PDF format.
    pub async fn get_report_pdf(&self, request: GetReportPdfRequest) -> Result<Vec<u8>, Error> {
        let mut path = "/tasks/{name}/report".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "type",
            Some(request.type_.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_binary(&self.ctx, api_request).await
    }

    /// Clears leveling delays that was previously added to the project during resource leveling.  If request body is empty, all leveling delays will be cleared.
    pub async fn clear_leveling(
        &self,
        request: ClearLevelingRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/resourceLevel".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query)
            .with_body(serde_json::to_value(request.task_uids).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Levels tasks for project’s resources. If request body is empty,  all project's resources with default leveling options will be leveled.
    pub async fn level_tasks(&self, request: LevelTasksRequest) -> Result<LevelingResponse, Error> {
        let mut path = "/tasks/{name}/resourceLevel".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.options).map_err(Error::Serialization)?);

        invoke_json::<LevelingResponse>(&self.ctx, api_request).await
    }

    /// Deletes a project resource with all references to it
    pub async fn delete_resource(
        &self,
        request: DeleteResourceRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/resources/{resourceUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "resourceUid", "}"),
            &request.resource_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get project resource.
    pub async fn get_resource(
        &self,
        request: GetResourceRequest,
    ) -> Result<ResourceResponse, Error> {
        let mut path = "/tasks/{name}/resources/{resourceUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "resourceUid", "}"),
            &request.resource_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ResourceResponse>(&self.ctx, api_request).await
    }

    /// Get resource's assignments.
    pub async fn get_resource_assignments(
        &self,
        request: GetResourceAssignmentsRequest,
    ) -> Result<AssignmentsResponse, Error> {
        let mut path = "/tasks/{name}/resources/{resourceUid}/assignments".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "resourceUid", "}"),
            &request.resource_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<AssignmentsResponse>(&self.ctx, api_request).await
    }

    /// Get timescaled data for a resource with the specified Uid.
    pub async fn get_resource_timephased_data(
        &self,
        request: GetResourceTimephasedDataRequest,
    ) -> Result<TimephasedDataResponse, Error> {
        let mut path = "/tasks/{name}/resources/{resourceUid}/timeScaleData".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "resourceUid", "}"),
            &request.resource_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "type",
            request.type_.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "startDate",
            request
                .start_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "endDate",
            request
                .end_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TimephasedDataResponse>(&self.ctx, api_request).await
    }

    /// Get a project's resources.
    pub async fn get_resources(
        &self,
        request: GetResourcesRequest,
    ) -> Result<ResourceItemsResponse, Error> {
        let mut path = "/tasks/{name}/resources".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ResourceItemsResponse>(&self.ctx, api_request).await
    }

    /// Add a new resource to a project.
    pub async fn post_resource(
        &self,
        request: PostResourceRequest,
    ) -> Result<ResourceItemResponse, Error> {
        let mut path = "/tasks/{name}/resources".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "resourceName",
            request
                .resource_name
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "beforeResourceId",
            request
                .before_resource_id
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query);

        invoke_json::<ResourceItemResponse>(&self.ctx, api_request).await
    }

    /// Updates resource with the specified Uid
    pub async fn put_resource(
        &self,
        request: PutResourceRequest,
    ) -> Result<ResourceResponse, Error> {
        let mut path = "/tasks/{name}/resources/{resourceUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(
            concat!("{", "resourceUid", "}"),
            &request.resource_uid.to_string(),
        );
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "mode",
            request.mode.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "recalculate",
            request.recalculate.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.resource).map_err(Error::Serialization)?);

        invoke_json::<ResourceResponse>(&self.ctx, api_request).await
    }

    /// Performs a risk analysys using Monte Carlo simulation and creates a risk analysis report.
    pub async fn get_risk_analysis_report(
        &self,
        request: GetRiskAnalysisReportRequest,
    ) -> Result<Vec<u8>, Error> {
        let mut path = "/tasks/{name}/riskAnalysisReport".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "taskUid",
            Some(request.task_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "distributionType",
            request
                .distribution_type
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "optimistic",
            request.optimistic.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "pessimistic",
            request.pessimistic.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "confidenceLevel",
            request
                .confidence_level
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "iterations",
            request.iterations.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_binary(&self.ctx, api_request).await
    }

    /// Deletes a project task with all references to it and rebuilds tasks tree.
    pub async fn delete_task(&self, request: DeleteTaskRequest) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get primavera properties for a task with the specified Uid.
    pub async fn get_primavera_task_properties(
        &self,
        request: GetPrimaveraTaskPropertiesRequest,
    ) -> Result<PrimaveraTaskPropertiesResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/primaveraProperties".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<PrimaveraTaskPropertiesResponse>(&self.ctx, api_request).await
    }

    /// Read project task.
    pub async fn get_task(&self, request: GetTaskRequest) -> Result<TaskResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TaskResponse>(&self.ctx, api_request).await
    }

    /// Get task assignments.
    pub async fn get_task_assignments(
        &self,
        request: GetTaskAssignmentsRequest,
    ) -> Result<AssignmentsResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/assignments".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<AssignmentsResponse>(&self.ctx, api_request).await
    }

    /// Get recurring info for a task with the specified Uid
    pub async fn get_task_recurring_info(
        &self,
        request: GetTaskRecurringInfoRequest,
    ) -> Result<RecurringInfoResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/recurringInfo".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<RecurringInfoResponse>(&self.ctx, api_request).await
    }

    /// Get timescaled data for a task with the specified Uid.
    pub async fn get_task_timephased_data(
        &self,
        request: GetTaskTimephasedDataRequest,
    ) -> Result<TimephasedDataResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/timeScaleData".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "type",
            request.type_.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "startDate",
            request
                .start_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "endDate",
            request
                .end_date
                .as_ref()
                .map(|value| value.format(dates::DATE_FORMAT).to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TimephasedDataResponse>(&self.ctx, api_request).await
    }

    /// Get a project's tasks.
    pub async fn get_tasks(&self, request: GetTasksRequest) -> Result<TaskItemsResponse, Error> {
        let mut path = "/tasks/{name}/tasks".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TaskItemsResponse>(&self.ctx, api_request).await
    }

    /// Add a new task to a project.
    pub async fn post_task(&self, request: PostTaskRequest) -> Result<TaskItemResponse, Error> {
        let mut path = "/tasks/{name}/tasks".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "taskName",
            request.task_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "beforeTaskId",
            request
                .before_task_id
                .as_ref()
                .map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query);

        invoke_json::<TaskItemResponse>(&self.ctx, api_request).await
    }

    /// Adds a new recurring task.
    pub async fn post_task_recurring_info(
        &self,
        request: PostTaskRecurringInfoRequest,
    ) -> Result<TaskItemResponse, Error> {
        let mut path = "/tasks/{name}/tasks/recurringInfo".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "parentTaskUid",
            Some(request.parent_task_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "taskName",
            Some(request.task_name.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "calendarName",
            Some(request.calendar_name.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_body(serde_json::to_value(request.recurring_info).map_err(Error::Serialization)?);

        invoke_json::<TaskItemResponse>(&self.ctx, api_request).await
    }

    /// Create multiple tasks by single request.
    pub async fn post_tasks(&self, request: PostTasksRequest) -> Result<TaskItemsResponse, Error> {
        let mut path = "/tasks/{name}/tasks/batch".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_body(serde_json::to_value(request.requests).map_err(Error::Serialization)?);

        invoke_json::<TaskItemsResponse>(&self.ctx, api_request).await
    }

    /// Move one task to another parent task.
    pub async fn put_move_task(
        &self,
        request: PutMoveTaskRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/move".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "parentTaskUid",
            Some(request.parent_task_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Move a task to another position under the same parent and the same outline level
    pub async fn put_move_task_to_sibling(
        &self,
        request: PutMoveTaskToSiblingRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/moveToSibling".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "beforeTaskUid",
            Some(request.before_task_uid.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Updates special task getting by task UID
    pub async fn put_task(&self, request: PutTaskRequest) -> Result<TaskResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "mode",
            request.mode.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "recalculate",
            request.recalculate.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.task).map_err(Error::Serialization)?);

        invoke_json::<TaskResponse>(&self.ctx, api_request).await
    }

    /// Updates existing task's recurring info. Note that task should be already recurring.
    pub async fn put_task_recurring_info(
        &self,
        request: PutTaskRecurringInfoRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/tasks/{taskUid}/recurringInfo".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "taskUid", "}"), &request.task_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.recurring_info).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Delete task link.
    pub async fn delete_task_link(
        &self,
        request: DeleteTaskLinkRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/taskLinks/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get tasks' links of a project.
    pub async fn get_task_links(
        &self,
        request: GetTaskLinksRequest,
    ) -> Result<TaskLinksResponse, Error> {
        let mut path = "/tasks/{name}/taskLinks".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TaskLinksResponse>(&self.ctx, api_request).await
    }

    /// Adds a new task link to a project.
    pub async fn post_task_link(
        &self,
        request: PostTaskLinkRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/taskLinks".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_body(serde_json::to_value(request.task_link).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Updates existing task link.
    pub async fn put_task_link(
        &self,
        request: PutTaskLinkRequest,
    ) -> Result<TaskLinkResponse, Error> {
        let mut path = "/tasks/{name}/taskLinks/{index}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "index", "}"), &request.index.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.task_link).map_err(Error::Serialization)?);

        invoke_json::<TaskLinkResponse>(&self.ctx, api_request).await
    }

    /// Clears all VBA macros from the project.
    pub async fn clear_vba(&self, request: ClearVbaRequest) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/vbaproject".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Deletes a VBA module.
    pub async fn delete_vba_module(
        &self,
        request: DeleteVbaModuleRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/vbaproject/modules/{module}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "module", "}"), &request.module.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Returns VBA module by name or index.
    pub async fn get_vba_module(
        &self,
        request: GetVbaModuleRequest,
    ) -> Result<VbaModuleResponse, Error> {
        let mut path = "/tasks/{name}/vbaproject/modules/{module}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "module", "}"), &request.module.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<VbaModuleResponse>(&self.ctx, api_request).await
    }

    /// Returns VBA project.
    pub async fn get_vba_project(
        &self,
        request: GetVbaProjectRequest,
    ) -> Result<VbaProjectResponse, Error> {
        let mut path = "/tasks/{name}/vbaproject".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<VbaProjectResponse>(&self.ctx, api_request).await
    }

    /// Adds a new VBA module.
    pub async fn post_vba_module(
        &self,
        request: PostVbaModuleRequest,
    ) -> Result<VbaModuleResponse, Error> {
        let mut path = "/tasks/{name}/vbaproject/modules".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query)
            .with_body(serde_json::to_value(request.module).map_err(Error::Serialization)?);

        invoke_json::<VbaModuleResponse>(&self.ctx, api_request).await
    }

    /// Updates a VBA module's source code.
    pub async fn put_vba_module(
        &self,
        request: PutVbaModuleRequest,
    ) -> Result<VbaModuleResponse, Error> {
        let mut path = "/tasks/{name}/vbaproject/modules/{module}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "module", "}"), &request.module.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.update_request).map_err(Error::Serialization)?);

        invoke_json::<VbaModuleResponse>(&self.ctx, api_request).await
    }

    /// Create table text style in specified view.
    pub async fn create_table_text_style(
        &self,
        request: CreateTableTextStyleRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/views/{viewUid}/tabletextstyles".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "viewUid", "}"), &request.view_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Post"), path, query).with_body(
            serde_json::to_value(request.table_text_style).map_err(Error::Serialization)?,
        );

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Delete specified table text style from specified view.
    pub async fn delete_table_text_style(
        &self,
        request: DeleteTableTextStyleRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/views/{viewUid}/tabletextstyles/{rowUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "viewUid", "}"), &request.view_uid.to_string());
        path = path.replace(concat!("{", "rowUid", "}"), &request.row_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "field",
            request.field.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Delete"), path, query);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Read all table text styles from specified view.
    pub async fn get_all_table_text_styles(
        &self,
        request: GetAllTableTextStylesRequest,
    ) -> Result<TableTextStylesResponse, Error> {
        let mut path = "/tasks/{name}/views/{viewUid}/tabletextstyles".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "viewUid", "}"), &request.view_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TableTextStylesResponse>(&self.ctx, api_request).await
    }

    /// Read specified table text style from specified view.
    pub async fn get_table_text_style(
        &self,
        request: GetTableTextStyleRequest,
    ) -> Result<TableTextStyleResponse, Error> {
        let mut path = "/tasks/{name}/views/{viewUid}/tabletextstyles/{rowUid}".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "viewUid", "}"), &request.view_uid.to_string());
        path = path.replace(concat!("{", "rowUid", "}"), &request.row_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "field",
            request.field.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<TableTextStyleResponse>(&self.ctx, api_request).await
    }

    /// Read all project views.
    pub async fn get_views(&self, request: GetViewsRequest) -> Result<ViewsResponse, Error> {
        let mut path = "/tasks/{name}/views".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<ViewsResponse>(&self.ctx, api_request).await
    }

    /// Update table text style in specified view.
    pub async fn update_table_text_style(
        &self,
        request: UpdateTableTextStyleRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/views/{viewUid}/tabletextstyles".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        path = path.replace(concat!("{", "viewUid", "}"), &request.view_uid.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query).with_body(
            serde_json::to_value(request.table_text_style).map_err(Error::Serialization)?,
        );

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }

    /// Get a project's WBS Definition.
    pub async fn get_wbs_definition(
        &self,
        request: GetWbsDefinitionRequest,
    ) -> Result<WbsDefinitionResponse, Error> {
        let mut path = "/tasks/{name}/wbsDefinition".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Get"), path, query);

        invoke_json::<WbsDefinitionResponse>(&self.ctx, api_request).await
    }

    /// Renumber WBS code of passed tasks (if specified) or all project's tasks.
    pub async fn put_renumber_wbs_code(
        &self,
        request: PutRenumberWbsCodeRequest,
    ) -> Result<AsposeResponse, Error> {
        let mut path = "/tasks/{name}/renumberWbsCode".to_string();
        path = path.replace(concat!("{", "name", "}"), &request.name.to_string());
        let mut query: Vec<(String, String)> = Vec::new();
        add_query_param(
            &mut path,
            &mut query,
            "storage",
            request.storage.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "fileName",
            request.file_name.as_ref().map(|value| value.to_string()),
        );
        add_query_param(
            &mut path,
            &mut query,
            "folder",
            request.folder.as_ref().map(|value| value.to_string()),
        );

        let api_request = ApiRequest::new(http_method("Put"), path, query)
            .with_body(serde_json::to_value(request.task_uids).map_err(Error::Serialization)?);

        invoke_json::<AsposeResponse>(&self.ctx, api_request).await
    }
}
