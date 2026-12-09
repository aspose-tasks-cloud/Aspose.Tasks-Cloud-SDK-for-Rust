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
async fn get_vba_project_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_vba_project").await;

    let result = tasks_api
        .get_vba_project(GetVbaProjectRequest {
            name: file_name.to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaProject failed");

    let vba_project = result.vba_project.expect("no vbaProject in response");
    let modules = vba_project.modules.expect("no modules in response");
    assert_eq!(modules.len(), 8);
    assert_eq!(modules[1].name.as_deref(), Some("Module1"));
    assert!(modules[1]
        .source_code
        .as_deref()
        .expect("no sourceCode in response")
        .starts_with("Type MEMORYSTATUS"));
}

#[tokio::test]
async fn get_vba_module_by_index_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_vba_module_by_index").await;

    let result = tasks_api
        .get_vba_module(GetVbaModuleRequest {
            name: file_name.to_string(),
            module: "1".to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaModule failed");

    let module = result.module.expect("no module in response");
    assert_eq!(module.name.as_deref(), Some("Module1"));
    assert!(module
        .source_code
        .as_deref()
        .expect("no sourceCode in response")
        .starts_with("Type MEMORYSTATUS"));
}

#[tokio::test]
async fn get_vba_module_by_name_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_vba_module_by_name").await;

    let result = tasks_api
        .get_vba_module(GetVbaModuleRequest {
            name: file_name.to_string(),
            module: "Module1".to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaModule failed");

    let module = result.module.expect("no module in response");
    assert_eq!(module.name.as_deref(), Some("Module1"));
}

#[tokio::test]
async fn post_vba_module_should_create_module() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_vba_module").await;
    let source_code = "Sub TestProc()\n    MsgBox \"Hello\"\nEnd Sub";

    let result = tasks_api
        .post_vba_module(PostVbaModuleRequest {
            name: file_name.to_string(),
            module: CreateVbaModuleRequest {
                name: Some("NewTestModule".to_string()),
                type_: Some(VbaModuleType::ProceduralModule),
                source_code: Some(source_code.to_string()),
            },
            file_name: None,
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("postVbaModule failed");

    let module = result.module.expect("no module in response");
    assert_eq!(module.name.as_deref(), Some("NewTestModule"));
    assert_eq!(module.source_code.as_deref(), Some(source_code));

    let get_result = tasks_api
        .get_vba_module(GetVbaModuleRequest {
            name: file_name.to_string(),
            module: "NewTestModule".to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaModule failed");

    let created_module = get_result.module.expect("no module in response");
    assert_eq!(created_module.name.as_deref(), Some("NewTestModule"));
    assert_eq!(created_module.source_code.as_deref(), Some(source_code));
    assert_eq!(created_module.type_, Some(VbaModuleType::ProceduralModule));
}

#[tokio::test]
async fn put_vba_module_should_modify_source_code() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_vba_module").await;
    let new_source_code = "Sub UpdatedProc()\n    MsgBox \"Updated\"\nEnd Sub";

    let result = tasks_api
        .put_vba_module(PutVbaModuleRequest {
            name: file_name.to_string(),
            module: "Module1".to_string(),
            update_request: UpdateVbaModuleRequest {
                source_code: Some(new_source_code.to_string()),
            },
            file_name: None,
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("putVbaModule failed");

    let module = result.module.expect("no module in response");
    assert_eq!(module.name.as_deref(), Some("Module1"));
    assert_eq!(module.source_code.as_deref(), Some(new_source_code));

    let get_result = tasks_api
        .get_vba_module(GetVbaModuleRequest {
            name: file_name.to_string(),
            module: "Module1".to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaModule failed");

    let updated_module = get_result.module.expect("no module in response");
    assert_eq!(updated_module.name.as_deref(), Some("Module1"));
    assert_eq!(updated_module.source_code.as_deref(), Some(new_source_code));
}

#[tokio::test]
async fn delete_vba_module_should_remove_module() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_vba_module").await;

    let get_before_result = tasks_api
        .get_vba_module(GetVbaModuleRequest {
            name: file_name.to_string(),
            module: "Module1".to_string(),
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("getVbaModule failed");
    assert_eq!(
        get_before_result
            .module
            .expect("no module in response")
            .name
            .as_deref(),
        Some("Module1")
    );

    tasks_api
        .delete_vba_module(DeleteVbaModuleRequest {
            name: file_name.to_string(),
            module: "Module1".to_string(),
            file_name: None,
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("deleteVbaModule failed");

    let get_project_result = tasks_api
        .get_vba_project(GetVbaProjectRequest {
            name: file_name.to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaProject failed");

    let vba_project = get_project_result
        .vba_project
        .expect("no vbaProject in response");
    let modules = vba_project.modules.expect("no modules in response");
    let module_names: Vec<&str> = modules
        .iter()
        .map(|module| module.name.as_deref().unwrap_or_default())
        .collect();
    assert!(!module_names.contains(&"Module1"));
}

#[tokio::test]
async fn clear_vba_should_remove_all_modules() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "VbaProject3.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "clear_vba").await;

    let get_before_result = tasks_api
        .get_vba_project(GetVbaProjectRequest {
            name: file_name.to_string(),
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("getVbaProject failed");
    assert!(
        get_before_result
            .vba_project
            .expect("no vbaProject in response")
            .modules
            .expect("no modules in response")
            .len()
            > 0
    );

    tasks_api
        .clear_vba(ClearVbaRequest {
            name: file_name.to_string(),
            file_name: None,
            folder: Some(folder.clone()),
            storage: None,
        })
        .await
        .expect("clearVba failed");

    let get_after_result = tasks_api
        .get_vba_project(GetVbaProjectRequest {
            name: file_name.to_string(),
            folder: Some(folder),
            storage: None,
        })
        .await
        .expect("getVbaProject failed");

    assert_eq!(
        get_after_result
            .vba_project
            .expect("no vbaProject in response")
            .modules
            .expect("no modules in response")
            .len(),
        0
    );
}
