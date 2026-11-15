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

fn get_task_recurring_info_request(
    name: &str,
    folder: &str,
    task_uid: i32,
) -> GetTaskRecurringInfoRequest {
    GetTaskRecurringInfoRequest {
        name: name.to_string(),
        task_uid,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_task_recurring_info_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_recurring_info").await;

    let result = tasks_api
        .get_task_recurring_info(get_task_recurring_info_request(file_name, &folder, 6))
        .await
        .expect("getTaskRecurringInfo failed");

    let entity = result.recurring_info.expect("no recurringInfo in response");
    assert_eq!(entity.occurrences, Some(2));
    assert_eq!(entity.recurrence_pattern, Some(RecurrencePattern::Monthly));
    assert_eq!(entity.use_end_date, Some(true));
    assert_eq!(entity.monthly_use_ordinal_day, Some(false));
    assert_eq!(entity.monthly_day, Some(1));
    assert_eq!(entity.weekly_days, Some(WeekDayType::None));
    assert_eq!(entity.yearly_ordinal_number, Some(OrdinalNumber::Second));
}

#[tokio::test]
async fn put_task_recurring_info_should_modify_recurring_info() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_task_recurring_info").await;

    let get_result = tasks_api
        .get_task_recurring_info(get_task_recurring_info_request(file_name, &folder, 6))
        .await
        .expect("getTaskRecurringInfo failed");

    let mut recurring_info = get_result
        .recurring_info
        .expect("no recurringInfo in response");
    recurring_info.occurrences = Some(10);

    tasks_api
        .put_task_recurring_info(PutTaskRecurringInfoRequest {
            name: file_name.to_string(),
            task_uid: 6,
            recurring_info,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putTaskRecurringInfo failed");

    let get_result = tasks_api
        .get_task_recurring_info(get_task_recurring_info_request(file_name, &folder, 6))
        .await
        .expect("getTaskRecurringInfo failed");

    let entity = get_result
        .recurring_info
        .expect("no recurringInfo in response");
    assert_eq!(entity.occurrences, Some(10));
    assert_eq!(entity.recurrence_pattern, Some(RecurrencePattern::Monthly));
    assert_eq!(entity.use_end_date, Some(true));
    assert_eq!(entity.monthly_use_ordinal_day, Some(false));
    assert_eq!(entity.monthly_day, Some(1));
    assert_eq!(entity.weekly_days, Some(WeekDayType::None));
    assert_eq!(entity.yearly_ordinal_number, Some(OrdinalNumber::Second));
}

#[tokio::test]
async fn post_task_recurring_info_should_create_recurring_task() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_task_recurring_info").await;

    let recurring_info = RecurringInfo {
        recurrence_pattern: Some(RecurrencePattern::Weekly),
        occurrences: Some(4),
        weekly_repetitions: Some(3),
        weekly_days: Some(WeekDayType::Thursday),
        start_date: Some(common::dt(2018, 1, 1, 8, 0, 0)),
        end_date: Some(common::dt(2018, 12, 31, 0, 0, 0)),
        use_end_date: Some(true),
        ..Default::default()
    };

    let post_result = tasks_api
        .post_task_recurring_info(PostTaskRecurringInfoRequest {
            name: file_name.to_string(),
            parent_task_uid: 0,
            task_name: "New recurring task".to_string(),
            recurring_info,
            calendar_name: "Standard".to_string(),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postTaskRecurringInfo failed");

    assert_eq!(post_result.code, Some(201));
    let task_item_uid = post_result
        .task_item
        .expect("no taskItem in response")
        .uid
        .unwrap();

    let get_result = tasks_api
        .get_task(GetTaskRequest {
            name: file_name.to_string(),
            task_uid: task_item_uid,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("getTask failed");

    let subtasks_uids = get_result
        .task
        .expect("no task in response")
        .subtasks_uids
        .expect("no subtasksUids in response");
    assert_eq!(subtasks_uids.len(), 18);

    let last_subtask_uid = *subtasks_uids.iter().max().unwrap();
    let get_result = tasks_api
        .get_task(GetTaskRequest {
            name: file_name.to_string(),
            task_uid: last_subtask_uid,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getTask failed");

    assert_eq!(
        get_result.task.expect("no task in response").start,
        Some(common::dt(2018, 12, 27, 8, 0, 0))
    );
}
