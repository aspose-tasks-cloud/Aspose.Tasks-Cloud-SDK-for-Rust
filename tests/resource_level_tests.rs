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
async fn level_tasks_without_body_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "level_tasks").await;

    let result = tasks_api
        .level_tasks(LevelTasksRequest {
            name: file_name.to_string(),
            options: None,
            file_name: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("levelTasks failed");

    let affected = result
        .affected_task_uids
        .expect("no affectedTaskUids in response");
    assert_eq!(affected.len(), 2);
}

#[tokio::test]
async fn level_tasks_with_options_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "level_tasks_with_options").await;

    let result = tasks_api
        .level_tasks(LevelTasksRequest {
            name: file_name.to_string(),
            options: Some(LevelingOptions {
                leveling_order: Some(LevelingOrder::Standard),
                resource_uids: Some(vec![2, 999]),
                ..Default::default()
            }),
            file_name: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("levelTasks failed");

    let affected = result
        .affected_task_uids
        .expect("no affectedTaskUids in response");
    assert_eq!(affected.len(), 1);
}

#[tokio::test]
async fn clear_leveling_without_body_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "clear_leveling").await;

    tasks_api
        .clear_leveling(ClearLevelingRequest {
            name: file_name.to_string(),
            task_uids: None,
            file_name: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("clearLeveling failed");
}

#[tokio::test]
async fn clear_leveling_with_task_uids_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "clear_leveling_with_task_uids").await;

    tasks_api
        .clear_leveling(ClearLevelingRequest {
            name: file_name.to_string(),
            task_uids: Some(vec![24, 9999]),
            file_name: None,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("clearLeveling failed");
}
