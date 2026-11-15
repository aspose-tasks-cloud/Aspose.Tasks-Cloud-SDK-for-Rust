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

fn get_table_text_style_request(
    name: &str,
    folder: &str,
    view_uid: i32,
    row_uid: i32,
) -> GetTableTextStyleRequest {
    GetTableTextStyleRequest {
        name: name.to_string(),
        view_uid,
        row_uid,
        field: None,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

#[tokio::test]
async fn get_views_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_views").await;

    let result = tasks_api
        .get_views(GetViewsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getViews failed");

    let views = result.views.expect("no views in response");
    let first_view = &views[0];
    assert_eq!(first_view.show_in_menu, Some(true));
    assert_eq!(first_view.type_, Some(ItemType::TaskItem));
    assert_eq!(first_view.screen, Some(ViewScreen::Gantt));
    assert_eq!(first_view.name.as_deref(), Some("&Gantt Chart"));
    assert_eq!(first_view.uid, Some(1));
}

#[tokio::test]
async fn get_all_table_text_styles_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_all_table_text_styles").await;

    let result = tasks_api
        .get_all_table_text_styles(GetAllTableTextStylesRequest {
            name: file_name.to_string(),
            view_uid: 2,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getAllTableTextStyles failed");

    assert_eq!(result.items.expect("no items in response").len(), 8);
}

#[tokio::test]
async fn get_table_text_style_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_table_text_style").await;

    let result = tasks_api
        .get_table_text_style(get_table_text_style_request(file_name, &folder, 2, 29))
        .await
        .expect("getTableTextStyle failed");

    let style = result
        .table_text_style
        .expect("no tableTextStyle in response");
    assert_eq!(style.row_uid, Some(29));
    assert_eq!(style.field, Some(Field::Undefined));
    assert_eq!(style.item_type, Some(TextItemType::Allocated));
    assert_eq!(style.color, Some(Colors::Transparent));
    assert_eq!(style.background_pattern, Some(BackgroundPattern::Hollow));
    assert_eq!(style.background_color, Some(Colors::Transparent));
}

#[tokio::test]
async fn create_table_text_style_should_create_style() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "create_table_text_style").await;

    let new_style = TableTextStyle {
        row_uid: Some(3),
        field: Some(Field::TaskName),
        item_type: Some(TextItemType::Allocated),
        color: Some(Colors::Red),
        background_pattern: Some(BackgroundPattern::Hollow),
        background_color: Some(Colors::GreenYellow),
    };

    let create_result = tasks_api
        .create_table_text_style(CreateTableTextStyleRequest {
            name: file_name.to_string(),
            view_uid: 1,
            table_text_style: new_style.clone(),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("createTableTextStyle failed");
    assert_eq!(create_result.code, Some(201));

    let get_result = tasks_api
        .get_table_text_style(get_table_text_style_request(
            file_name,
            &folder,
            1,
            new_style.row_uid.unwrap(),
        ))
        .await
        .expect("getTableTextStyle failed");

    let style = get_result
        .table_text_style
        .expect("no tableTextStyle in response");
    assert_eq!(style.row_uid, new_style.row_uid);
    assert_eq!(style.field, new_style.field);
    assert_eq!(style.item_type, new_style.item_type);
    assert_eq!(style.color, new_style.color);
    assert_eq!(style.background_pattern, new_style.background_pattern);
    assert_eq!(style.background_color, new_style.background_color);
}

#[tokio::test]
async fn update_table_text_style_should_modify_style() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "update_table_text_style").await;

    let get_result = tasks_api
        .get_table_text_style(get_table_text_style_request(file_name, &folder, 2, 29))
        .await
        .expect("getTableTextStyle failed");

    let mut style = get_result
        .table_text_style
        .expect("no tableTextStyle in response");
    assert_eq!(style.color, Some(Colors::Transparent));
    assert_eq!(style.background_color, Some(Colors::Transparent));

    style.background_color = Some(Colors::DodgerBlue);
    style.color = Some(Colors::OrangeRed);

    tasks_api
        .update_table_text_style(UpdateTableTextStyleRequest {
            name: file_name.to_string(),
            view_uid: 2,
            table_text_style: style.clone(),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("updateTableTextStyle failed");

    let get_result = tasks_api
        .get_table_text_style(get_table_text_style_request(file_name, &folder, 2, 29))
        .await
        .expect("getTableTextStyle failed");

    let updated = get_result
        .table_text_style
        .expect("no tableTextStyle in response");
    assert_eq!(updated.color, style.color);
    assert_eq!(updated.background_color, style.background_color);
}

#[tokio::test]
async fn delete_table_text_style_should_remove_style() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "NewProductDev.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_table_text_style").await;

    let get_result = tasks_api
        .get_all_table_text_styles(GetAllTableTextStylesRequest {
            name: file_name.to_string(),
            view_uid: 2,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("getAllTableTextStyles failed");
    assert_eq!(get_result.items.expect("no items in response").len(), 8);

    tasks_api
        .delete_table_text_style(DeleteTableTextStyleRequest {
            name: file_name.to_string(),
            view_uid: 2,
            row_uid: 29,
            field: None,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteTableTextStyle failed");

    let get_result = tasks_api
        .get_all_table_text_styles(GetAllTableTextStylesRequest {
            name: file_name.to_string(),
            view_uid: 2,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getAllTableTextStyles failed");

    assert_eq!(get_result.items.expect("no items in response").len(), 7);
}
