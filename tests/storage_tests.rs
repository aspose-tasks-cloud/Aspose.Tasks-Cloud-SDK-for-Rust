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

//! Tests of file, folder and storage operations.

mod common;

use aspose_tasks_cloud::models::*;

const TEST_FOLDER: &str = "project";

#[tokio::test]
async fn upload_file_should_return_name_of_uploaded_file() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let remote_path = format!(
        "{}{}/{}",
        common::REMOTE_BASE_TEST_DATA_FOLDER,
        TEST_FOLDER,
        file_name
    );

    let result = common::upload_file_to_storage(&tasks_api, &remote_path, file_name)
        .await
        .expect("uploadFile failed");

    assert_eq!(result.uploaded.as_ref().map(|list| list.len()), Some(1));
}

#[tokio::test]
async fn copy_file_should_exist_in_both_src_and_dest() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let new_file_name = "Home_move_plan_copied.mpp";
    let remote_path_src = format!("{}{}", common::REMOTE_BASE_TEST_DATA_FOLDER, file_name);
    let remote_path_dest = format!("{}{}", common::REMOTE_BASE_TEST_DATA_FOLDER, new_file_name);

    common::upload_file_to_storage(&tasks_api, &remote_path_src, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .copy_file(CopyFileRequest {
            src_path: remote_path_src.clone(),
            dest_path: remote_path_dest.clone(),
            src_storage_name: None,
            dest_storage_name: None,
            version_id: None,
        })
        .await
        .expect("copyFile failed");

    let dest_content = tasks_api
        .download_file(DownloadFileRequest {
            path: remote_path_dest,
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("downloadFile of the copy failed");
    assert!(!dest_content.is_empty());

    let src_content = tasks_api
        .download_file(DownloadFileRequest {
            path: remote_path_src,
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("downloadFile of the source failed");
    assert!(!src_content.is_empty());
}

#[tokio::test]
async fn move_file_should_exist_on_dest_only() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let new_file_name = "Home_move_plan_moved.mpp";
    let remote_path_src = format!("{}move/{}", common::REMOTE_BASE_TEST_DATA_FOLDER, file_name);
    let remote_path_dest = format!(
        "{}move/{}",
        common::REMOTE_BASE_TEST_DATA_FOLDER,
        new_file_name
    );

    common::upload_file_to_storage(&tasks_api, &remote_path_src, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .move_file(MoveFileRequest {
            src_path: remote_path_src.clone(),
            dest_path: remote_path_dest.clone(),
            src_storage_name: None,
            dest_storage_name: None,
            version_id: None,
        })
        .await
        .expect("moveFile failed");

    let dest_content = tasks_api
        .download_file(DownloadFileRequest {
            path: remote_path_dest,
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("downloadFile of the moved file failed");
    assert!(!dest_content.is_empty());

    let src_result = tasks_api
        .download_file(DownloadFileRequest {
            path: remote_path_src,
            storage_name: None,
            version_id: None,
        })
        .await;
    common::assert_api_error_code(src_result, 404);
}

#[tokio::test]
async fn delete_file_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "CalendarWorkWeeks.mpp";
    let remote_path = format!(
        "{}{}/{}",
        common::REMOTE_BASE_TEST_DATA_FOLDER,
        TEST_FOLDER,
        file_name
    );

    common::upload_file_to_storage(&tasks_api, &remote_path, file_name)
        .await
        .expect("upload failed");

    tasks_api
        .delete_file(DeleteFileRequest {
            path: remote_path,
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("deleteFile failed");
}

#[tokio::test]
async fn create_folder_should_succeed() {
    let tasks_api = common::initialize_tasks_api();

    tasks_api
        .create_folder(CreateFolderRequest {
            path: format!(
                "{}Storage/TestCreateFolder",
                common::REMOTE_BASE_TEST_DATA_FOLDER
            ),
            storage_name: None,
        })
        .await
        .expect("createFolder failed");
}

#[tokio::test]
async fn delete_folder_should_succeed() {
    let tasks_api = common::initialize_tasks_api();
    let folder_name = format!(
        "{}Storage/TestDeleteFolder",
        common::REMOTE_BASE_TEST_DATA_FOLDER
    );

    tasks_api
        .create_folder(CreateFolderRequest {
            path: folder_name.clone(),
            storage_name: None,
        })
        .await
        .expect("createFolder failed");

    tasks_api
        .delete_folder(DeleteFolderRequest {
            path: folder_name,
            storage_name: None,
            recursive: None,
        })
        .await
        .expect("deleteFolder failed");
}

#[tokio::test]
async fn get_files_list_should_return_non_empty_list() {
    let tasks_api = common::initialize_tasks_api();
    let storage_folder = format!("{}Storage", common::REMOTE_BASE_TEST_DATA_FOLDER);

    tasks_api
        .create_folder(CreateFolderRequest {
            path: format!("{}/TestFilesList", storage_folder),
            storage_name: None,
        })
        .await
        .expect("createFolder failed");

    let result = tasks_api
        .get_files_list(GetFilesListRequest {
            path: storage_folder,
            storage_name: None,
        })
        .await
        .expect("getFilesList failed");

    assert!(!result.value.expect("no file list in response").is_empty());
}

#[tokio::test]
async fn copy_folder_should_create_new_folder() {
    let tasks_api = common::initialize_tasks_api();
    let storage_folder = format!("{}Storage", common::REMOTE_BASE_TEST_DATA_FOLDER);
    let src = format!("{}/TestCopyFolderSrc", storage_folder);
    let dest = format!("{}/TestCopyFolderDest", storage_folder);

    tasks_api
        .create_folder(CreateFolderRequest {
            path: src.clone(),
            storage_name: None,
        })
        .await
        .expect("createFolder failed");

    tasks_api
        .copy_folder(CopyFolderRequest {
            src_path: src,
            dest_path: dest.clone(),
            src_storage_name: None,
            dest_storage_name: None,
        })
        .await
        .expect("copyFolder failed");

    let result = tasks_api
        .get_files_list(GetFilesListRequest {
            path: storage_folder,
            storage_name: None,
        })
        .await
        .expect("getFilesList failed");

    let files = result.value.expect("no file list in response");
    assert!(files
        .iter()
        .any(|file| file.path.as_deref() == Some(&format!("/{}/", dest))));
}

#[tokio::test]
async fn move_folder_should_leave_only_new_folder() {
    let tasks_api = common::initialize_tasks_api();
    let storage_folder = format!("{}Storage", common::REMOTE_BASE_TEST_DATA_FOLDER);
    let src = format!("{}/TestMoveFolderSrc", storage_folder);
    let dest = format!("{}/TestMoveFolderDest", storage_folder);

    tasks_api
        .create_folder(CreateFolderRequest {
            path: src.clone(),
            storage_name: None,
        })
        .await
        .expect("createFolder failed");

    tasks_api
        .move_folder(MoveFolderRequest {
            src_path: src.clone(),
            dest_path: dest.clone(),
            src_storage_name: None,
            dest_storage_name: None,
        })
        .await
        .expect("moveFolder failed");

    let result = tasks_api
        .get_files_list(GetFilesListRequest {
            path: storage_folder,
            storage_name: None,
        })
        .await
        .expect("getFilesList failed");

    let files = result.value.expect("no file list in response");
    assert!(files
        .iter()
        .any(|file| file.path.as_deref() == Some(&format!("/{}/", dest))));
    assert!(!files
        .iter()
        .any(|file| file.path.as_deref() == Some(&format!("/{}/", src))));
}

#[tokio::test]
async fn get_disc_usage_should_succeed() {
    let tasks_api = common::initialize_tasks_api();

    tasks_api
        .get_disc_usage(GetDiscUsageRequest { storage_name: None })
        .await
        .expect("getDiscUsage failed");
}

#[tokio::test]
async fn get_file_versions_should_return_valid_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let remote_path = format!("{}{}", common::REMOTE_BASE_TEST_DATA_FOLDER, file_name);

    common::upload_file_to_storage(&tasks_api, &remote_path, file_name)
        .await
        .expect("upload failed");

    let result = tasks_api
        .get_file_versions(GetFileVersionsRequest {
            path: remote_path,
            storage_name: None,
        })
        .await
        .expect("getFileVersions failed");

    let versions = result.value.expect("no versions in response");
    assert!(versions
        .iter()
        .any(|version| version.name.as_deref() == Some(file_name)));
}

#[tokio::test]
async fn object_exists_should_return_false_for_nonexistent_file() {
    let tasks_api = common::initialize_tasks_api();

    let result = tasks_api
        .object_exists(ObjectExistsRequest {
            path: "SomeNonexistentFileName".to_string(),
            storage_name: None,
            version_id: None,
        })
        .await
        .expect("objectExists failed");

    assert_eq!(result.exists, Some(false));
}

#[tokio::test]
async fn storage_exists_should_return_false_for_nonexistent_storage() {
    let tasks_api = common::initialize_tasks_api();

    let result = tasks_api
        .storage_exists(StorageExistsRequest {
            storage_name: "SomeNonexistentStorageName".to_string(),
        })
        .await
        .expect("storageExists failed");

    assert_eq!(result.exists, Some(false));
}
