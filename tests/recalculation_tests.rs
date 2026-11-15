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
async fn put_recalculate_project_should_return_validation_result() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_recalculate_project").await;

    let post_task_result = tasks_api
        .post_task(PostTaskRequest {
            name: file_name.to_string(),
            task_name: Some("NewTaskName".to_string()),
            before_task_id: None,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postTask failed");
    assert_eq!(post_task_result.code, Some(201));

    let task_uid = post_task_result
        .task_item
        .expect("no taskItem in response")
        .uid
        .unwrap();

    let get_task_result = tasks_api
        .get_task(GetTaskRequest {
            name: file_name.to_string(),
            task_uid,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("getTask failed");
    assert_eq!(get_task_result.code, Some(200));

    let mut task = get_task_result.task.expect("no task in response");
    task.name = Some("New task Name".to_string());
    task.actual_start = Some(common::dt(2000, 10, 20, 0, 0, 0));
    task.actual_finish = Some(common::dt(2000, 10, 9, 0, 0, 0));
    task.cost = Some(100.0);

    let put_task_result = tasks_api
        .put_task(PutTaskRequest {
            name: file_name.to_string(),
            task_uid,
            task,
            mode: None,
            recalculate: Some(false),
            storage: None,
            folder: Some(folder.clone()),
            file_name: None,
        })
        .await
        .expect("putTask failed");
    assert_eq!(put_task_result.code, Some(200));

    let result = tasks_api
        .put_recalculate_project(PutRecalculateProjectRequest {
            name: file_name.to_string(),
            mode: Some(CalculationMode::None),
            validate: Some(true),
            file_name: Some(file_name.to_string()),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("putRecalculateProject failed");

    assert_eq!(result.code, Some(200));
    assert_eq!(
        result
            .result
            .expect("no result in response")
            .validation_state,
        Some(ProjectValidationState::Valid)
    );
}

#[tokio::test]
async fn put_recalculate_project_resource_fields_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(
        &tasks_api,
        file_name,
        "put_recalculate_project_resource_fields",
    )
    .await;

    tasks_api
        .put_recalculate_project_resource_fields(PutRecalculateProjectResourceFieldsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
            file_name: None,
        })
        .await
        .expect("putRecalculateProjectResourceFields failed");
}

#[tokio::test]
async fn put_recalculate_project_uncomplete_work_to_start_after_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(
        &tasks_api,
        file_name,
        "put_recalculate_project_uncomplete_work",
    )
    .await;

    tasks_api
        .put_recalculate_project_uncomplete_work_to_start_after(
            PutRecalculateProjectUncompleteWorkToStartAfterRequest {
                name: file_name.to_string(),
                after: common::dt(2010, 10, 10, 0, 0, 0),
                storage: None,
                folder: Some(folder),
                file_name: None,
            },
        )
        .await
        .expect("putRecalculateProjectUncompleteWorkToStartAfter failed");
}

#[tokio::test]
async fn put_recalculate_project_work_as_complete_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(
        &tasks_api,
        file_name,
        "put_recalculate_project_work_as_complete",
    )
    .await;

    tasks_api
        .put_recalculate_project_work_as_complete(PutRecalculateProjectWorkAsCompleteRequest {
            name: file_name.to_string(),
            complete_through: common::dt(2010, 10, 10, 0, 0, 0),
            set_zero_or_hundred_percent_complete_only: None,
            storage: None,
            folder: Some(folder),
            file_name: None,
        })
        .await
        .expect("putRecalculateProjectWorkAsComplete failed");
}
