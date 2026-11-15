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
async fn get_report_pdf_should_return_pdf_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_report_pdf").await;

    let result = tasks_api
        .get_report_pdf(GetReportPdfRequest {
            name: file_name.to_string(),
            type_: ReportType::Milestones,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getReportPdf failed");

    assert!(!result.is_empty());
    let lines = common::bytes_to_lines(&result);
    assert_eq!(lines[0], "%PDF-1.5");
}

#[tokio::test]
async fn get_critical_path_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_critical_path").await;

    let result = tasks_api
        .get_critical_path(GetCriticalPathRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getCriticalPath failed");

    let task_items = result
        .tasks
        .expect("no tasks in response")
        .task_item
        .unwrap();
    assert_eq!(task_items.len(), 76);
}

#[tokio::test]
async fn get_risk_analysis_report_should_return_pdf_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_risk_analysis_report").await;

    let result = tasks_api
        .get_risk_analysis_report(GetRiskAnalysisReportRequest {
            name: file_name.to_string(),
            task_uid: 1,
            distribution_type: Some(ProbabilityDistributionType::Normal),
            optimistic: Some(80),
            pessimistic: Some(130),
            confidence_level: Some(ConfidenceLevel::CL85),
            iterations: Some(200),
            storage: None,
            folder: Some(folder),
            file_name: None,
        })
        .await
        .expect("getRiskAnalysisReport failed");

    assert!(!result.is_empty());
    let lines = common::bytes_to_lines(&result);
    assert_eq!(lines[0], "%PDF-1.5");
}
