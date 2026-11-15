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

//! All tests are ignored because real Project Online credentials are required.

mod common;

use aspose_tasks_cloud::models::*;

const SITE_URL: &str = "http://project_server_instance.local/sites/pwa";

#[tokio::test]
#[ignore]
async fn get_project_list_by_token_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();

    let result = tasks_api
        .get_project_list(GetProjectListRequest {
            site_url: SITE_URL.to_string(),
            user_name: None,
            x_project_online_token: Some("SOMESECRETTOKEN".to_string()),
            x_sharepoint_password: None,
        })
        .await
        .expect("getProjectList failed");

    let projects = result.projects.expect("no projects in response");
    assert!(!projects.project_info.expect("no projectInfo").is_empty());
}

#[tokio::test]
#[ignore]
async fn get_project_list_by_password_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();

    let result = tasks_api
        .get_project_list(GetProjectListRequest {
            site_url: SITE_URL.to_string(),
            user_name: Some("SomeLogin".to_string()),
            x_project_online_token: None,
            x_sharepoint_password: Some("SomePassword".to_string()),
        })
        .await
        .expect("getProjectList failed");

    let projects = result.projects.expect("no projects in response");
    assert!(!projects.project_info.expect("no projectInfo").is_empty());
}

#[tokio::test]
#[ignore]
async fn create_new_project_by_token_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    common::upload_file_to_storage(&tasks_api, file_name, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .create_new_project(CreateNewProjectRequest {
            name: file_name.to_string(),
            site_url: SITE_URL.to_string(),
            user_name: None,
            save_options: None,
            folder: None,
            storage: None,
            x_project_online_token: Some("SOMESECRETTOKEN".to_string()),
            x_sharepoint_password: None,
        })
        .await
        .expect("createNewProject failed");
}

#[tokio::test]
#[ignore]
async fn create_new_project_by_password_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    common::upload_file_to_storage(&tasks_api, file_name, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .create_new_project(CreateNewProjectRequest {
            name: file_name.to_string(),
            site_url: SITE_URL.to_string(),
            user_name: Some("SomeLogin".to_string()),
            save_options: None,
            folder: None,
            storage: None,
            x_project_online_token: None,
            x_sharepoint_password: Some("SomePassword".to_string()),
        })
        .await
        .expect("createNewProject failed");
}

#[tokio::test]
#[ignore]
async fn update_project_by_token_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    common::upload_file_to_storage(&tasks_api, file_name, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .update_project(UpdateProjectRequest {
            name: file_name.to_string(),
            site_url: SITE_URL.to_string(),
            user_name: None,
            save_options: None,
            folder: None,
            storage: None,
            x_project_online_token: Some("SOMESECRETTOKEN".to_string()),
            x_sharepoint_password: None,
        })
        .await
        .expect("updateProject failed");
}

#[tokio::test]
#[ignore]
async fn update_project_by_password_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    common::upload_file_to_storage(&tasks_api, file_name, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .update_project(UpdateProjectRequest {
            name: file_name.to_string(),
            site_url: SITE_URL.to_string(),
            user_name: Some("SomeLogin".to_string()),
            save_options: None,
            folder: None,
            storage: None,
            x_project_online_token: None,
            x_sharepoint_password: Some("SomePassword".to_string()),
        })
        .await
        .expect("updateProject failed");
}
