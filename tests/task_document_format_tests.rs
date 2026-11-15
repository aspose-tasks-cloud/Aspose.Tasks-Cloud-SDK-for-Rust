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
async fn get_task_document_with_format_should_return_csv_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "get_task_document_with_format").await;

    let result = tasks_api
        .get_task_document_with_format(GetTaskDocumentWithFormatRequest {
            name: file_name.to_string(),
            format: ProjectFileFormat::Csv,
            return_as_zip_archive: None,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getTaskDocumentWithFormat failed");

    assert!(!result.is_empty());
    let lines = common::bytes_to_lines(&result);
    assert_eq!(
        lines[0],
        "ID;Task_Name;Outline_Level;Duration;Start_Date;Finish_Date;Percent_Comp;Cost;Work"
    );
    assert_eq!(
        lines[1],
        "1;Five to Eight Weeks Before Moving;1;16 days;Thu 01.01.04 08:00;Thu 22.01.04 17:00;0%;$0;0 hrs"
    );
}

#[tokio::test]
async fn get_task_document_with_format_should_return_zipped_html() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "get_task_document_with_format_zip").await;

    let result = tasks_api
        .get_task_document_with_format(GetTaskDocumentWithFormatRequest {
            name: file_name.to_string(),
            format: ProjectFileFormat::Html,
            return_as_zip_archive: Some(true),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getTaskDocumentWithFormat failed");

    assert!(!result.is_empty());
}
