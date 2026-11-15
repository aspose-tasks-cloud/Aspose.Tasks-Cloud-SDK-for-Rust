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
async fn get_outline_codes_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_outline_codes").await;

    let result = tasks_api
        .get_outline_codes(GetOutlineCodesRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getOutlineCodes failed");

    let list = result
        .outline_codes
        .expect("no outlineCodes in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 2);
}

#[tokio::test]
async fn get_outline_code_by_index_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_outline_code_by_index").await;

    let result = tasks_api
        .get_outline_code_by_index(GetOutlineCodeByIndexRequest {
            name: file_name.to_string(),
            index: 1,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getOutlineCodeByIndex failed");

    let outline_code = result.outline_code.expect("no outlineCode in response");
    assert_eq!(
        outline_code.guid.as_deref(),
        Some("F45D601B-70C5-E311-A5BA-D43D7E937F92")
    );
}

#[tokio::test]
async fn delete_outline_code_by_index_should_remove_outline_code() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "delete_outline_code_by_index").await;

    tasks_api
        .delete_outline_code_by_index(DeleteOutlineCodeByIndexRequest {
            name: file_name.to_string(),
            index: 1,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteOutlineCodeByIndex failed");

    let result = tasks_api
        .get_outline_codes(GetOutlineCodesRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getOutlineCodes failed");

    let list = result
        .outline_codes
        .expect("no outlineCodes in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].index, Some(1));
}
