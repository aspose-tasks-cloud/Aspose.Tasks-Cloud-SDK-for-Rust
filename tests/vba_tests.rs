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
async fn get_vba_project_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_vba_project").await;

    let result = tasks_api
        .get_vba_project(GetVbaProjectRequest {
            name: file_name.to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaProject failed");

    let vba_project = result.vba_project.expect("no vbaProject in response");
    let modules = vba_project.modules.expect("no modules in response");
    assert_eq!(modules.len(), 8);
    assert_eq!(modules[1].name.as_deref(), Some("Module1"));
    assert!(modules[1]
        .source_code
        .as_deref()
        .expect("no sourceCode in response")
        .starts_with("Type MEMORYSTATUS"));
}
