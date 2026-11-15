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

fn get_document_property_request(
    name: &str,
    folder: &str,
    property_name: &str,
) -> GetDocumentPropertyRequest {
    GetDocumentPropertyRequest {
        name: name.to_string(),
        property_name: property_name.to_string(),
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_document_properties_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_document_properties").await;

    let result = tasks_api
        .get_document_properties(GetDocumentPropertiesRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getDocumentProperties failed");

    let list = result
        .properties
        .expect("no properties in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 63);
    assert_eq!(list[0].name.as_deref(), Some("Title"));
    assert_eq!(list[0].value.as_deref(), Some("Home Move"));
}

#[tokio::test]
async fn get_document_property_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_document_property").await;

    let result = tasks_api
        .get_document_property(get_document_property_request(file_name, &folder, "Title"))
        .await
        .expect("getDocumentProperty failed");

    let property = result.property.expect("no property in response");
    assert_eq!(property.name.as_deref(), Some("Title"));
    assert_eq!(property.value.as_deref(), Some("Home Move"));
}

#[tokio::test]
async fn put_document_property_should_modify_property() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_document_property").await;

    tasks_api
        .put_document_property(PutDocumentPropertyRequest {
            name: file_name.to_string(),
            property_name: "Title".to_string(),
            property: DocumentProperty {
                name: Some("Title".to_string()),
                value: Some("New title value".to_string()),
                ..Default::default()
            },
            filename: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putDocumentProperty failed");

    let result = tasks_api
        .get_document_property(get_document_property_request(file_name, &folder, "Title"))
        .await
        .expect("getDocumentProperty failed");

    assert_eq!(
        result
            .property
            .expect("no property in response")
            .value
            .as_deref(),
        Some("New title value")
    );
}

#[tokio::test]
async fn put_document_property_should_ignore_nonexistent_property() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "put_document_property_nonexistent").await;

    tasks_api
        .put_document_property(PutDocumentPropertyRequest {
            name: file_name.to_string(),
            property_name: "new property".to_string(),
            property: DocumentProperty {
                name: Some("new property".to_string()),
                value: Some("new property value".to_string()),
                ..Default::default()
            },
            filename: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putDocumentProperty failed");

    let result = tasks_api
        .get_document_property(get_document_property_request(
            file_name,
            &folder,
            "new property",
        ))
        .await
        .expect("getDocumentProperty failed");

    assert!(result.property.is_none());
}

#[tokio::test]
async fn post_document_property_should_modify_property() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_document_property").await;

    tasks_api
        .post_document_property(PostDocumentPropertyRequest {
            name: file_name.to_string(),
            property_name: "Title".to_string(),
            property: DocumentProperty {
                name: Some("Title".to_string()),
                value: Some("New title value".to_string()),
                ..Default::default()
            },
            filename: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postDocumentProperty failed");

    let result = tasks_api
        .get_document_property(get_document_property_request(file_name, &folder, "Title"))
        .await
        .expect("getDocumentProperty failed");

    assert_eq!(
        result
            .property
            .expect("no property in response")
            .value
            .as_deref(),
        Some("New title value")
    );
}

#[tokio::test]
async fn post_document_property_should_ignore_nonexistent_property() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "post_document_property_nonexistent").await;

    tasks_api
        .post_document_property(PostDocumentPropertyRequest {
            name: file_name.to_string(),
            property_name: "new property".to_string(),
            property: DocumentProperty {
                name: Some("new property".to_string()),
                value: Some("new property value".to_string()),
                ..Default::default()
            },
            filename: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postDocumentProperty failed");

    let result = tasks_api
        .get_document_property(get_document_property_request(
            file_name,
            &folder,
            "new property",
        ))
        .await
        .expect("getDocumentProperty failed");

    assert!(result.property.is_none());
}
