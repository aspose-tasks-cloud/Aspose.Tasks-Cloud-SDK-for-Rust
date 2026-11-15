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
use aspose_tasks_cloud::Error;

fn get_task_request(name: &str, folder: &str, task_uid: i32) -> GetTaskRequest {
    GetTaskRequest {
        name: name.to_string(),
        task_uid,
        folder: Some(folder.to_string()),
        storage: None,
    }
}

#[tokio::test]
async fn get_tasks_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Project2016.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_tasks").await;

    let result = tasks_api
        .get_tasks(GetTasksRequest {
            name: file_name.to_string(),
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
    assert_eq!(task_items.len(), 6);

    let first_task = task_items
        .iter()
        .find(|task| task.uid == Some(5))
        .expect("task with uid 5 not found");
    assert_eq!(first_task.name.as_deref(), Some("Summary Task 1"));
    assert_eq!(first_task.start, Some(common::dt(2015, 8, 3, 8, 0, 0)));
    assert_eq!(first_task.finish, Some(common::dt(2015, 8, 6, 17, 0, 0)));
    assert_eq!(
        first_task
            .link
            .as_ref()
            .and_then(|link| link.href.as_deref()),
        Some("/5")
    );
}

#[tokio::test]
async fn get_task_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Project2016.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task").await;

    let result = tasks_api
        .get_task(get_task_request(file_name, &folder, 5))
        .await
        .expect("getTask failed");

    let task = result.task.expect("no task in response");
    assert_eq!(task.uid, Some(5));
    assert_eq!(task.subtasks_uids, Some(vec![1, 2, 3, 4]));
    assert_eq!(task.name.as_deref(), Some("Summary Task 1"));
    assert_eq!(task.start, Some(common::dt(2015, 8, 3, 8, 0, 0)));
    assert_eq!(task.finish, Some(common::dt(2015, 8, 6, 17, 0, 0)));
    assert_eq!(task.remaining_work.as_deref(), Some("1.08:00:00"));
    assert_eq!(task.work_variance, Some(1920.0));
}

#[tokio::test]
async fn delete_task_should_remove_task() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Project2016.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_task").await;

    tasks_api
        .delete_task(DeleteTaskRequest {
            name: file_name.to_string(),
            task_uid: 4,
            folder: Some(folder.clone()),
            storage: None,
            file_name: None,
        })
        .await
        .expect("deleteTask failed");

    let result = tasks_api
        .get_tasks(GetTasksRequest {
            name: file_name.to_string(),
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
    assert_eq!(task_items.len(), 5);
    assert!(!task_items.iter().any(|task| task.uid == Some(4)));
}

#[tokio::test]
async fn post_tasks_should_create_multiple_tasks() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_tasks").await;

    let first_task = TaskCreationRequest {
        task_name: Some("SomeFirstTaskName".to_string()),
        ..Default::default()
    };
    let second_task = TaskCreationRequest {
        task_name: Some("SomeSecondTaskNameWithParent".to_string()),
        parent_task_uid: Some(2),
        ..Default::default()
    };
    let requests = vec![first_task, second_task.clone()];
    let requests_len = requests.len();

    let post_result = tasks_api
        .post_tasks(PostTasksRequest {
            name: file_name.to_string(),
            requests,
            file_name: None,
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("postTasks failed");

    assert_eq!(post_result.code, Some(201));
    let task_items = post_result
        .tasks
        .expect("no tasks in response")
        .task_item
        .unwrap();
    assert_eq!(task_items.len(), requests_len);

    let new_subtask_uid = task_items
        .iter()
        .find(|task| task.name == second_task.task_name)
        .expect("created task not found")
        .uid
        .unwrap();

    let get_result = tasks_api
        .get_task(get_task_request(
            file_name,
            &folder,
            second_task.parent_task_uid.unwrap(),
        ))
        .await
        .expect("getTask failed");

    let subtasks_uids = get_result.task.expect("no task in response").subtasks_uids;
    assert!(subtasks_uids
        .expect("no subtasks")
        .contains(&new_subtask_uid));
}

#[tokio::test]
async fn post_task_should_create_task() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Project2016.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_task").await;

    let post_result = tasks_api
        .post_task(PostTaskRequest {
            name: file_name.to_string(),
            task_name: Some("New task name".to_string()),
            before_task_id: Some(4),
            file_name: None,
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("postTask failed");

    assert_eq!(post_result.code, Some(201));
    let task_item = post_result.task_item.expect("no taskItem in response");

    let get_result = tasks_api
        .get_task(get_task_request(file_name, &folder, task_item.uid.unwrap()))
        .await
        .expect("getTask failed");

    assert!(get_result.task.is_some());
}

#[tokio::test]
async fn put_task_should_modify_task() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Project2016.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_task").await;

    let get_result = tasks_api
        .get_task(get_task_request(file_name, &folder, 4))
        .await
        .expect("getTask failed");

    let mut task = get_result.task.expect("no task in response");
    task.name = Some("Modified task name".to_string());
    task.is_manual = Some(true);
    task.manual_start = Some(common::dt(2015, 10, 1, 9, 15, 0));
    task.manual_finish = Some(common::dt(2015, 10, 1, 17, 15, 0));

    let put_result = tasks_api
        .put_task(PutTaskRequest {
            name: file_name.to_string(),
            task_uid: 4,
            task,
            mode: Some(CalculationMode::None),
            recalculate: Some(false),
            storage: None,
            folder: Some(folder.clone()),
            file_name: None,
        })
        .await
        .expect("putTask failed");

    assert_eq!(put_result.code, Some(200));

    let get_result = tasks_api
        .get_task(get_task_request(file_name, &folder, 4))
        .await
        .expect("getTask failed");

    let task = get_result.task.expect("no task in response");
    assert_eq!(task.name.as_deref(), Some("Modified task name"));
    assert_eq!(task.is_manual, Some(true));
    assert_eq!(task.manual_start, Some(common::dt(2015, 10, 1, 9, 15, 0)));
    assert_eq!(task.manual_finish, Some(common::dt(2015, 10, 1, 17, 15, 0)));
}

#[tokio::test]
async fn get_task_assignments_should_return_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_assignments").await;

    let result = tasks_api
        .get_task_assignments(GetTaskAssignmentsRequest {
            name: file_name.to_string(),
            task_uid: 1,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getTaskAssignments failed");

    assert!(result.assignments.is_some());
}

#[tokio::test]
async fn put_move_task_should_move_task_under_new_parent() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_move_task").await;

    let get_result = tasks_api
        .get_task(get_task_request(file_name, &folder, 6))
        .await
        .expect("getTask failed");
    let subtasks_uids = get_result
        .task
        .expect("no task in response")
        .subtasks_uids
        .unwrap_or_default();
    assert!(!subtasks_uids.contains(&10));

    let put_move_result = tasks_api
        .put_move_task(PutMoveTaskRequest {
            name: file_name.to_string(),
            task_uid: 10,
            parent_task_uid: 6,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putMoveTask failed");
    assert_eq!(put_move_result.code, Some(200));

    let get_result = tasks_api
        .get_task(get_task_request(file_name, &folder, 6))
        .await
        .expect("getTask failed");
    let subtasks_uids = get_result
        .task
        .expect("no task in response")
        .subtasks_uids
        .unwrap_or_default();
    assert!(subtasks_uids.contains(&10));
}

#[tokio::test]
async fn put_move_task_to_sibling_should_reorder_tasks() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_move_task_to_sibling").await;

    let put_move_result = tasks_api
        .put_move_task_to_sibling(PutMoveTaskToSiblingRequest {
            name: file_name.to_string(),
            task_uid: 40,
            before_task_uid: 41,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putMoveTaskToSibling failed");
    assert_eq!(put_move_result.code, Some(200));

    let get_result = tasks_api
        .get_task(get_task_request(file_name, &folder, 38))
        .await
        .expect("getTask failed");

    assert_eq!(
        get_result.task.expect("no task in response").subtasks_uids,
        Some(vec![39, 40, 41])
    );
}

#[tokio::test]
async fn put_move_task_to_sibling_should_return_404_for_unknown_uid() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "put_move_task_to_sibling_not_found").await;

    let result = tasks_api
        .put_move_task_to_sibling(PutMoveTaskToSiblingRequest {
            name: file_name.to_string(),
            task_uid: 99999,
            before_task_uid: -1,
            file_name: None,
            storage: None,
            folder: Some(folder),
        })
        .await;

    match result {
        Err(Error::Api(e)) => {
            assert_eq!(e.code, 404);
            assert!(e.body.contains("TaskDoesntExist"));
            assert!(e.body.contains("Task with 99999 Uid doesn't exist"));
        }
        other => panic!("expected 404 api error, got {:?}", other),
    }
}
