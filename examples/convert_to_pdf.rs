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

//! Uploads a local project document to the cloud storage and saves a PDF
//! report of it.
//!
//! The credentials are read from the environment, run the example from the
//! crate root so that the sample document from testData is found:
//!
//! ```sh
//! ASPOSE_TASKS_APP_SID=my_client_id ASPOSE_TASKS_APP_KEY=my_client_secret \
//!   cargo run --example convert_to_pdf -- testData/Project2016.mpp report.pdf
//! ```

use aspose_tasks_cloud::models::{GetReportPdfRequest, ReportType, UploadFileRequest};
use aspose_tasks_cloud::TasksApi;

/// The cloud folder the document is uploaded to.
const REMOTE_FOLDER: &str = "Temp/Examples";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get your ClientId and ClientSecret at https://dashboard.aspose.cloud.
    let api = TasksApi::from_credentials(
        std::env::var("ASPOSE_TASKS_APP_SID")?,
        std::env::var("ASPOSE_TASKS_APP_KEY")?,
    );

    let local_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "testData/Project2016.mpp".to_string());
    let local_file_name = std::path::Path::new(&local_path)
        .file_name()
        .ok_or("the first argument must be a path to a project document")?
        .to_string_lossy()
        .to_string();
    let out_path = std::env::args().nth(2).unwrap_or_else(|| {
        let stem = std::path::Path::new(&local_file_name)
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "report".to_string());
        format!("{}.pdf", stem)
    });

    api.upload_file(UploadFileRequest {
        path: format!("{}/{}", REMOTE_FOLDER, local_file_name),
        file: std::fs::read(&local_path)?,
        storage_name: None,
    })
    .await?;

    let pdf = api
        .get_report_pdf(GetReportPdfRequest {
            name: local_file_name,
            type_: ReportType::Milestones,
            folder: Some(REMOTE_FOLDER.to_string()),
            storage: None,
        })
        .await?;

    std::fs::write(&out_path, pdf)?;
    println!("the report is saved to {}", out_path);

    Ok(())
}
