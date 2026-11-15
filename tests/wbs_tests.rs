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
async fn get_wbs_definition_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "WBSDefinition.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_wbs_definition").await;

    let result = tasks_api
        .get_wbs_definition(GetWbsDefinitionRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getWbsDefinition failed");

    let wbs_definition = result.wbs_definition.expect("no wbsDefinition in response");
    assert_eq!(wbs_definition.generate_wbs_code, Some(true));
    assert_eq!(wbs_definition.verify_uniqueness, Some(true));
}

#[tokio::test]
async fn put_renumber_wbs_code_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "WBSDefinition.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_renumber_wbs_code").await;

    tasks_api
        .put_renumber_wbs_code(PutRenumberWbsCodeRequest {
            name: file_name.to_string(),
            task_uids: Vec::new(),
            file_name: None,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("putRenumberWbsCode failed");
}
