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
async fn get_project_ids_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "p6_multiproject.xml";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_project_ids").await;

    let result = tasks_api
        .get_project_ids(GetProjectIdsRequest {
            name: file_name.to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getProjectIds failed");

    assert_eq!(
        result.project_ids,
        Some(vec!["1".to_string(), "111".to_string()])
    );
}

#[tokio::test]
async fn get_task_document_should_return_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "testXer.xer";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_document").await;

    let result = tasks_api
        .get_task_document(GetTaskDocumentRequest {
            name: file_name.to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getTaskDocument failed");

    assert!(!result.is_empty());
}
