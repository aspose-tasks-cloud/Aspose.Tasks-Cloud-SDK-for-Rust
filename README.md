![](https://img.shields.io/badge/api-v3.0-lightgrey) [![GitHub license](https://img.shields.io/github/license/aspose-tasks-cloud/aspose-tasks-cloud-rust)](LICENSE)

# Manipulate MS Project Files in Rust via Cloud REST API

Aspose.Tasks for Cloud offers the ability to manipulate and convert Microsoft Project MPT, MPP, MPX & Oracle Primavera XER, XML, and PrimaveraP6XML files in Rust. Aspose.Tasks Cloud SDK for Rust wraps the REST API to make it easier for the developers to integrate MS Project Task Management features in their own cloud-based Rust applications on Linux, MacOS or Windows.

Feel free to explore the [Developer's Guide](https://docs.aspose.cloud/display/taskscloud/Developer+Guide) & [API Reference](https://apireference.aspose.cloud/tasks/) to know all about Aspose.Tasks Cloud API.

## MS Project Processing Features
- Add project assignments or delete project assignments along with their references.
- Get the project's outline codes by index & get links to all project tasks.
- Import projects from Primavera DB formats or from databases with the specified connection string.
- Get UIDs of all projects contained in the file & fetch the required assignment with the project based on UID.
- Manage project tasks, resource data, calendars & Work Breakdown Structure (WBS).
- Perform risk analysis using Monte Carlo simulation and create a report.
- Create and set project document properties & fetch all or specific existing properties.
- Get a project's extended attributes, time-scaled data, or recurring info of a specific task.
- Reschedule project tasks, dates, and other settings.
- Calculate slacks & recalculate project completion or incompletion work.
- Fetch a project document in the desired format.
- Delete project task with its related references & rebuild the task tree.
- [Convert project documents](https://docs.aspose.cloud/tasks/convert-project-document-to-the-specified-format/) to other formats.
- Manipulate task data.
- [Manage project's resources](https://docs.aspose.cloud/tasks/working-with-resources/).
- Handle task links & task assignments.
- Work with project's extended attributes.
- [Read Microsoft Project's document properties](https://docs.aspose.cloud/tasks/working-with-calendars/) such as start and finish date, tasks scheduling types and so on.
- [Read Microsoft Project's Calendars](https://docs.aspose.cloud/tasks/working-with-calendars/) and Calendar Exceptions information.

## Read & Write Project Data
**Microsoft Project** MPP, XML, MPT **Primavera** MPX

## Save Project Data As
XER, XLSX, HTML, XML, TXT, TIF, SVG, PNG, JPEG

## Get Started with Aspose.Tasks Cloud SDK for Rust

Register an account at [Aspose Cloud Dashboard](https://dashboard.aspose.cloud/#/apps) to get your application information. Next, add the crate to your project:

```toml
[dependencies]
aspose-tasks-cloud = "26.6"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Convert MS Project MPP to PDF in Rust

```rust
use aspose_tasks_cloud::models::{GetReportPdfRequest, ReportType};
use aspose_tasks_cloud::TasksApi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get your ClientId and ClientSecret from https://dashboard.aspose.cloud (free registration required).
    let tasks_api = TasksApi::from_credentials("MY_CLIENT_ID", "MY_CLIENT_SECRET");

    let request = GetReportPdfRequest {
        name: "template.mpp".to_string(),
        folder: Some("documents".to_string()),
        storage: None,
        type_: Some(ReportType::Milestones),
    };

    let pdf_bytes = tasks_api.get_report_pdf(request).await?;
    std::fs::write("report.pdf", pdf_bytes)?;
    Ok(())
}
```

## Running the tests

Integration tests run against the live Aspose.Tasks Cloud API. Create a `testConfig.json` file in the crate root (it is ignored by git):

```json
{
  "AppSid": "MY_CLIENT_ID",
  "AppKey": "MY_CLIENT_SECRET",
  "BaseUrl": "https://api.aspose.cloud",
  "AuthUrl": ""
}
```

Then execute:

```
cargo test
```

## Aspose.Tasks Cloud SDKs in Popular Languages

| .NET | PHP | Python| Node.js | Go |
|---|---|---|---|---|
| [GitHub](https://github.com/aspose-tasks-cloud/aspose-tasks-cloud-dotnet) |[GitHub](https://github.com/aspose-tasks-cloud/aspose-tasks-cloud-php) | [GitHub](https://github.com/aspose-tasks-cloud/aspose-tasks-cloud-python) | [GitHub](https://github.com/aspose-tasks-cloud/aspose-tasks-cloud-node) |[GitHub](https://github.com/aspose-tasks-cloud/aspose-tasks-cloud-go)|
| [NuGet](https://www.nuget.org/packages/Aspose.tasks-Cloud/)| [Composer](https://packagist.org/packages/aspose/tasks-cloud-php) | [PIP](https://pypi.org/project/aspose-tasks-cloud/) | [NPM](https://www.npmjs.com/package/@asposecloud/aspose-tasks-cloud) | [Go.Dev](https://pkg.go.dev/github.com/aspose-tasks-cloud/aspose-tasks-cloud-go/) |

[Product Page](https://products.aspose.cloud/tasks/rust) | [Documentation](https://docs.aspose.cloud/display/taskscloud/Home) | [API Reference](https://apireference.aspose.cloud/tasks/) | [Blog](https://blog.aspose.cloud/category/tasks/) | [Free Support](https://forum.aspose.cloud/c/tasks) | [Free Trial](https://dashboard.aspose.cloud/#/apps)
