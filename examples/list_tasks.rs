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

//! Prints the tasks of a Microsoft Project document stored in your default
//! Aspose Cloud storage.
//!
//! The credentials are read from the environment, run the example from the
//! crate root:
//!
//! ```sh
//! ASPOSE_TASKS_APP_SID=my_client_id ASPOSE_TASKS_APP_KEY=my_client_secret \
//!   cargo run --example list_tasks -- Project2016.mpp
//! ```

use aspose_tasks_cloud::models::GetTasksRequest;
use aspose_tasks_cloud::TasksApi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get your ClientId and ClientSecret at https://dashboard.aspose.cloud.
    let api = TasksApi::from_credentials(
        std::env::var("ASPOSE_TASKS_APP_SID")?,
        std::env::var("ASPOSE_TASKS_APP_KEY")?,
    );

    // The document has to live in your storage already, for instance after the
    // upload shown in the convert_to_pdf example.
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Project2016.mpp".to_string());

    let response = api
        .get_tasks(GetTasksRequest {
            name: name.clone(),
            folder: None,
            storage: None,
        })
        .await?;

    let tasks = response
        .tasks
        .and_then(|items| items.task_item)
        .unwrap_or_default();

    println!("Tasks of {}", name);
    for task in tasks {
        println!(
            "uid {:>5}  {:<38}  {}",
            task.uid.unwrap_or_default(),
            task.name.unwrap_or_default(),
            task.duration.unwrap_or_else(|| "-".to_string())
        );
    }

    Ok(())
}
