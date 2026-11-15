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

fn get_resources_request(name: &str, folder: &str) -> GetResourcesRequest {
    GetResourcesRequest {
        name: name.to_string(),
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_resources_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_resources").await;

    let result = tasks_api
        .get_resources(get_resources_request(file_name, &folder))
        .await
        .expect("getResources failed");

    let items = result
        .resources
        .expect("no resources in response")
        .resource_item
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[1].name.as_deref(), Some("Project manager"));
    assert_eq!(items[1].uid, Some(1));
    assert_eq!(items[1].id, Some(1));
}

#[tokio::test]
async fn post_resource_should_create_resource() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_resource").await;

    let get_result = tasks_api
        .get_resources(get_resources_request(file_name, &folder))
        .await
        .expect("getResources failed");
    assert_eq!(get_result.code, Some(200));

    let count = get_result
        .resources
        .expect("no resources in response")
        .resource_item
        .unwrap()
        .len();

    let post_result = tasks_api
        .post_resource(PostResourceRequest {
            name: file_name.to_string(),
            resource_name: Some("new resource".to_string()),
            before_resource_id: None,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postResource failed");
    assert_eq!(post_result.code, Some(201));

    let added_resource_uid = post_result
        .resource_item
        .expect("no resourceItem in response")
        .uid;

    let get_result = tasks_api
        .get_resources(get_resources_request(file_name, &folder))
        .await
        .expect("getResources failed");

    let items = get_result
        .resources
        .expect("no resources in response")
        .resource_item
        .unwrap();
    assert_eq!(items.len(), count + 1);

    let added_resource = items
        .iter()
        .find(|resource| resource.uid == added_resource_uid)
        .expect("added resource not found");
    assert_eq!(added_resource.name.as_deref(), Some("new resource"));
}

#[tokio::test]
async fn put_resource_should_modify_resource() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "sample.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_resource").await;

    let get_result = tasks_api
        .get_resource(GetResourceRequest {
            name: file_name.to_string(),
            resource_uid: 1,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("getResource failed");
    assert_eq!(get_result.code, Some(200));

    let mut resource = get_result.resource.expect("no resource in response");
    resource.name = Some("Modified Resource1".to_string());
    resource.cost = Some(200.0);
    resource.start = Some(common::dt(2000, 10, 10, 0, 0, 0));
    resource.work = Some("4.04:10:00".to_string());
    resource.finish = Some(common::dt(2000, 10, 10, 0, 0, 0));
    resource.overtime_work = Some("4.04:00:00".to_string());
    resource.standard_rate = Some(101.0);
    resource.baselines = Some(vec![Baseline {
        baseline_number: Some(BaselineType::Baseline1),
        cost: Some(44.0),
        ..Default::default()
    }]);

    let put_result = tasks_api
        .put_resource(PutResourceRequest {
            name: file_name.to_string(),
            resource_uid: 1,
            resource: resource.clone(),
            mode: Some(CalculationMode::None),
            recalculate: Some(false),
            storage: None,
            folder: Some(folder),
            file_name: None,
        })
        .await
        .expect("putResource failed");
    assert_eq!(put_result.code, Some(200));

    let returned_resource = put_result.resource.expect("no resource in response");
    let baselines = returned_resource
        .baselines
        .as_ref()
        .expect("no baselines in response");
    assert_eq!(baselines.len(), 1);
    assert_eq!(baselines[0].baseline_number, Some(BaselineType::Baseline1));
    assert_eq!(baselines[0].cost, Some(44.0));
    assert_eq!(returned_resource.standard_rate, resource.standard_rate);
    assert_ne!(
        returned_resource.start.map(|d| d.date()),
        resource.start.map(|d| d.date())
    );
    assert_eq!(returned_resource.work, resource.work);
    assert_ne!(
        returned_resource.finish.map(|d| d.date()),
        resource.finish.map(|d| d.date())
    );
    assert_eq!(returned_resource.overtime_work, resource.overtime_work);
    assert_eq!(returned_resource.cost, resource.cost);
}

#[tokio::test]
async fn delete_resource_should_remove_resource() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Plan_with_resource.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_resource").await;

    let get_result = tasks_api
        .get_resources(get_resources_request(file_name, &folder))
        .await
        .expect("getResources failed");
    let count_before_delete = get_result
        .resources
        .expect("no resources in response")
        .resource_item
        .unwrap()
        .len();

    tasks_api
        .delete_resource(DeleteResourceRequest {
            name: file_name.to_string(),
            resource_uid: 1,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteResource failed");

    let get_result = tasks_api
        .get_resources(get_resources_request(file_name, &folder))
        .await
        .expect("getResources failed");

    let count_after_delete = get_result
        .resources
        .expect("no resources in response")
        .resource_item
        .unwrap()
        .len();
    assert!(count_after_delete < count_before_delete);
}
