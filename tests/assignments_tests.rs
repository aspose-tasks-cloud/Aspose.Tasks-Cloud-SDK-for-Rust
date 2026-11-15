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

fn get_assignment_request(name: &str, folder: &str, assignment_uid: i32) -> GetAssignmentRequest {
    GetAssignmentRequest {
        name: name.to_string(),
        assignment_uid,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

fn get_assignments_request(name: &str, folder: &str) -> GetAssignmentsRequest {
    GetAssignmentsRequest {
        name: name.to_string(),
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_assignments_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_assignments").await;

    let result = tasks_api
        .get_assignments(get_assignments_request(file_name, &folder))
        .await
        .expect("getAssignments failed");

    let items = result
        .assignments
        .expect("no assignments in response")
        .assignment_item
        .unwrap();
    assert_eq!(items.len(), 6);
    assert_eq!(items[0].task_uid, Some(34));
    assert_eq!(items[0].uid, Some(63));
    assert_eq!(
        items[0].link.as_ref().and_then(|link| link.href.as_deref()),
        Some("/63")
    );
}

#[tokio::test]
async fn get_assignment_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_assignment").await;

    let result = tasks_api
        .get_assignment(get_assignment_request(file_name, &folder, 63))
        .await
        .expect("getAssignment failed");

    let assignment = result.assignment.expect("no assignment in response");
    assert_eq!(assignment.regular_work.as_deref(), Some("08:00:00"));
    assert_eq!(assignment.remaining_work.as_deref(), Some("08:00:00"));
    assert_eq!(assignment.start, Some(common::dt(2012, 7, 9, 8, 0, 0)));
}

#[tokio::test]
async fn get_resource_assignments_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_resource_assignments").await;

    let result = tasks_api
        .get_resource_assignments(GetResourceAssignmentsRequest {
            name: file_name.to_string(),
            resource_uid: 1,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getResourceAssignments failed");

    let list = result
        .assignments
        .expect("no assignments in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 6);
    assert!(list
        .iter()
        .all(|assignment| assignment.resource_uid == Some(1)));
}

#[tokio::test]
async fn post_assignment_should_create_assignment() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_assignment").await;

    let post_result = tasks_api
        .post_assignment(PostAssignmentRequest {
            name: file_name.to_string(),
            task_uid: 0,
            resource_uid: 1,
            units: Some(0.5),
            cost: None,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postAssignment failed");

    let assignment_uid = post_result
        .assignment_item
        .expect("no assignmentItem in response")
        .uid
        .unwrap();

    let get_result = tasks_api
        .get_assignment(get_assignment_request(file_name, &folder, assignment_uid))
        .await
        .expect("getAssignment failed");

    let assignment = get_result.assignment.expect("no assignment in response");
    assert_eq!(assignment.task_uid, Some(0));
    assert_eq!(assignment.resource_uid, Some(1));

    let task_result = tasks_api
        .get_task(GetTaskRequest {
            name: file_name.to_string(),
            task_uid: 0,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getTask failed");

    let task = task_result.task.expect("no task in response");
    assert_eq!(task.start, assignment.start);
    assert_eq!(task.finish, assignment.finish);
    assert_eq!(task.work, assignment.work);
    assert_eq!(task.cost, assignment.cost);
}

#[tokio::test]
async fn post_assignment_with_cost_should_create_assignment() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Cost_Res.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_assignment_with_cost").await;

    let post_result = tasks_api
        .post_assignment(PostAssignmentRequest {
            name: file_name.to_string(),
            task_uid: 0,
            resource_uid: 1,
            units: None,
            cost: Some(2.0),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postAssignment failed");

    let assignment_uid = post_result
        .assignment_item
        .expect("no assignmentItem in response")
        .uid
        .unwrap();

    let get_result = tasks_api
        .get_assignment(get_assignment_request(file_name, &folder, assignment_uid))
        .await
        .expect("getAssignment failed");

    assert_eq!(
        get_result
            .assignment
            .expect("no assignment in response")
            .cost,
        Some(2.0)
    );
}

#[tokio::test]
async fn put_assignment_should_modify_assignment() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_assignment").await;

    let get_result = tasks_api
        .get_assignment(get_assignment_request(file_name, &folder, 63))
        .await
        .expect("getAssignment failed");

    let mut assignment = get_result.assignment.expect("no assignment in response");
    assignment.task_uid = Some(0);

    tasks_api
        .put_assignment(PutAssignmentRequest {
            name: file_name.to_string(),
            assignment_uid: 63,
            assignment,
            mode: Some(CalculationMode::Automatic),
            recalculate: Some(true),
            storage: None,
            folder: Some(folder.clone()),
            file_name: None,
        })
        .await
        .expect("putAssignment failed");

    let result = tasks_api
        .get_assignments(get_assignments_request(file_name, &folder))
        .await
        .expect("getAssignments failed");

    let items = result
        .assignments
        .expect("no assignments in response")
        .assignment_item
        .unwrap();
    assert!(!items
        .iter()
        .any(|a| a.task_uid == Some(34) && a.resource_uid == Some(1)));
    assert!(items
        .iter()
        .any(|a| a.task_uid == Some(0) && a.resource_uid == Some(1) && a.uid == Some(63)));
}

#[tokio::test]
async fn put_assignment_should_modify_timephased_data_and_baselines() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "put_assignment_timephased_data").await;

    let get_result = tasks_api
        .get_assignment(get_assignment_request(file_name, &folder, 1))
        .await
        .expect("getAssignment failed");

    let mut modified = get_result.assignment.expect("no assignment in response");
    modified.cost = Some(100.0);
    modified.start = Some(common::dt(2001, 10, 10, 0, 0, 0));
    modified.finish = Some(common::dt(2002, 10, 10, 0, 0, 0));
    modified.baselines = Some(vec![AssignmentBaseline {
        baseline_number: Some(BaselineType::Baseline1),
        start: Some(common::dt(2002, 10, 10, 0, 0, 0)),
        ..Default::default()
    }]);
    modified.actual_work = Some("10:10:10".to_string());
    modified.actual_cost = Some(100.0);
    modified.actual_start = Some(common::dt(2001, 10, 10, 0, 0, 0));
    modified.actual_finish = Some(common::dt(2002, 10, 10, 0, 0, 0));
    modified.actual_overtime_work = Some("100:10:10".to_string());
    modified.work = Some("80:0:0".to_string());
    modified.uid = Some(1);
    modified.vac = Some(10.0);
    modified.work_contour = Some(WorkContourType::Contoured);
    modified.timephased_data = Some(vec![TimephasedData {
        uid: Some(1),
        start: Some(common::dt(2001, 10, 10, 9, 0, 0)),
        finish: Some(common::dt(2001, 10, 10, 14, 0, 0)),
        unit: Some(TimeUnitType::Hour),
        value: Some("4:0:0".to_string()),
        timephased_data_type: Some(TimephasedDataType::AssignmentRemainingWork),
    }]);

    let put_result = tasks_api
        .put_assignment(PutAssignmentRequest {
            name: file_name.to_string(),
            assignment_uid: 1,
            assignment: modified.clone(),
            mode: Some(CalculationMode::None),
            recalculate: Some(false),
            storage: None,
            folder: Some(folder),
            file_name: None,
        })
        .await
        .expect("putAssignment failed");

    let assignment = put_result.assignment.expect("no assignment in response");
    assert_eq!(assignment.uid, modified.uid);
    assert_eq!(assignment.vac, modified.vac);
    assert_ne!(
        assignment.cost, modified.cost,
        "Calculated fields must be overwritten"
    );
    assert_eq!(assignment.start, modified.start);
    assert_eq!(assignment.finish, modified.finish);
    assert_eq!(assignment.work.as_deref(), Some("80.00:00:00"));
    assert_eq!(assignment.actual_work, modified.actual_work);
    assert_eq!(assignment.actual_start, modified.actual_start);
    assert_eq!(assignment.actual_finish, modified.actual_finish);
    assert_eq!(
        assignment.actual_overtime_work.as_deref(),
        Some("100.10:10:00")
    );

    let baselines = assignment.baselines.expect("no baselines in response");
    let modified_baselines = modified.baselines.unwrap();
    assert_eq!(baselines.len(), 1);
    assert_eq!(baselines[0].baseline_number, Some(BaselineType::Baseline1));
    assert_eq!(baselines[0].start, modified_baselines[0].start);

    let timephased = assignment
        .timephased_data
        .expect("no timephasedData in response");
    let modified_timephased = modified.timephased_data.unwrap();
    assert_eq!(timephased.len(), 1);
    assert_eq!(timephased[0].uid, modified.uid);
    assert_eq!(timephased[0].value.as_deref(), Some("PT4H0M0S"));
    assert_eq!(timephased[0].start, modified_timephased[0].start);
    assert_eq!(timephased[0].finish, modified_timephased[0].finish);
    assert_eq!(
        timephased[0].timephased_data_type,
        modified_timephased[0].timephased_data_type
    );
}

#[tokio::test]
async fn delete_assignment_should_remove_assignment() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_assignment").await;

    tasks_api
        .delete_assignment(DeleteAssignmentRequest {
            name: file_name.to_string(),
            assignment_uid: 63,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteAssignment failed");

    let result = tasks_api
        .get_assignments(get_assignments_request(file_name, &folder))
        .await
        .expect("getAssignments failed");

    let items = result
        .assignments
        .expect("no assignments in response")
        .assignment_item
        .unwrap();
    assert!(!items
        .iter()
        .any(|a| a.task_uid == Some(34) && a.resource_uid == Some(1)));
    assert!(!items.iter().any(|a| a.uid == Some(63)));
}
