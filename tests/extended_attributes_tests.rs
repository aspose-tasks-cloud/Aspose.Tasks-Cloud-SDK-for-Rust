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

fn get_extended_attribute_by_index_request(
    name: &str,
    folder: &str,
    index: i32,
) -> GetExtendedAttributeByIndexRequest {
    GetExtendedAttributeByIndexRequest {
        name: name.to_string(),
        index,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_extended_attributes_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_extended_attributes").await;

    let result = tasks_api
        .get_extended_attributes(GetExtendedAttributesRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getExtendedAttributes failed");

    let list = result
        .extended_attributes
        .expect("no extendedAttributes in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 2);
}

#[tokio::test]
async fn get_extended_attribute_by_index_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "get_extended_attribute_by_index").await;

    let result = tasks_api
        .get_extended_attribute_by_index(get_extended_attribute_by_index_request(
            file_name, &folder, 1,
        ))
        .await
        .expect("getExtendedAttributeByIndex failed");

    let attribute = result
        .extended_attribute
        .expect("no extendedAttribute in response");
    assert_eq!(attribute.field_name.as_deref(), Some("Text1"));
    assert_eq!(attribute.calculation_type, Some(CalculationType::Lookup));

    let value_list = attribute.value_list.expect("no valueList in response");
    assert_eq!(value_list.len(), 1);
    assert_eq!(value_list[0].description.as_deref(), Some("descr"));
    assert_eq!(value_list[0].id, Some(1));
}

#[tokio::test]
async fn put_extended_attribute_should_add_new_attribute() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "put_extended_attribute_add").await;

    let new_extended_attribute = ExtendedAttributeDefinition {
        calculation_type: Some(CalculationType::Lookup),
        cf_type: Some(CustomFieldType::Text),
        field_name: Some("Text3".to_string()),
        element_type: Some(ElementType::Task),
        alias: Some("New Field".to_string()),
        value_list: Some(vec![
            Value {
                description: Some("descr1".to_string()),
                val: Some("Internal".to_string()),
                id: Some(111),
                ..Default::default()
            },
            Value {
                description: Some("descr2".to_string()),
                val: Some("External".to_string()),
                id: Some(112),
                ..Default::default()
            },
        ]),
        ..Default::default()
    };

    let put_result = tasks_api
        .put_extended_attribute(PutExtendedAttributeRequest {
            name: file_name.to_string(),
            extended_attribute: new_extended_attribute,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putExtendedAttribute failed");

    let attribute = put_result
        .extended_attribute
        .expect("no extendedAttribute in response");
    assert_eq!(attribute.field_name.as_deref(), Some("Text3"));
    assert_eq!(attribute.alias.as_deref(), Some("New Field"));
    assert_eq!(attribute.field_id.as_deref(), Some("188743737"));

    let added_attribute_index = attribute.index.expect("no index in response");

    let get_result = tasks_api
        .get_extended_attribute_by_index(get_extended_attribute_by_index_request(
            file_name,
            &folder,
            added_attribute_index,
        ))
        .await
        .expect("getExtendedAttributeByIndex failed");

    let attribute = get_result
        .extended_attribute
        .expect("no extendedAttribute in response");
    assert_eq!(attribute.field_id.as_deref(), Some("188743737"));
    assert_eq!(attribute.field_name.as_deref(), Some("Text3"));
    assert_eq!(attribute.cf_type, Some(CustomFieldType::Text));
    assert_eq!(attribute.alias.as_deref(), Some("New Field"));

    let value_list = attribute.value_list.expect("no valueList in response");
    assert_eq!(value_list.len(), 2);
    assert_eq!(value_list[0].id, Some(111));
    assert_eq!(value_list[0].val.as_deref(), Some("Internal"));
    assert_eq!(value_list[0].description.as_deref(), Some("descr1"));
    assert_eq!(value_list[1].id, Some(112));
    assert_eq!(value_list[1].val.as_deref(), Some("External"));
    assert_eq!(value_list[1].description.as_deref(), Some("descr2"));
}

#[tokio::test]
async fn put_extended_attribute_should_edit_attribute() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "put_extended_attribute_edit").await;

    let get_result = tasks_api
        .get_extended_attribute_by_index(get_extended_attribute_by_index_request(
            file_name, &folder, 1,
        ))
        .await
        .expect("getExtendedAttributeByIndex failed");

    let mut attribute_to_edit = get_result
        .extended_attribute
        .expect("no extendedAttribute in response");
    attribute_to_edit.calculation_type = Some(CalculationType::None);
    attribute_to_edit.value_list = Some(Vec::new());
    attribute_to_edit.cf_type = Some(CustomFieldType::Text);
    attribute_to_edit.field_name = Some("Text1".to_string());
    attribute_to_edit.element_type = Some(ElementType::Task);
    attribute_to_edit.alias = Some("Edited field".to_string());

    let put_result = tasks_api
        .put_extended_attribute(PutExtendedAttributeRequest {
            name: file_name.to_string(),
            extended_attribute: attribute_to_edit,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putExtendedAttribute failed");

    let attribute = put_result
        .extended_attribute
        .expect("no extendedAttribute in response");
    assert_eq!(attribute.field_name.as_deref(), Some("Text1"));
    assert_eq!(attribute.alias.as_deref(), Some("Edited field"));
    assert_eq!(attribute.field_id.as_deref(), Some("188743731"));

    let edited_attribute_index = attribute.index.expect("no index in response");

    let get_result = tasks_api
        .get_extended_attribute_by_index(get_extended_attribute_by_index_request(
            file_name,
            &folder,
            edited_attribute_index,
        ))
        .await
        .expect("getExtendedAttributeByIndex failed");

    let attribute = get_result
        .extended_attribute
        .expect("no extendedAttribute in response");
    assert_eq!(attribute.field_id.as_deref(), Some("188743731"));
    assert_eq!(attribute.field_name.as_deref(), Some("Text1"));
    assert_eq!(attribute.cf_type, Some(CustomFieldType::Text));
    assert_eq!(attribute.alias.as_deref(), Some("Edited field"));
    assert_eq!(attribute.value_list.map(|list| list.len()), Some(0));
}

#[tokio::test]
async fn delete_extended_attribute_by_index_should_remove_attribute() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "delete_extended_attribute_by_index").await;

    tasks_api
        .delete_extended_attribute_by_index(DeleteExtendedAttributeByIndexRequest {
            name: file_name.to_string(),
            index: 1,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteExtendedAttributeByIndex failed");

    let result = tasks_api
        .get_extended_attributes(GetExtendedAttributesRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getExtendedAttributes failed");

    let list = result
        .extended_attributes
        .expect("no extendedAttributes in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 1);
}
