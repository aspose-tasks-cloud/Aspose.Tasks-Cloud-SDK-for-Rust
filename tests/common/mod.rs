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

//! Shared helpers of the integration tests. The tests run against the live
//! Aspose.Tasks Cloud API and require a testConfig.json file in the crate root:
//!
//! ```json
//! {
//!   "AppSid": "MY_CLIENT_ID",
//!   "AppKey": "MY_CLIENT_SECRET",
//!   "BaseUrl": "https://api.aspose.cloud",
//!   "AuthUrl": ""
//! }
//! ```

#![allow(dead_code)]

use aspose_tasks_cloud::models::{FilesUploadResult, UploadFileRequest};
use aspose_tasks_cloud::{Configuration, Error, TasksApi};
use serde::Deserialize;

pub const REMOTE_BASE_FOLDER: &str = "Temp/SdkTests/rust/";
pub const REMOTE_BASE_TEST_DATA_FOLDER: &str = "Temp/SdkTests/rust/TestData/";
pub const REMOTE_BASE_TEST_OUT_FOLDER: &str = "Temp/SdkTests/rust/TestOut/";

#[derive(Deserialize)]
struct TestConfig {
    #[serde(rename = "AppSid")]
    app_sid: String,
    #[serde(rename = "AppKey")]
    app_key: String,
    #[serde(rename = "BaseUrl", default)]
    base_url: Option<String>,
    #[serde(rename = "AuthUrl", default)]
    auth_url: Option<String>,
}

/// Initializes the TasksApi from the testConfig.json file located either
/// in the crate root or in its parent directory.
pub fn initialize_tasks_api() -> TasksApi {
    let candidates = [
        concat!(env!("CARGO_MANIFEST_DIR"), "/testConfig.json"),
        concat!(env!("CARGO_MANIFEST_DIR"), "/../testConfig.json"),
    ];
    let text = candidates
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_else(|| panic!("cannot read {:?}, see tests/common/mod.rs", candidates));
    let config: TestConfig = serde_json::from_str(&text).expect("invalid testConfig.json");

    // The test service can be very slow (minutes per call) but also occasionally
    // hangs on a request forever, so a timeout keeps the run from blocking.
    let mut configuration = Configuration::new(config.app_sid, config.app_key)
        .with_timeout(std::time::Duration::from_secs(600));
    if let Some(base_url) = config.base_url.filter(|url| !url.is_empty()) {
        configuration = configuration.with_base_url(base_url);
    }
    if let Some(auth_url) = config.auth_url.filter(|url| !url.is_empty()) {
        configuration = configuration.with_auth_url(auth_url);
    }

    TasksApi::new(configuration)
}

/// Returns the absolute path of a file in the local testData folder.
pub fn local_test_data_path(file_name: &str) -> String {
    format!("{}/testData/{}", env!("CARGO_MANIFEST_DIR"), file_name)
}

/// Uploads a file from the local testData folder to the storage.
pub async fn upload_file_to_storage(
    api: &TasksApi,
    remote_path: &str,
    file_name: &str,
) -> Result<FilesUploadResult, Error> {
    let file = std::fs::read(local_test_data_path(file_name))
        .unwrap_or_else(|_| panic!("cannot read local test file {}", file_name));

    api.upload_file(UploadFileRequest {
        path: remote_path.to_string(),
        file,
        storage_name: None,
    })
    .await
}

/// Uploads a file from the local testData folder to a test-specific remote folder
/// (keeping the same file name) and returns the remote folder to pass to requests.
///
/// Cargo runs tests in parallel, so every test works in its own remote folder
/// to keep tests that modify the uploaded project isolated from each other.
pub async fn upload_test_file(api: &TasksApi, file_name: &str, test_name: &str) -> String {
    let remote_folder = format!("{}{}", REMOTE_BASE_TEST_DATA_FOLDER, test_name);
    let remote_full_path = format!("{}/{}", remote_folder, file_name);
    let result = upload_file_to_storage(api, &remote_full_path, file_name).await;
    let uploaded = result.expect("file upload failed");
    assert_eq!(
        uploaded.uploaded.as_ref().map(|list| list.len()),
        Some(1),
        "file upload failed: {}",
        file_name
    );
    remote_folder
}

/// Asserts that the result is an api error with the given status code.
pub fn assert_api_error_code<T: std::fmt::Debug>(result: Result<T, Error>, code: u16) {
    match result {
        Err(Error::Api(e)) => assert_eq!(e.code, code),
        other => panic!("expected api error {}, got {:?}", code, other),
    }
}

/// Builds a NaiveDateTime from date and time parts (a shorthand for assertions).
pub fn dt(year: i32, month: u32, day: u32, hour: u32, min: u32, sec: u32) -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(year, month, day)
        .unwrap()
        .and_hms_opt(hour, min, sec)
        .unwrap()
}

/// Splits response bytes into text lines.
pub fn bytes_to_lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .replace("\r\n", "\n")
        .split('\n')
        .map(|line| line.to_string())
        .collect()
}
