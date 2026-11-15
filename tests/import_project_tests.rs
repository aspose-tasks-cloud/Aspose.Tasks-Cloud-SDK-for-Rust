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

mod common;

use aspose_tasks_cloud::models::*;

#[tokio::test]
async fn put_import_project_from_file_should_import_project() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "p6_multiproject.xml";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "put_import_project_from_file").await;

    tasks_api
        .put_import_project_from_file(PutImportProjectFromFileRequest {
            name: file_name.to_string(),
            project_uid: "111".to_string(),
            filename: "imported_from_primavera.xml".to_string(),
            file_type: Some(ImportedProjectType::PrimaveraXml),
            output_file_format: Some(ProjectFileFormat::P6xml),
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("putImportProjectFromFile failed");

    let result = tasks_api
        .get_tasks(GetTasksRequest {
            name: "imported_from_primavera.xml".to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getTasks failed");

    let task_items = result
        .tasks
        .expect("no tasks in response")
        .task_item
        .unwrap();
    assert_eq!(task_items.len(), 12);
}

// Ignored because real credentials are required.
#[tokio::test]
#[ignore]
async fn put_import_project_from_db_should_import_project() {
    let tasks_api = common::initialize_tasks_api();

    tasks_api
        .put_import_project_from_db(PutImportProjectFromDbRequest {
            database_type: ProjectDatabaseType::Msp,
            connection_string:
                "Data Source=db.contoso.com;Initial Catalog=ProjectServer;Persist Security Info=True;User ID=sa;Password=pwd;"
                    .to_string(),
            project_uid: "E6426C44-D6CB-4B9C-AF16-48910ACE0F54".to_string(),
            filename: "imported_from_db.xml".to_string(),
            format: Some(ProjectFileFormat::P6xml),
            folder: Some(common::REMOTE_BASE_TEST_DATA_FOLDER.to_string()),
            storage: None,
            database_schema: Some("dbo".to_string()),
        })
        .await
        .expect("putImportProjectFromDb failed");

    let result = tasks_api
        .get_project_ids(GetProjectIdsRequest {
            name: "imported_from_db.xml".to_string(),
            folder: Some(common::REMOTE_BASE_TEST_DATA_FOLDER.to_string()),
            storage: None,
        })
        .await
        .expect("getProjectIds failed");

    assert_eq!(result.project_ids, Some(vec!["1".to_string()]));
}

// Ignored because real credentials are required.
#[tokio::test]
#[ignore]
async fn put_import_project_from_project_online_by_token_should_import_project() {
    let tasks_api = common::initialize_tasks_api();

    tasks_api
        .put_import_project_from_project_online(PutImportProjectFromProjectOnlineRequest {
            name: "NewProductDev.mpp".to_string(),
            guid: "E6426C44-D6CB-4B9C-AF16-48910ACE0F54".to_string(),
            site_url: "http://project_server_instance.local/sites/pwa".to_string(),
            user_name: None,
            format: Some(ProjectFileFormat::P6xml),
            folder: Some(common::REMOTE_BASE_TEST_DATA_FOLDER.to_string()),
            storage: None,
            x_project_online_token: Some("SOMESECRETTOKEN".to_string()),
            x_sharepoint_password: None,
        })
        .await
        .expect("putImportProjectFromProjectOnline failed");

    let content = tasks_api
        .download_file(DownloadFileRequest {
            path: "NewProductDev.mpp".to_string(),
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("downloadFile failed");

    assert!(!content.is_empty());
}

// Ignored because real credentials are required.
#[tokio::test]
#[ignore]
async fn put_import_project_from_project_online_by_password_should_import_project() {
    let tasks_api = common::initialize_tasks_api();

    tasks_api
        .put_import_project_from_project_online(PutImportProjectFromProjectOnlineRequest {
            name: "NewProductDev.mpp".to_string(),
            guid: "E6426C44-D6CB-4B9C-AF16-48910ACE0F54".to_string(),
            site_url: "http://project_server_instance.local/sites/pwa".to_string(),
            user_name: Some("SomeLogin".to_string()),
            format: Some(ProjectFileFormat::P6xml),
            folder: Some(common::REMOTE_BASE_TEST_DATA_FOLDER.to_string()),
            storage: None,
            x_project_online_token: None,
            x_sharepoint_password: Some("SomePassword".to_string()),
        })
        .await
        .expect("putImportProjectFromProjectOnline failed");

    let content = tasks_api
        .download_file(DownloadFileRequest {
            path: "NewProductDev.mpp".to_string(),
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("downloadFile failed");

    assert!(!content.is_empty());
}
