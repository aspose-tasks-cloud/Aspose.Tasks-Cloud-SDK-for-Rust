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
async fn get_primavera_task_properties_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "p6_multiproject.xml";
    let folder =
        common::upload_test_file(&tasks_api, file_name, "get_primavera_task_properties").await;

    let result = tasks_api
        .get_primavera_task_properties(GetPrimaveraTaskPropertiesRequest {
            name: file_name.to_string(),
            task_uid: 1,
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getPrimaveraTaskProperties failed");

    let properties = result
        .primavera_properties
        .expect("no primaveraProperties in response");
    assert_eq!(properties.sequence_number, Some(0));
    assert_eq!(properties.activity_id.as_deref(), Some("A1040"));
    assert_eq!(
        properties.remaining_early_start,
        Some(common::dt(2000, 10, 12, 8, 0, 0))
    );
    assert_eq!(
        properties.remaining_early_finish,
        Some(common::dt(2000, 10, 12, 17, 0, 0))
    );
    assert_eq!(
        properties.remaining_late_start,
        Some(common::dt(2000, 10, 12, 8, 0, 0))
    );
    assert_eq!(
        properties.remaining_late_finish,
        Some(common::dt(2000, 10, 12, 17, 0, 0))
    );
    assert_eq!(properties.raw_duration_type.as_deref(), Some("Fixed Units"));
    assert_eq!(
        properties.raw_activity_type.as_deref(),
        Some("Task Dependent")
    );
    assert_eq!(
        properties.raw_complete_percent_type.as_deref(),
        Some("Units")
    );
    assert_eq!(properties.raw_status.as_deref(), Some("Not Started"));
    assert_eq!(
        properties.duration_type,
        Some(PrimaveraDurationType::FixedUnits)
    );
    assert_eq!(
        properties.activity_type,
        Some(PrimaveraActivityType::TaskDependent)
    );
    assert_eq!(
        properties.percent_complete_type,
        Some(PrimaveraPercentCompleteType::Units)
    );
}
