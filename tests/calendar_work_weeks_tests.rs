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

fn assert_working_time(working_time: &WorkingTime, from: (u32, u32), to: (u32, u32)) {
    assert_eq!(
        working_time.from_time.map(|d| d.time()),
        Some(common::dt(1900, 1, 1, from.0, from.1, 0).time())
    );
    assert_eq!(
        working_time.to_time.map(|d| d.time()),
        Some(common::dt(1900, 1, 1, to.0, to.1, 0).time())
    );
}

#[tokio::test]
async fn get_calendar_work_weeks_should_return_correct_data() {
    let tasks_api = common::initialize_tasks_api();
    let file_name = "CalendarWorkWeeks.mpp";
    let folder = common::upload_test_file(&tasks_api, file_name, "get_calendar_work_weeks").await;

    let calendars_result = tasks_api
        .get_calendars(GetCalendarsRequest {
            name: file_name.to_string(),
            storage: None,
            folder: Some(folder.clone()),
        })
        .await
        .expect("getCalendars failed");

    let calendar_uid = calendars_result
        .calendars
        .expect("no calendars in response")
        .list
        .unwrap()
        .iter()
        .find(|calendar| calendar.name.as_deref() == Some("Test work weeks"))
        .expect("calendar 'Test work weeks' not found")
        .uid
        .unwrap();

    let result = tasks_api
        .get_calendar_work_weeks(GetCalendarWorkWeeksRequest {
            name: file_name.to_string(),
            calendar_uid,
            storage: None,
            folder: Some(folder),
        })
        .await
        .expect("getCalendarWorkWeeks failed");

    let work_weeks = result
        .calendar_work_weeks
        .expect("no calendarWorkWeeks in response");
    assert_eq!(work_weeks.len(), 1);

    let work_week = &work_weeks[0];
    assert_eq!(work_week.name.as_deref(), Some("Work week 1"));
    assert_eq!(
        work_week.from_date.map(|d| d.date()),
        Some(common::dt(2018, 1, 1, 0, 0, 0).date())
    );
    assert_eq!(
        work_week.to_date.map(|d| d.date()),
        Some(common::dt(2018, 1, 7, 8, 0, 0).date())
    );

    let week_days = work_week.week_days.as_ref().expect("no weekDays");
    assert_eq!(week_days.len(), 4);

    assert_eq!(week_days[0].day_working, Some(true));
    assert_eq!(week_days[0].day_type, Some(DayType::Monday));
    let monday_times = week_days[0].working_times.as_ref().unwrap();
    assert_eq!(monday_times.len(), 1);
    assert_working_time(&monday_times[0], (11, 30), (12, 30));

    assert_eq!(week_days[1].day_working, Some(false));
    assert_eq!(week_days[1].day_type, Some(DayType::Tuesday));
    assert_eq!(
        week_days[1].working_times.as_ref().map(|times| times.len()),
        Some(0)
    );

    assert_eq!(week_days[2].day_working, Some(true));
    assert_eq!(week_days[2].day_type, Some(DayType::Wednesday));
    let wednesday_times = week_days[2].working_times.as_ref().unwrap();
    assert_eq!(wednesday_times.len(), 2);
    assert_working_time(&wednesday_times[0], (9, 30), (13, 23));
    assert_working_time(&wednesday_times[1], (14, 45), (18, 45));

    assert_eq!(week_days[3].day_working, Some(true));
    assert_eq!(week_days[3].day_type, Some(DayType::Saturday));
    let saturday_times = week_days[3].working_times.as_ref().unwrap();
    assert_eq!(saturday_times.len(), 1);
    assert_working_time(&saturday_times[0], (9, 0), (10, 0));
}
