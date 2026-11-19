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

//! Aspose.Tasks Cloud SDK for Rust.
//!
//! This crate lets you manipulate Microsoft Project and Oracle Primavera files
//! in the cloud via the [Aspose.Tasks Cloud API](https://products.aspose.cloud/tasks).
//!
//! # Example
//!
//! ```no_run
//! use aspose_tasks_cloud::models::GetTasksRequest;
//! use aspose_tasks_cloud::TasksApi;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let api = TasksApi::from_credentials("AppSid", "AppKey");
//!     let response = api
//!         .get_tasks(GetTasksRequest {
//!             name: "project.mpp".to_string(),
//!             folder: None,
//!             storage: None,
//!         })
//!         .await?;
//!     let tasks = response
//!         .tasks
//!         .and_then(|items| items.task_item)
//!         .unwrap_or_default();
//!     for task in tasks {
//!         println!("{:>5} {}", task.uid.unwrap_or_default(), task.name.unwrap_or_default());
//!     }
//!     Ok(())
//! }
//! ```

pub mod api;
pub mod models;

mod internal;

pub use crate::api::TasksApi;
pub use crate::internal::configuration::Configuration;
pub use crate::internal::error::{ApiError, Error};
