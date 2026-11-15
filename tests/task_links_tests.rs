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

fn get_task_links_request(name: &str, folder: &str) -> GetTaskLinksRequest {
    GetTaskLinksRequest {
        name: name.to_string(),
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_task_links_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_task_links").await;

    let result = tasks_api
        .get_task_links(get_task_links_request(file_name, &folder))
        .await
        .expect("getTaskLinks failed");

    assert_eq!(
        result.task_links.expect("no taskLinks in response").len(),
        24
    );
}

#[tokio::test]
async fn post_task_link_should_create_link() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_task_link").await;

    tasks_api
        .post_task_link(PostTaskLinkRequest {
            name: file_name.to_string(),
            task_link: TaskLink {
                predecessor_uid: Some(28),
                successor_uid: Some(30),
                link_type: Some(TaskLinkType::StartToStart),
                lag: Some(9600),
                lag_format: Some(TimeUnitType::Day),
                ..Default::default()
            },
            file_name: None,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("postTaskLink failed");
}

#[tokio::test]
async fn put_task_link_should_modify_link() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_task_link").await;

    let get_result = tasks_api
        .get_task_links(get_task_links_request(file_name, &folder))
        .await
        .expect("getTaskLinks failed");

    let mut task_link_to_edit = get_result
        .task_links
        .expect("no taskLinks in response")
        .into_iter()
        .next()
        .expect("no task link found");

    // Modification of PredecessorUid and SuccessorUid fields is not supported.
    task_link_to_edit.link_type = Some(TaskLinkType::StartToFinish);
    task_link_to_edit.lag = Some(9600);
    task_link_to_edit.lag_format = Some(TimeUnitType::Day);

    tasks_api
        .put_task_link(PutTaskLinkRequest {
            name: file_name.to_string(),
            index: 1,
            task_link: task_link_to_edit,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putTaskLink failed");

    let get_result = tasks_api
        .get_task_links(get_task_links_request(file_name, &folder))
        .await
        .expect("getTaskLinks failed");

    let task_links = get_result.task_links.expect("no taskLinks in response");
    assert_eq!(task_links[0].link_type, Some(TaskLinkType::StartToFinish));
    assert_eq!(task_links[0].lag, Some(9600));
    assert_eq!(task_links[0].lag_format, Some(TimeUnitType::Day));
    assert_eq!(
        task_links[0].link_lag_time_span.as_deref(),
        Some("16:00:00")
    );
}

#[tokio::test]
async fn delete_task_link_should_remove_link() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_task_link").await;

    tasks_api
        .delete_task_link(DeleteTaskLinkRequest {
            name: file_name.to_string(),
            index: 1,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteTaskLink failed");

    let get_result = tasks_api
        .get_task_links(get_task_links_request(file_name, &folder))
        .await
        .expect("getTaskLinks failed");

    assert_eq!(
        get_result
            .task_links
            .expect("no taskLinks in response")
            .len(),
        23
    );
}
