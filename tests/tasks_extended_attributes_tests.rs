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

//! Every test adds an extended attribute definition to the project, assigns
//! a value of the corresponding type to task 27 via putTask and verifies that
//! the value is returned back by getTask.

mod common;

use aspose_tasks_cloud::models::*;
use aspose_tasks_cloud::TasksApi;

const FILE_NAME: &str = "NewProductDev.mpp";
const TASK_UID: i32 = 27;

fn get_task_request(folder: &str) -> GetTaskRequest {
    GetTaskRequest {
        name: FILE_NAME.to_string(),
        task_uid: TASK_UID,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

/// Adds the extended attribute definition to the project, assigns the given
/// extended attribute value to the task and returns the value read back.
/// When `attribute.field_id` is None, the field id of the created definition is used.
async fn round_trip_extended_attribute(
    tasks_api: &TasksApi,
    folder: &str,
    definition: ExtendedAttributeDefinition,
    mut attribute: ExtendedAttribute,
) -> ExtendedAttribute {
    let put_result = tasks_api
        .put_extended_attribute(PutExtendedAttributeRequest {
            name: FILE_NAME.to_string(),
            extended_attribute: definition,
            file_name: None,
            storage: None,
            folder: Some(folder.to_string()),
        })
        .await
        .expect("putExtendedAttribute failed");

    if attribute.field_id.is_none() {
        attribute.field_id = put_result
            .extended_attribute
            .expect("no extendedAttribute in response")
            .field_id;
    }

    let get_task_result = tasks_api
        .get_task(get_task_request(folder))
        .await
        .expect("getTask failed");
    let mut task = get_task_result.task.expect("no task in response");
    task.extended_attributes
        .get_or_insert_with(Vec::new)
        .push(attribute);

    tasks_api
        .put_task(PutTaskRequest {
            name: FILE_NAME.to_string(),
            task_uid: TASK_UID,
            task,
            mode: None,
            recalculate: None,
            storage: None,
            folder: Some(folder.to_string()),
            file_name: None,
        })
        .await
        .expect("putTask failed");

    let get_task_result = tasks_api
        .get_task(get_task_request(folder))
        .await
        .expect("getTask failed");
    let attributes = get_task_result
        .task
        .expect("no task in response")
        .extended_attributes
        .expect("no extendedAttributes in response");
    assert_eq!(attributes.len(), 1);
    attributes.into_iter().next().unwrap()
}

fn definition(
    calculation_type: CalculationType,
    cf_type: CustomFieldType,
    field_name: &str,
    alias: &str,
) -> ExtendedAttributeDefinition {
    ExtendedAttributeDefinition {
        calculation_type: Some(calculation_type),
        cf_type: Some(cf_type),
        field_name: Some(field_name.to_string()),
        element_type: Some(ElementType::Task),
        alias: Some(alias.to_string()),
        ..Default::default()
    }
}

#[tokio::test]
async fn put_task_should_set_lookup_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder =
        common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_lookup_value").await;

    let mut lookup_definition = definition(
        CalculationType::Lookup,
        CustomFieldType::Text,
        "Text3",
        "New Field",
    );
    lookup_definition.value_list = Some(vec![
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
    ]);

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        lookup_definition,
        ExtendedAttribute {
            lookup_value_id: Some(112),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743737"));
    assert_eq!(attribute.lookup_value_id, Some(112));
}

#[tokio::test]
async fn put_task_should_set_date_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder = common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_date_value").await;

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        definition(
            CalculationType::None,
            CustomFieldType::Finish,
            "Finish4",
            "Custom Finish Field",
        ),
        ExtendedAttribute {
            date_value: Some(common::dt(2018, 3, 4, 12, 30, 0)),
            field_id: Some("188743742".to_string()),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743742"));
    assert_eq!(
        attribute.date_value,
        Some(common::dt(2018, 3, 4, 12, 30, 0))
    );
}

#[tokio::test]
async fn put_task_should_set_duration_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder =
        common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_duration_value").await;

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        definition(
            CalculationType::None,
            CustomFieldType::Duration,
            "Duration3",
            "Custom Duration Field",
        ),
        ExtendedAttribute {
            duration_value: Some(Duration {
                time_span: Some("04:00:00".to_string()),
                time_unit: Some(TimeUnitType::Minute),
            }),
            field_id: Some("188743785".to_string()),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743785"));
    assert_eq!(
        attribute
            .duration_value
            .expect("no durationValue in response")
            .time_span
            .as_deref(),
        Some("04:00:00")
    );
}

#[tokio::test]
async fn put_task_should_set_flag_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder = common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_flag_value").await;

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        definition(
            CalculationType::None,
            CustomFieldType::Flag,
            "Flag12",
            "Custom Flag Field",
        ),
        ExtendedAttribute {
            flag_value: Some(true),
            field_id: Some("188743973".to_string()),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743973"));
    assert_eq!(attribute.flag_value, Some(true));
}

#[tokio::test]
async fn put_task_should_set_cost_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder = common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_cost_value").await;

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        definition(
            CalculationType::None,
            CustomFieldType::Cost,
            "Cost10",
            "Custom Cost Field",
        ),
        ExtendedAttribute {
            numeric_value: Some(115.99),
            field_id: Some("188743944".to_string()),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743944"));
    assert_eq!(attribute.numeric_value, Some(115.99));
}

#[tokio::test]
async fn put_task_should_set_number_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder =
        common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_number_value").await;

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        definition(
            CalculationType::None,
            CustomFieldType::Number,
            "Number9",
            "Custom Number Field",
        ),
        ExtendedAttribute {
            numeric_value: Some(99.99),
            field_id: Some("188743985".to_string()),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743985"));
    assert_eq!(attribute.numeric_value, Some(99.99));
}

#[tokio::test]
async fn put_task_should_set_text_value() {
    let tasks_api = common::initialize_tasks_api();
    let folder = common::upload_test_file(&tasks_api, FILE_NAME, "task_ext_attr_text_value").await;

    let attribute = round_trip_extended_attribute(
        &tasks_api,
        &folder,
        definition(
            CalculationType::None,
            CustomFieldType::Text,
            "Text1",
            "Custom Text Field",
        ),
        ExtendedAttribute {
            text_value: Some("Test value".to_string()),
            field_id: Some("188743731".to_string()),
            ..Default::default()
        },
    )
    .await;

    assert_eq!(attribute.field_id.as_deref(), Some("188743731"));
    assert_eq!(attribute.text_value.as_deref(), Some("Test value"));
}
