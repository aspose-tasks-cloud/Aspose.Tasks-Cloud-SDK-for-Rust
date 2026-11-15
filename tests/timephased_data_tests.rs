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
async fn get_task_timephased_data_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_timephased_data").await;

    let result = tasks_api
        .get_task_timephased_data(GetTaskTimephasedDataRequest {
            name: file_name.to_string(),
            task_uid: 27,
            type_: Some(TimephasedDataType::TaskWork),
            start_date: None,
            end_date: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getTaskTimephasedData failed");

    let items = result.items.expect("no items in response");
    assert!(!items.is_empty());
    for item in &items {
        assert_eq!(
            item.timephased_data_type,
            Some(TimephasedDataType::TaskWork)
        );
        assert_eq!(item.uid, Some(27));
    }
}

#[tokio::test]
async fn get_resource_timephased_data_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "get_resource_timephased_data").await;

    let result = tasks_api
        .get_resource_timephased_data(GetResourceTimephasedDataRequest {
            name: file_name.to_string(),
            resource_uid: 1,
            type_: Some(TimephasedDataType::ResourceWork),
            start_date: None,
            end_date: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getResourceTimephasedData failed");

    let items = result.items.expect("no items in response");
    assert!(!items.is_empty());
    for item in &items {
        assert_eq!(
            item.timephased_data_type,
            Some(TimephasedDataType::ResourceWork)
        );
        assert_eq!(item.uid, Some(1));
    }
}

#[tokio::test]
async fn get_assignment_timephased_data_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "get_assignment_timephased_data").await;

    let result = tasks_api
        .get_assignment_timephased_data(GetAssignmentTimephasedDataRequest {
            name: file_name.to_string(),
            assignment_uid: 66,
            type_: Some(TimephasedDataType::AssignmentWork),
            start_date: None,
            end_date: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getAssignmentTimephasedData failed");

    let items = result.items.expect("no items in response");
    assert!(!items.is_empty());
    for item in &items {
        assert_eq!(
            item.timephased_data_type,
            Some(TimephasedDataType::AssignmentWork)
        );
        assert_eq!(item.uid, Some(66));
    }
}
