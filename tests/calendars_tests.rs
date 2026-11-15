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
use aspose_tasks_cloud::Error;

fn get_calendar_request(name: &str, folder: &str, calendar_uid: i32) -> GetCalendarRequest {
    GetCalendarRequest {
        name: name.to_string(),
        calendar_uid,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

/// Builds the two-day calendar used by the post/put calendar tests.
fn new_test_calendar(name: &str, with_working_times: bool) -> Calendar {
    let working_times = if with_working_times {
        vec![
            WorkingTime {
                from_time: Some(common::dt(1900, 1, 1, 8, 0, 0)),
                to_time: Some(common::dt(1900, 1, 1, 13, 0, 0)),
            },
            WorkingTime {
                from_time: Some(common::dt(1900, 1, 1, 14, 0, 0)),
                to_time: Some(common::dt(1900, 1, 1, 17, 0, 0)),
            },
        ]
    } else {
        Vec::new()
    };

    Calendar {
        name: Some(name.to_string()),
        days: Some(vec![
            WeekDay {
                day_type: Some(DayType::Sunday),
                day_working: Some(false),
                ..Default::default()
            },
            WeekDay {
                day_type: Some(DayType::Monday),
                day_working: Some(true),
                from_date: Some(common::dt(1900, 1, 1, 8, 0, 0)),
                to_date: Some(common::dt(1900, 1, 1, 17, 0, 0)),
                working_times: Some(working_times),
            },
        ]),
        is_base_calendar: Some(false),
        is_baseline_calendar: Some(false),
        ..Default::default()
    }
}

/// Asserts that Monday of the returned calendar has the working times
/// of the calendar built by new_test_calendar (compares the time parts only).
fn assert_monday_working_times(calendar: &Calendar) {
    let days = calendar.days.as_ref().expect("no days in calendar");
    assert_eq!(days.len(), 7);

    let monday = days
        .iter()
        .find(|day| day.day_type == Some(DayType::Monday))
        .expect("Monday not found");
    let working_times = monday
        .working_times
        .as_ref()
        .expect("no workingTimes in response");
    assert_eq!(working_times.len(), 2);
    assert_eq!(
        working_times[0].from_time.map(|d| d.time()),
        Some(common::dt(1900, 1, 1, 8, 0, 0).time())
    );
    assert_eq!(
        working_times[0].to_time.map(|d| d.time()),
        Some(common::dt(1900, 1, 1, 13, 0, 0).time())
    );
    assert_eq!(
        working_times[1].from_time.map(|d| d.time()),
        Some(common::dt(1900, 1, 1, 14, 0, 0).time())
    );
    assert_eq!(
        working_times[1].to_time.map(|d| d.time()),
        Some(common::dt(1900, 1, 1, 17, 0, 0).time())
    );
}

#[tokio::test]
async fn get_calendars_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_calendars").await;

    let result = tasks_api
        .get_calendars(GetCalendarsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getCalendars failed");

    let list = result
        .calendars
        .expect("no calendars in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name.as_deref(), Some("Standard"));
    assert_eq!(list[0].uid, Some(1));
}

#[tokio::test]
async fn get_calendar_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_calendar").await;

    let result = tasks_api
        .get_calendar(get_calendar_request(file_name, &folder, 1))
        .await
        .expect("getCalendar failed");

    let calendar = result.calendar.expect("no calendar in response");
    assert_eq!(
        calendar.guid.as_deref(),
        Some("3F979F74-B9D3-4E5F-98DC-5E08060A0C30")
    );
    assert_eq!(calendar.name.as_deref(), Some("Standard"));
    assert_eq!(calendar.uid, Some(1));
    assert_eq!(calendar.is_base_calendar, Some(true));
    assert_eq!(calendar.is_baseline_calendar, Some(false));
    assert_eq!(calendar.days.map(|days| days.len()), Some(7));
}

#[tokio::test]
async fn post_calendar_should_create_calendar() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_calendar").await;

    let post_result = tasks_api
        .post_calendar(PostCalendarRequest {
            name: file_name.to_string(),
            calendar: new_test_calendar("My new calendar", true),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postCalendar failed");

    assert_eq!(post_result.code, Some(201));
    let created_calendar_uid = post_result
        .calendar_item
        .expect("no calendarItem in response")
        .uid
        .unwrap();

    let get_result = tasks_api
        .get_calendar(get_calendar_request(
            file_name,
            &folder,
            created_calendar_uid,
        ))
        .await
        .expect("getCalendar failed");

    let calendar = get_result.calendar.expect("no calendar in response");
    assert_eq!(calendar.name.as_deref(), Some("My new calendar"));
    assert_monday_working_times(&calendar);
}

#[tokio::test]
async fn post_calendar_should_return_400_for_empty_working_times() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_calendar_bad_request").await;

    let result = tasks_api
        .post_calendar(PostCalendarRequest {
            name: file_name.to_string(),
            calendar: new_test_calendar("My new calendar", false),
            file_name: None,
            storage: None,
            folder: Some(folder),
        })
        .await;

    match result {
        Err(Error::Api(e)) => {
            assert_eq!(e.code, 400);
            assert!(e.body.contains("InvalidParameters"));
            assert!(e
                .body
                .contains("Calendar should have at least one working time defined"));
        }
        other => panic!("expected 400 api error, got {:?}", other),
    }
}

#[tokio::test]
async fn put_calendar_should_modify_calendar() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Home_move_plan.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_calendar").await;

    let mut calendar = new_test_calendar("Modified calendar", true);
    calendar.uid = Some(1);

    tasks_api
        .put_calendar(PutCalendarRequest {
            name: file_name.to_string(),
            calendar_uid: 1,
            calendar,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putCalendar failed");

    let get_result = tasks_api
        .get_calendar(get_calendar_request(file_name, &folder, 1))
        .await
        .expect("getCalendar failed");

    let calendar = get_result.calendar.expect("no calendar in response");
    assert_eq!(calendar.name.as_deref(), Some("Modified calendar"));
    assert_monday_working_times(&calendar);
}

#[tokio::test]
async fn delete_calendar_should_remove_calendar() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "CalendarWorkWeeks.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_calendar").await;

    tasks_api
        .delete_calendar(DeleteCalendarRequest {
            name: file_name.to_string(),
            calendar_uid: 3,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteCalendar failed");

    let result = tasks_api
        .get_calendars(GetCalendarsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getCalendars failed");

    let list = result
        .calendars
        .expect("no calendars in response")
        .list
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].uid, Some(1));
}
