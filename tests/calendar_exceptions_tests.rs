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

fn get_calendar_exceptions_request(
    name: &str,
    folder: &str,
    calendar_uid: i32,
) -> GetCalendarExceptionsRequest {
    GetCalendarExceptionsRequest {
        name: name.to_string(),
        calendar_uid,
        storage: None,
        folder: Some(folder.to_string()),
    }
}

fn assert_calendar_exceptions_are_equal(actual: &CalendarException, expected: &CalendarException) {
    assert_eq!(actual.name, expected.name);
    assert_eq!(actual.day_working, expected.day_working);
    assert_eq!(
        actual.entered_by_occurrences,
        expected.entered_by_occurrences
    );
    assert_eq!(
        actual.from_date.map(|d| d.date()),
        expected.from_date.map(|d| d.date())
    );
    assert_eq!(actual.month_day, expected.month_day);
    assert_eq!(actual.occurrences, expected.occurrences);
    assert_eq!(actual.period, expected.period);
    assert_eq!(
        actual.to_date.map(|d| d.date()),
        expected.to_date.map(|d| d.date())
    );
    assert_eq!(actual.type_, expected.type_);

    let actual_times = actual.working_times.as_deref().unwrap_or_default();
    let expected_times = expected.working_times.as_deref().unwrap_or_default();
    assert_eq!(actual_times.len(), expected_times.len());
    for (actual_time, expected_time) in actual_times.iter().zip(expected_times) {
        assert_eq!(
            actual_time.from_time.map(|d| d.time()),
            expected_time.from_time.map(|d| d.time())
        );
        assert_eq!(
            actual_time.to_time.map(|d| d.time()),
            expected_time.to_time.map(|d| d.time())
        );
    }

    assert_eq!(actual.days_of_week, expected.days_of_week);
}

#[tokio::test]
async fn get_calendar_exceptions_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Calenar_with_exception.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_calendar_exceptions").await;

    let result = tasks_api
        .get_calendar_exceptions(get_calendar_exceptions_request(file_name, &folder, 1))
        .await
        .expect("getCalendarExceptions failed");

    let exceptions = result
        .calendar_exceptions
        .expect("no calendarExceptions in response");
    assert_eq!(exceptions.len(), 1);

    let exception = &exceptions[0];
    assert_eq!(exception.day_working, Some(true));
    assert_eq!(exception.days_of_week, Some(vec![DayType::Monday]));
    assert_eq!(exception.from_date, Some(common::dt(2018, 2, 13, 0, 0, 0)));
    assert_eq!(exception.to_date, Some(common::dt(2018, 4, 9, 23, 59, 0)));
    assert_eq!(exception.month, Some(Month::Undefined));
    assert_eq!(exception.month_item, Some(MonthItemType::Undefined));
    assert_eq!(exception.month_position, Some(MonthPosition::Undefined));
    assert_eq!(exception.type_, Some(CalendarExceptionType::Weekly));
    assert_eq!(exception.occurrences, Some(8));
    assert_eq!(exception.period, Some(1));

    // The service serializes these working times as UTC instants of year 0001
    // (e.g. "0001-01-01T09:00:00Z"), so the absolute hours depend on the time
    // zone the project was processed in. The durations are zone-invariant.
    let working_times = exception
        .working_times
        .as_ref()
        .expect("no workingTimes in response");
    assert_eq!(working_times.len(), 2);
    assert_eq!(
        working_times[0]
            .to_time
            .zip(working_times[0].from_time)
            .map(|(to, from)| to - from),
        Some(chrono::Duration::hours(3) + chrono::Duration::minutes(34))
    );
    assert_eq!(
        working_times[1]
            .to_time
            .zip(working_times[1].from_time)
            .map(|(to, from)| to - from),
        Some(chrono::Duration::hours(2) + chrono::Duration::minutes(19))
    );
}

#[tokio::test]
async fn post_calendar_exception_should_create_exception() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "New_project_2013.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "post_calendar_exception").await;

    let exception = CalendarException {
        working_times: Some(Vec::new()),
        days_of_week: Some(Vec::new()),
        name: Some("Non-working day exception".to_string()),
        day_working: Some(false),
        from_date: Some(common::dt(2014, 10, 27, 8, 0, 0)),
        to_date: Some(common::dt(2015, 8, 5, 8, 0, 0)),
        occurrences: Some(10),
        type_: Some(CalendarExceptionType::MonthlyByDay),
        entered_by_occurrences: Some(true),
        month_day: Some(5),
        period: Some(1),
        ..Default::default()
    };

    let post_result = tasks_api
        .post_calendar_exception(PostCalendarExceptionRequest {
            name: file_name.to_string(),
            calendar_uid: 1,
            calendar_exception: exception.clone(),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("postCalendarException failed");
    assert_eq!(post_result.code, Some(201));

    let get_result = tasks_api
        .get_calendar_exceptions(get_calendar_exceptions_request(file_name, &folder, 1))
        .await
        .expect("getCalendarExceptions failed");

    let exceptions = get_result
        .calendar_exceptions
        .expect("no calendarExceptions in response");
    assert_eq!(exceptions.len(), 1);
    assert_calendar_exceptions_are_equal(&exceptions[0], &exception);
}

#[tokio::test]
async fn put_calendar_exception_should_modify_exception() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Calenar_with_exception.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "put_calendar_exception").await;

    let get_result = tasks_api
        .get_calendar_exceptions(get_calendar_exceptions_request(file_name, &folder, 1))
        .await
        .expect("getCalendarExceptions failed");

    let mut exception = get_result
        .calendar_exceptions
        .expect("no calendarExceptions in response")
        .into_iter()
        .next()
        .expect("no calendar exception found");

    exception.days_of_week = Some(vec![DayType::Thursday, DayType::Friday]);
    exception.working_times = Some(vec![WorkingTime {
        from_time: Some(common::dt(1910, 1, 1, 9, 8, 0)),
        to_time: Some(common::dt(1910, 1, 1, 17, 8, 0)),
    }]);
    exception.occurrences = Some(10);
    exception.entered_by_occurrences = Some(true);
    exception.period = Some(1);
    exception.name = Some("Non-working day exception".to_string());
    exception.day_working = Some(true);
    exception.from_date = Some(common::dt(2014, 10, 27, 8, 0, 0));
    exception.to_date = Some(common::dt(2015, 8, 5, 8, 0, 0));

    let put_result = tasks_api
        .put_calendar_exception(PutCalendarExceptionRequest {
            name: file_name.to_string(),
            calendar_uid: 1,
            index: exception.index.expect("no index in exception"),
            calendar_exception: exception.clone(),
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("putCalendarException failed");
    assert_eq!(put_result.code, Some(200));

    let get_result = tasks_api
        .get_calendar_exceptions(get_calendar_exceptions_request(file_name, &folder, 1))
        .await
        .expect("getCalendarExceptions failed");

    let exceptions = get_result
        .calendar_exceptions
        .expect("no calendarExceptions in response");
    assert_eq!(exceptions.len(), 1);
    assert_calendar_exceptions_are_equal(&exceptions[0], &exception);
}

#[tokio::test]
async fn delete_calendar_exception_should_remove_exception() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "Calenar_with_exception.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "delete_calendar_exception").await;

    tasks_api
        .delete_calendar_exception(DeleteCalendarExceptionRequest {
            name: file_name.to_string(),
            calendar_uid: 1,
            index: 1,
            file_name: None,
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("deleteCalendarException failed");

    let result = tasks_api
        .get_calendar_exceptions(get_calendar_exceptions_request(file_name, &folder, 1))
        .await
        .expect("getCalendarExceptions failed");

    assert_eq!(
        result
            .calendar_exceptions
            .expect("no calendarExceptions in response")
            .len(),
        0
    );
}
