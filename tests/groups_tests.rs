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
async fn get_resource_groups_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "ProjectWithGroups.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_resource_groups").await;

    let result = tasks_api
        .get_resource_groups(GetResourceGroupsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("getResourceGroups failed");

    let list = result
        .groups
        .expect("no groups in response")
        .list
        .expect("no group list in response");
    assert!(!list.is_empty());
}

#[tokio::test]
async fn get_resource_group_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "ProjectWithGroups.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_resource_group").await;

    let list_result = tasks_api
        .get_resource_groups(GetResourceGroupsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("getResourceGroups failed");

    let group_uid = list_result
        .groups
        .expect("no groups in response")
        .list
        .expect("no group list in response")
        .into_iter()
        .next()
        .expect("no group found")
        .uid
        .expect("no group uid");

    let result = tasks_api
        .get_resource_group(GetResourceGroupRequest {
            name: file_name.to_string(),
            group_uid,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getResourceGroup failed");

    let group = result.group.expect("no group in response");
    assert_eq!(group.uid, Some(group_uid));
    assert!(group.name.is_some());
}

#[tokio::test]
async fn get_grouped_resources_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "ProjectWithGroups.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_grouped_resources").await;

    let list_result = tasks_api
        .get_resource_groups(GetResourceGroupsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("getResourceGroups failed");

    let list = list_result
        .groups
        .expect("no groups in response")
        .list
        .expect("no group list in response");
    assert!(list.len() > 1);

    let group_uid = list[1].uid.expect("no group uid");

    let result = tasks_api
        .get_grouped_resources(GetGroupedResourcesRequest {
            name: file_name.to_string(),
            group_uid,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getGroupedResources failed");

    let buckets = result.buckets.expect("no buckets in response");
    assert!(!buckets.is_empty());
    for bucket in &buckets {
        assert!(bucket.key.is_some());
        assert!(bucket.resources.is_some());
    }
}

#[tokio::test]
async fn get_task_groups_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "ProjectWithGroups.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_groups").await;

    let result = tasks_api
        .get_task_groups(GetTaskGroupsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("getTaskGroups failed");

    let list = result
        .groups
        .expect("no groups in response")
        .list
        .expect("no group list in response");
    assert!(list.len() > 1);
}

#[tokio::test]
async fn get_task_group_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "ProjectWithGroups.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_group").await;

    let list_result = tasks_api
        .get_task_groups(GetTaskGroupsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("getTaskGroups failed");

    let list = list_result
        .groups
        .expect("no groups in response")
        .list
        .expect("no group list in response");
    assert!(list.len() > 1);

    let group_uid = list
        .into_iter()
        .next()
        .expect("no group found")
        .uid
        .expect("no group uid");

    let result = tasks_api
        .get_task_group(GetTaskGroupRequest {
            name: file_name.to_string(),
            group_uid,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getTaskGroup failed");

    let group = result.group.expect("no group in response");
    assert_eq!(group.uid, Some(group_uid));
    assert_eq!(group.name.as_deref(), Some("Percent complete"));
    assert!(!group
        .group_criteria
        .expect("no groupCriteria in response")
        .is_empty());
}

#[tokio::test]
async fn get_grouped_tasks_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "ProjectWithGroups.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_grouped_tasks").await;

    let list_result = tasks_api
        .get_task_groups(GetTaskGroupsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("getTaskGroups failed");

    let list = list_result
        .groups
        .expect("no groups in response")
        .list
        .expect("no group list in response");
    assert!(list.len() > 1);

    let group_uid = list
        .into_iter()
        .next()
        .expect("no group found")
        .uid
        .expect("no group uid");

    let result = tasks_api
        .get_grouped_tasks(GetGroupedTasksRequest {
            name: file_name.to_string(),
            group_uid,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getGroupedTasks failed");

    let buckets = result.buckets.expect("no buckets in response");
    assert!(!buckets.is_empty());
    for bucket in &buckets {
        assert!(bucket.key.is_some());
        assert!(bucket.tasks.is_some());
    }
}
