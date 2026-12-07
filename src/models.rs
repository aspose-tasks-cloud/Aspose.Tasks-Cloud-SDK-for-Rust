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

//! Models of the Aspose.Tasks Cloud API.

#![allow(clippy::too_many_lines)]

use serde::{Deserialize, Serialize};

use crate::internal::dates;

/// AsposeResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AsposeResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
}

/// Represents baseline values of a resource assignment.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentBaseline {
    /// The unique number of a baseline data record.
    #[serde(
        rename = "baselineNumber",
        alias = "BaselineNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub baseline_number: Option<BaselineType>,
    /// The work assigned to a resource when the baseline is saved.
    #[serde(
        rename = "work",
        alias = "Work",
        skip_serializing_if = "Option::is_none"
    )]
    pub work: Option<String>,
    /// The projected cost of a resource when the baseline is saved.
    #[serde(
        rename = "cost",
        alias = "Cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<f32>,
    /// The budget cost of a work scheduled for a resource.
    #[serde(
        rename = "bcws",
        alias = "Bcws",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcws: Option<f64>,
    /// The budgeted cost of a work performed by a resource for a project to-date.
    #[serde(
        rename = "bcwp",
        alias = "Bcwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcwp: Option<f64>,
    /// Gets or sets the scheduled start date of the resource assignment when the baseline was saved. The start date of the resource assignment when this baseline was saved.
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    /// Gets or sets the scheduled finish date of the resource assignment when the baseline was saved. The finish date of the resource assignment when this baseline was saved.
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
}

/// Resource's assignment brief into.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    /// The unique id (Uid) of the resource's assignment.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// Uid of the task.
    #[serde(
        rename = "taskUid",
        alias = "TaskUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_uid: Option<i32>,
    /// Uid of the resource.
    #[serde(
        rename = "resourceUid",
        alias = "ResourceUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_uid: Option<i32>,
}

/// AssignmentItemResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentItemResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// AssignmentItem DTO.
    #[serde(
        rename = "assignmentItem",
        alias = "AssignmentItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignment_item: Option<AssignmentItem>,
}

/// AssignmentItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "assignmentItem",
        alias = "AssignmentItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignment_item: Option<Vec<AssignmentItem>>,
}

/// AssignmentItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "assignments",
        alias = "Assignments",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignments: Option<AssignmentItems>,
}

/// Assignment response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// ResourceAssignment DTO.
    #[serde(
        rename = "assignment",
        alias = "Assignment",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignment: Option<ResourceAssignment>,
}

/// AssignmentsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AssignmentsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "assignments",
        alias = "Assignments",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignments: Option<ResourceAssignments>,
}

/// Specifies the background pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackgroundPattern {
    Hollow,
    SolidFill,
    LightFill,
    MediumFill,
    DarkFill,
    DiagonalLeft,
    DiagonalRight,
    DarkDiagonalLeft,
    DarkDiagonalRight,
    ThinVerticalStripe,
    MediumVerticalStripe,
    LightDither,
    MediumDither,
    DarkDither,
}

impl std::fmt::Display for BackgroundPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            BackgroundPattern::Hollow => "Hollow",
            BackgroundPattern::SolidFill => "SolidFill",
            BackgroundPattern::LightFill => "LightFill",
            BackgroundPattern::MediumFill => "MediumFill",
            BackgroundPattern::DarkFill => "DarkFill",
            BackgroundPattern::DiagonalLeft => "DiagonalLeft",
            BackgroundPattern::DiagonalRight => "DiagonalRight",
            BackgroundPattern::DarkDiagonalLeft => "DarkDiagonalLeft",
            BackgroundPattern::DarkDiagonalRight => "DarkDiagonalRight",
            BackgroundPattern::ThinVerticalStripe => "ThinVerticalStripe",
            BackgroundPattern::MediumVerticalStripe => "MediumVerticalStripe",
            BackgroundPattern::LightDither => "LightDither",
            BackgroundPattern::MediumDither => "MediumDither",
            BackgroundPattern::DarkDither => "DarkDither",
        };
        write!(f, "{}", value)
    }
}

/// Represents baseline values of a resource or a task.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Baseline {
    /// The unique number of a baseline data record.
    #[serde(
        rename = "baselineNumber",
        alias = "BaselineNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub baseline_number: Option<BaselineType>,
    /// The work assigned to a resource when the baseline is saved.
    #[serde(
        rename = "work",
        alias = "Work",
        skip_serializing_if = "Option::is_none"
    )]
    pub work: Option<String>,
    /// The projected cost of a resource when the baseline is saved.
    #[serde(
        rename = "cost",
        alias = "Cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<f32>,
    /// The budget cost of a work scheduled for a resource.
    #[serde(
        rename = "bcws",
        alias = "Bcws",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcws: Option<f64>,
    /// The budgeted cost of a work performed by a resource for a project to-date.
    #[serde(
        rename = "bcwp",
        alias = "Bcwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcwp: Option<f64>,
}

/// Specifies the baseline type used to calculate Variance values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BaselineType {
    Baseline,
    Baseline1,
    Baseline2,
    Baseline3,
    Baseline4,
    Baseline5,
    Baseline6,
    Baseline7,
    Baseline8,
    Baseline9,
    Baseline10,
    Undefined,
}

impl std::fmt::Display for BaselineType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            BaselineType::Baseline => "Baseline",
            BaselineType::Baseline1 => "Baseline1",
            BaselineType::Baseline2 => "Baseline2",
            BaselineType::Baseline3 => "Baseline3",
            BaselineType::Baseline4 => "Baseline4",
            BaselineType::Baseline5 => "Baseline5",
            BaselineType::Baseline6 => "Baseline6",
            BaselineType::Baseline7 => "Baseline7",
            BaselineType::Baseline8 => "Baseline8",
            BaselineType::Baseline9 => "Baseline9",
            BaselineType::Baseline10 => "Baseline10",
            BaselineType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the booking type of a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BookingType {
    Committed,
    Proposed,
    Undefined,
}

impl std::fmt::Display for BookingType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            BookingType::Committed => "Committed",
            BookingType::Proposed => "Proposed",
            BookingType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies project calculation mode. None: Project dates and costs are not recalculated in this mode. Automatic mode: Project dates and costs are recalculated when using this mode. Manual mode: Only necessary fields are recalculated in this mode, for example Uids and Ids of objects
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalculationMode {
    None,
    Automatic,
    Manual,
}

impl std::fmt::Display for CalculationMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            CalculationMode::None => "None",
            CalculationMode::Automatic => "Automatic",
            CalculationMode::Manual => "Manual",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the calculation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalculationType {
    None,
    Lookup,
    Rollup,
    Calculation,
}

impl std::fmt::Display for CalculationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            CalculationType::None => "None",
            CalculationType::Lookup => "Lookup",
            CalculationType::Rollup => "Rollup",
            CalculationType::Calculation => "Calculation",
        };
        write!(f, "{}", value)
    }
}

/// Represents a calendar used in a project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Calendar {
    /// Gets calendar's Guid.
    #[serde(
        rename = "guid",
        alias = "Guid",
        skip_serializing_if = "Option::is_none"
    )]
    pub guid: Option<String>,
    /// The name of the calendar.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// The unique identifier of the calendar.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// The collection of weekdays that defines the calendar.
    #[serde(
        rename = "days",
        alias = "Days",
        skip_serializing_if = "Option::is_none"
    )]
    pub days: Option<Vec<WeekDay>>,
    /// Determines whether the calendar is a base calendar.
    #[serde(
        rename = "isBaseCalendar",
        alias = "IsBaseCalendar",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_base_calendar: Option<bool>,
    /// The base calendar on which this calendar depends. Only applicable if the calendar is not a base calendar.
    #[serde(
        rename = "baseCalendar",
        alias = "BaseCalendar",
        skip_serializing_if = "Option::is_none"
    )]
    pub base_calendar: Option<Box<Calendar>>,
    /// Specifies whether the calendar is a baseline calendar.
    #[serde(
        rename = "isBaselineCalendar",
        alias = "IsBaselineCalendar",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_baseline_calendar: Option<bool>,
}

/// Represent exceptional time periods in a calendar.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarException {
    /// Index of the current item in the collection of calendar's exceptions.
    #[serde(
        rename = "index",
        alias = "Index",
        skip_serializing_if = "Option::is_none"
    )]
    pub index: Option<i32>,
    /// Determines whether the range of recurrence is defined by entering a number of occurrences. False specifies that the range of recurrence is defined by entering a finish date.
    #[serde(
        rename = "enteredByOccurrences",
        alias = "EnteredByOccurrences",
        skip_serializing_if = "Option::is_none"
    )]
    pub entered_by_occurrences: Option<bool>,
    /// The beginning of the exception time.
    #[serde(
        rename = "fromDate",
        alias = "FromDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub from_date: Option<chrono::NaiveDateTime>,
    /// The end of the exception time.
    #[serde(
        rename = "toDate",
        alias = "ToDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub to_date: Option<chrono::NaiveDateTime>,
    /// The number of occurrences for which the calendar exception is valid.
    #[serde(
        rename = "occurrences",
        alias = "Occurrences",
        skip_serializing_if = "Option::is_none"
    )]
    pub occurrences: Option<i32>,
    /// The name of the exception.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// The exception type.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<CalendarExceptionType>,
    /// The period of recurrence for the exception.
    #[serde(
        rename = "period",
        alias = "Period",
        skip_serializing_if = "Option::is_none"
    )]
    pub period: Option<i32>,
    /// The days of the week on which the exception is valid.
    #[serde(
        rename = "daysOfWeek",
        alias = "DaysOfWeek",
        skip_serializing_if = "Option::is_none"
    )]
    pub days_of_week: Option<Vec<DayType>>,
    /// The month item for which an exception recurrence is scheduled.
    #[serde(
        rename = "monthItem",
        alias = "MonthItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub month_item: Option<MonthItemType>,
    /// The position of a month item within a month.
    #[serde(
        rename = "monthPosition",
        alias = "MonthPosition",
        skip_serializing_if = "Option::is_none"
    )]
    pub month_position: Option<MonthPosition>,
    /// The month for which an exception recurrence is scheduled.
    #[serde(
        rename = "month",
        alias = "Month",
        skip_serializing_if = "Option::is_none"
    )]
    pub month: Option<Month>,
    /// The day of a month on which an exception recurrence is scheduled.
    #[serde(
        rename = "monthDay",
        alias = "MonthDay",
        skip_serializing_if = "Option::is_none"
    )]
    pub month_day: Option<i32>,
    /// Determines whether the specified date or day type is working.
    #[serde(
        rename = "dayWorking",
        alias = "DayWorking",
        skip_serializing_if = "Option::is_none"
    )]
    pub day_working: Option<bool>,
    /// The collection of working times that defines the time worked on the weekday. At least one working time must present, and there can't be more than five.
    #[serde(
        rename = "workingTimes",
        alias = "WorkingTimes",
        skip_serializing_if = "Option::is_none"
    )]
    pub working_times: Option<Vec<WorkingTime>>,
}

/// Specifies the calendar exception type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalendarExceptionType {
    Daily,
    YearlyByDay,
    YearlyByPosition,
    MonthlyByDay,
    MonthlyByPosition,
    Weekly,
    ByDayCount,
    ByWeekDayCount,
    NoExceptionType,
}

impl std::fmt::Display for CalendarExceptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            CalendarExceptionType::Daily => "Daily",
            CalendarExceptionType::YearlyByDay => "YearlyByDay",
            CalendarExceptionType::YearlyByPosition => "YearlyByPosition",
            CalendarExceptionType::MonthlyByDay => "MonthlyByDay",
            CalendarExceptionType::MonthlyByPosition => "MonthlyByPosition",
            CalendarExceptionType::Weekly => "Weekly",
            CalendarExceptionType::ByDayCount => "ByDayCount",
            CalendarExceptionType::ByWeekDayCount => "ByWeekDayCount",
            CalendarExceptionType::NoExceptionType => "NoExceptionType",
        };
        write!(f, "{}", value)
    }
}

/// CalendarExceptions response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarExceptionsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "calendarExceptions",
        alias = "CalendarExceptions",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar_exceptions: Option<Vec<CalendarException>>,
}

/// Represents a project calendar's brief info.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}

/// TaskItem response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarItemResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// CalendarItem DTO.
    #[serde(
        rename = "calendarItem",
        alias = "CalendarItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar_item: Option<CalendarItem>,
}

/// CalendarItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "list",
        alias = "List",
        skip_serializing_if = "Option::is_none"
    )]
    pub list: Option<Vec<CalendarItem>>,
}

/// CalendarItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "calendars",
        alias = "Calendars",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendars: Option<CalendarItems>,
}

/// Task response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Calendar DTO.
    #[serde(
        rename = "calendar",
        alias = "Calendar",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar: Option<Calendar>,
}

/// CalendarWorkWeeks response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CalendarWorkWeeksResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "calendarWorkWeeks",
        alias = "CalendarWorkWeeks",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar_work_weeks: Option<Vec<WorkWeek>>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Colors {
    MediumAquamarine,
    MediumBlue,
    MediumOrchid,
    MediumPurple,
    MediumSeaGreen,
    MediumSlateBlue,
    MediumSpringGreen,
    Maroon,
    MediumTurquoise,
    MidnightBlue,
    MintCream,
    MistyRose,
    Moccasin,
    NavajoWhite,
    Navy,
    OldLace,
    MediumVioletRed,
    Magenta,
    Linen,
    LimeGreen,
    LavenderBlush,
    LawnGreen,
    LemonChiffon,
    LightBlue,
    LightCoral,
    LightCyan,
    LightGoldenrodYellow,
    LightGray,
    LightGreen,
    LightPink,
    LightSalmon,
    LightSeaGreen,
    LightSkyBlue,
    LightSlateGray,
    LightSteelBlue,
    LightYellow,
    Lime,
    Olive,
    OliveDrab,
    Orange,
    OrangeRed,
    Silver,
    SkyBlue,
    SlateBlue,
    SlateGray,
    Snow,
    SpringGreen,
    SteelBlue,
    Tan,
    Teal,
    Thistle,
    Tomato,
    Transparent,
    Turquoise,
    Violet,
    Wheat,
    White,
    WhiteSmoke,
    Sienna,
    Lavender,
    SeaShell,
    SandyBrown,
    Orchid,
    PaleGoldenrod,
    PaleGreen,
    PaleTurquoise,
    PaleVioletRed,
    PapayaWhip,
    PeachPuff,
    Peru,
    Pink,
    Plum,
    PowderBlue,
    Purple,
    Red,
    RosyBrown,
    RoyalBlue,
    SaddleBrown,
    Salmon,
    SeaGreen,
    Yellow,
    Khaki,
    Cyan,
    DarkMagenta,
    DarkKhaki,
    DarkGreen,
    DarkGray,
    DarkGoldenrod,
    DarkCyan,
    DarkBlue,
    Ivory,
    Crimson,
    Cornsilk,
    CornflowerBlue,
    Coral,
    Chocolate,
    DarkOliveGreen,
    Chartreuse,
    BurlyWood,
    Brown,
    BlueViolet,
    Blue,
    BlanchedAlmond,
    Black,
    Bisque,
    Beige,
    Azure,
    Aquamarine,
    Aqua,
    AntiqueWhite,
    AliceBlue,
    CadetBlue,
    DarkOrange,
    YellowGreen,
    DarkRed,
    Indigo,
    IndianRed,
    DarkOrchid,
    Honeydew,
    GreenYellow,
    Green,
    Gray,
    Goldenrod,
    Gold,
    GhostWhite,
    Gainsboro,
    Fuchsia,
    ForestGreen,
    HotPink,
    Firebrick,
    FloralWhite,
    DodgerBlue,
    DimGray,
    DeepSkyBlue,
    DeepPink,
    DarkViolet,
    DarkTurquoise,
    DarkSlateGray,
    DarkSlateBlue,
    DarkSeaGreen,
    DarkSalmon,
}

impl std::fmt::Display for Colors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Colors::MediumAquamarine => "MediumAquamarine",
            Colors::MediumBlue => "MediumBlue",
            Colors::MediumOrchid => "MediumOrchid",
            Colors::MediumPurple => "MediumPurple",
            Colors::MediumSeaGreen => "MediumSeaGreen",
            Colors::MediumSlateBlue => "MediumSlateBlue",
            Colors::MediumSpringGreen => "MediumSpringGreen",
            Colors::Maroon => "Maroon",
            Colors::MediumTurquoise => "MediumTurquoise",
            Colors::MidnightBlue => "MidnightBlue",
            Colors::MintCream => "MintCream",
            Colors::MistyRose => "MistyRose",
            Colors::Moccasin => "Moccasin",
            Colors::NavajoWhite => "NavajoWhite",
            Colors::Navy => "Navy",
            Colors::OldLace => "OldLace",
            Colors::MediumVioletRed => "MediumVioletRed",
            Colors::Magenta => "Magenta",
            Colors::Linen => "Linen",
            Colors::LimeGreen => "LimeGreen",
            Colors::LavenderBlush => "LavenderBlush",
            Colors::LawnGreen => "LawnGreen",
            Colors::LemonChiffon => "LemonChiffon",
            Colors::LightBlue => "LightBlue",
            Colors::LightCoral => "LightCoral",
            Colors::LightCyan => "LightCyan",
            Colors::LightGoldenrodYellow => "LightGoldenrodYellow",
            Colors::LightGray => "LightGray",
            Colors::LightGreen => "LightGreen",
            Colors::LightPink => "LightPink",
            Colors::LightSalmon => "LightSalmon",
            Colors::LightSeaGreen => "LightSeaGreen",
            Colors::LightSkyBlue => "LightSkyBlue",
            Colors::LightSlateGray => "LightSlateGray",
            Colors::LightSteelBlue => "LightSteelBlue",
            Colors::LightYellow => "LightYellow",
            Colors::Lime => "Lime",
            Colors::Olive => "Olive",
            Colors::OliveDrab => "OliveDrab",
            Colors::Orange => "Orange",
            Colors::OrangeRed => "OrangeRed",
            Colors::Silver => "Silver",
            Colors::SkyBlue => "SkyBlue",
            Colors::SlateBlue => "SlateBlue",
            Colors::SlateGray => "SlateGray",
            Colors::Snow => "Snow",
            Colors::SpringGreen => "SpringGreen",
            Colors::SteelBlue => "SteelBlue",
            Colors::Tan => "Tan",
            Colors::Teal => "Teal",
            Colors::Thistle => "Thistle",
            Colors::Tomato => "Tomato",
            Colors::Transparent => "Transparent",
            Colors::Turquoise => "Turquoise",
            Colors::Violet => "Violet",
            Colors::Wheat => "Wheat",
            Colors::White => "White",
            Colors::WhiteSmoke => "WhiteSmoke",
            Colors::Sienna => "Sienna",
            Colors::Lavender => "Lavender",
            Colors::SeaShell => "SeaShell",
            Colors::SandyBrown => "SandyBrown",
            Colors::Orchid => "Orchid",
            Colors::PaleGoldenrod => "PaleGoldenrod",
            Colors::PaleGreen => "PaleGreen",
            Colors::PaleTurquoise => "PaleTurquoise",
            Colors::PaleVioletRed => "PaleVioletRed",
            Colors::PapayaWhip => "PapayaWhip",
            Colors::PeachPuff => "PeachPuff",
            Colors::Peru => "Peru",
            Colors::Pink => "Pink",
            Colors::Plum => "Plum",
            Colors::PowderBlue => "PowderBlue",
            Colors::Purple => "Purple",
            Colors::Red => "Red",
            Colors::RosyBrown => "RosyBrown",
            Colors::RoyalBlue => "RoyalBlue",
            Colors::SaddleBrown => "SaddleBrown",
            Colors::Salmon => "Salmon",
            Colors::SeaGreen => "SeaGreen",
            Colors::Yellow => "Yellow",
            Colors::Khaki => "Khaki",
            Colors::Cyan => "Cyan",
            Colors::DarkMagenta => "DarkMagenta",
            Colors::DarkKhaki => "DarkKhaki",
            Colors::DarkGreen => "DarkGreen",
            Colors::DarkGray => "DarkGray",
            Colors::DarkGoldenrod => "DarkGoldenrod",
            Colors::DarkCyan => "DarkCyan",
            Colors::DarkBlue => "DarkBlue",
            Colors::Ivory => "Ivory",
            Colors::Crimson => "Crimson",
            Colors::Cornsilk => "Cornsilk",
            Colors::CornflowerBlue => "CornflowerBlue",
            Colors::Coral => "Coral",
            Colors::Chocolate => "Chocolate",
            Colors::DarkOliveGreen => "DarkOliveGreen",
            Colors::Chartreuse => "Chartreuse",
            Colors::BurlyWood => "BurlyWood",
            Colors::Brown => "Brown",
            Colors::BlueViolet => "BlueViolet",
            Colors::Blue => "Blue",
            Colors::BlanchedAlmond => "BlanchedAlmond",
            Colors::Black => "Black",
            Colors::Bisque => "Bisque",
            Colors::Beige => "Beige",
            Colors::Azure => "Azure",
            Colors::Aquamarine => "Aquamarine",
            Colors::Aqua => "Aqua",
            Colors::AntiqueWhite => "AntiqueWhite",
            Colors::AliceBlue => "AliceBlue",
            Colors::CadetBlue => "CadetBlue",
            Colors::DarkOrange => "DarkOrange",
            Colors::YellowGreen => "YellowGreen",
            Colors::DarkRed => "DarkRed",
            Colors::Indigo => "Indigo",
            Colors::IndianRed => "IndianRed",
            Colors::DarkOrchid => "DarkOrchid",
            Colors::Honeydew => "Honeydew",
            Colors::GreenYellow => "GreenYellow",
            Colors::Green => "Green",
            Colors::Gray => "Gray",
            Colors::Goldenrod => "Goldenrod",
            Colors::Gold => "Gold",
            Colors::GhostWhite => "GhostWhite",
            Colors::Gainsboro => "Gainsboro",
            Colors::Fuchsia => "Fuchsia",
            Colors::ForestGreen => "ForestGreen",
            Colors::HotPink => "HotPink",
            Colors::Firebrick => "Firebrick",
            Colors::FloralWhite => "FloralWhite",
            Colors::DodgerBlue => "DodgerBlue",
            Colors::DimGray => "DimGray",
            Colors::DeepSkyBlue => "DeepSkyBlue",
            Colors::DeepPink => "DeepPink",
            Colors::DarkViolet => "DarkViolet",
            Colors::DarkTurquoise => "DarkTurquoise",
            Colors::DarkSlateGray => "DarkSlateGray",
            Colors::DarkSlateBlue => "DarkSlateBlue",
            Colors::DarkSeaGreen => "DarkSeaGreen",
            Colors::DarkSalmon => "DarkSalmon",
        };
        write!(f, "{}", value)
    }
}

/// Specifies supported confidence levels used in risk analysis that correspond to  the percentage of the time the actual values will be within optimistic and pessimistic estimates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConfidenceLevel {
    CL75,
    CL85,
    CL90,
    CL95,
    CL99,
}

impl std::fmt::Display for ConfidenceLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ConfidenceLevel::CL75 => "CL75",
            ConfidenceLevel::CL85 => "CL85",
            ConfidenceLevel::CL90 => "CL90",
            ConfidenceLevel::CL95 => "CL95",
            ConfidenceLevel::CL99 => "CL99",
        };
        write!(f, "{}", value)
    }
}

/// Specifies a constraint type for a project task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConstraintType {
    AsSoonAsPossible,
    AsLateAsPossible,
    MustStartOn,
    MustFinishOn,
    StartNoEarlierThan,
    StartNoLaterThan,
    FinishNoEarlierThan,
    FinishNoLaterThan,
    Undefined,
}

impl std::fmt::Display for ConstraintType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ConstraintType::AsSoonAsPossible => "AsSoonAsPossible",
            ConstraintType::AsLateAsPossible => "AsLateAsPossible",
            ConstraintType::MustStartOn => "MustStartOn",
            ConstraintType::MustFinishOn => "MustFinishOn",
            ConstraintType::StartNoEarlierThan => "StartNoEarlierThan",
            ConstraintType::StartNoLaterThan => "StartNoLaterThan",
            ConstraintType::FinishNoEarlierThan => "FinishNoEarlierThan",
            ConstraintType::FinishNoLaterThan => "FinishNoLaterThan",
            ConstraintType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the type of an accrual cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CostAccrualType {
    Start,
    Prorated,
    End,
    Invalid,
    Undefined,
}

impl std::fmt::Display for CostAccrualType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            CostAccrualType::Start => "Start",
            CostAccrualType::Prorated => "Prorated",
            CostAccrualType::End => "End",
            CostAccrualType::Invalid => "Invalid",
            CostAccrualType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Represents the body of a request that creates a new VBA module.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateVbaModuleRequest {
    /// Gets or sets the name of the VBA module to create.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Gets or sets the type of the VBA module to create. Only ProceduralModule and ClassModule can be created; other values are rejected.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<VbaModuleType>,
    /// Gets or sets the source code to store in the new VBA module.
    #[serde(
        rename = "sourceCode",
        alias = "SourceCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_code: Option<String>,
}

/// Specifies the type of a custom field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CustomFieldType {
    Null,
    Cost,
    Date,
    Duration,
    Finish,
    Flag,
    Number,
    Start,
    Text,
    OutlineCode,
    RBS,
}

impl std::fmt::Display for CustomFieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            CustomFieldType::Null => "Null",
            CustomFieldType::Cost => "Cost",
            CustomFieldType::Date => "Date",
            CustomFieldType::Duration => "Duration",
            CustomFieldType::Finish => "Finish",
            CustomFieldType::Flag => "Flag",
            CustomFieldType::Number => "Number",
            CustomFieldType::Start => "Start",
            CustomFieldType::Text => "Text",
            CustomFieldType::OutlineCode => "OutlineCode",
            CustomFieldType::RBS => "RBS",
        };
        write!(f, "{}", value)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DayOfWeek {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl std::fmt::Display for DayOfWeek {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            DayOfWeek::Sunday => "Sunday",
            DayOfWeek::Monday => "Monday",
            DayOfWeek::Tuesday => "Tuesday",
            DayOfWeek::Wednesday => "Wednesday",
            DayOfWeek::Thursday => "Thursday",
            DayOfWeek::Friday => "Friday",
            DayOfWeek::Saturday => "Saturday",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the day of a week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DayType {
    Exception,
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl std::fmt::Display for DayType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            DayType::Exception => "Exception",
            DayType::Sunday => "Sunday",
            DayType::Monday => "Monday",
            DayType::Tuesday => "Tuesday",
            DayType::Wednesday => "Wednesday",
            DayType::Thursday => "Thursday",
            DayType::Friday => "Friday",
            DayType::Saturday => "Saturday",
        };
        write!(f, "{}", value)
    }
}

/// Class for disc space information.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DiscUsage {
    /// Application used disc space.
    #[serde(
        rename = "usedSize",
        alias = "UsedSize",
        skip_serializing_if = "Option::is_none"
    )]
    pub used_size: Option<i64>,
    /// Total disc space.
    #[serde(
        rename = "totalSize",
        alias = "TotalSize",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_size: Option<i64>,
}

/// Collection of document properties.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DocumentProperties {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "list",
        alias = "List",
        skip_serializing_if = "Option::is_none"
    )]
    pub list: Option<Vec<DocumentProperty>>,
}

/// DocumentPropertiesResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DocumentPropertiesResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// DocumentProperties response.
    #[serde(
        rename = "properties",
        alias = "Properties",
        skip_serializing_if = "Option::is_none"
    )]
    pub properties: Option<DocumentProperties>,
}

/// Represents project document's property.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DocumentProperty {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    /// Name of the document property.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// String value of the document property.
    #[serde(
        rename = "value",
        alias = "Value",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<String>,
}

/// DocumentPropertyResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DocumentPropertyResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// DocumentProperties response.
    #[serde(
        rename = "property",
        alias = "Property",
        skip_serializing_if = "Option::is_none"
    )]
    pub property: Option<DocumentProperty>,
}

/// Represents a duration value.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Duration {
    /// Gets or sets the time interval of duration.
    #[serde(
        rename = "timeSpan",
        alias = "TimeSpan",
        skip_serializing_if = "Option::is_none"
    )]
    pub time_span: Option<String>,
    /// Gets or sets the time units which will be used to display duration in MS Project.
    #[serde(
        rename = "timeUnit",
        alias = "TimeUnit",
        skip_serializing_if = "Option::is_none"
    )]
    pub time_unit: Option<TimeUnitType>,
}

/// Specifies the method used for calculating earned value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EarnedValueMethodType {
    PercentComplete,
    PhysicalPercentComplete,
    Undefined,
}

impl std::fmt::Display for EarnedValueMethodType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            EarnedValueMethodType::PercentComplete => "PercentComplete",
            EarnedValueMethodType::PhysicalPercentComplete => "PhysicalPercentComplete",
            EarnedValueMethodType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the type of an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ElementType {
    Null,
    Task,
    Resource,
}

impl std::fmt::Display for ElementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ElementType::Null => "Null",
            ElementType::Task => "Task",
            ElementType::Resource => "Resource",
        };
        write!(f, "{}", value)
    }
}

/// Error
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Error {
    /// Code             
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<String>,
    /// Message             
    #[serde(
        rename = "message",
        alias = "Message",
        skip_serializing_if = "Option::is_none"
    )]
    pub message: Option<String>,
    /// Description             
    #[serde(
        rename = "description",
        alias = "Description",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// Inner Error             
    #[serde(
        rename = "innerError",
        alias = "InnerError",
        skip_serializing_if = "Option::is_none"
    )]
    pub inner_error: Option<ErrorDetails>,
}

/// The error details
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ErrorDetails {
    /// The request id
    #[serde(
        rename = "requestId",
        alias = "RequestId",
        skip_serializing_if = "Option::is_none"
    )]
    pub request_id: Option<String>,
    /// Date
    #[serde(
        rename = "date",
        alias = "Date",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub date: Option<chrono::NaiveDateTime>,
}

/// Represents extended attribute.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttribute {
    /// Gets or sets the id of a field.
    #[serde(
        rename = "fieldId",
        alias = "FieldId",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_id: Option<String>,
    /// Gets the type of a custom field.
    #[serde(
        rename = "attributeType",
        alias = "AttributeType",
        skip_serializing_if = "Option::is_none"
    )]
    pub attribute_type: Option<CustomFieldType>,
    /// Gets or sets the guid of a value.
    #[serde(
        rename = "valueGuid",
        alias = "ValueGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub value_guid: Option<String>,
    /// Gets or sets Id of the lookup value (if value is lookup value)
    #[serde(
        rename = "lookupValueId",
        alias = "LookupValueId",
        skip_serializing_if = "Option::is_none"
    )]
    pub lookup_value_id: Option<i32>,
    /// Gets or sets value for attributes with 'Duration' type.
    #[serde(
        rename = "durationValue",
        alias = "DurationValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_value: Option<Duration>,
    /// Gets or sets a value for attributes with numeric types (Cost, Number).
    #[serde(
        rename = "numericValue",
        alias = "NumericValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub numeric_value: Option<f32>,
    /// Gets or sets a value for attributes with date types (Date, Start, Finish).
    #[serde(
        rename = "dateValue",
        alias = "DateValue",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub date_value: Option<chrono::NaiveDateTime>,
    /// Gets or sets a value indicating whether a flag is set for an attribute with 'Flag' type.
    #[serde(
        rename = "flagValue",
        alias = "FlagValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub flag_value: Option<bool>,
    /// Gets or sets a value for attributes with 'Text' type.
    #[serde(
        rename = "textValue",
        alias = "TextValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub text_value: Option<String>,
    /// Gets whether calculation of extended attribute's value resulted in an error.             
    #[serde(
        rename = "isErrorValue",
        alias = "IsErrorValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_error_value: Option<bool>,
}

/// Extended attribute definition's brief into.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttributeDefinition {
    /// Corresponds to the Pid of a custom field.
    #[serde(
        rename = "fieldId",
        alias = "FieldId",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_id: Option<String>,
    /// The name of a custom field.
    #[serde(
        rename = "fieldName",
        alias = "FieldName",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_name: Option<String>,
    /// The type of a custom field.
    #[serde(
        rename = "cfType",
        alias = "CfType",
        skip_serializing_if = "Option::is_none"
    )]
    pub cf_type: Option<CustomFieldType>,
    /// The Guid of a custom field.
    #[serde(
        rename = "guid",
        alias = "Guid",
        skip_serializing_if = "Option::is_none"
    )]
    pub guid: Option<String>,
    /// Determines whether the extended attribute is associated with a task or a resource
    #[serde(
        rename = "elementType",
        alias = "ElementType",
        skip_serializing_if = "Option::is_none"
    )]
    pub element_type: Option<ElementType>,
    /// The maximum number of values you can set in a picklist.
    #[serde(
        rename = "maxMultiValues",
        alias = "MaxMultiValues",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_multi_values: Option<i32>,
    /// Determines whether a custom field is user defined.
    #[serde(
        rename = "userDef",
        alias = "UserDef",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_def: Option<bool>,
    /// The alias of a custom field.
    #[serde(
        rename = "alias",
        alias = "Alias",
        skip_serializing_if = "Option::is_none"
    )]
    pub alias: Option<String>,
    /// The secondary Pid of a custom field.
    #[serde(
        rename = "secondaryPid",
        alias = "SecondaryPid",
        skip_serializing_if = "Option::is_none"
    )]
    pub secondary_pid: Option<String>,
    /// Determines whether an automatic rolldown to assignments is enabled.
    #[serde(
        rename = "autoRollDown",
        alias = "AutoRollDown",
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_roll_down: Option<bool>,
    /// The Guid of the default lookup table entry.
    #[serde(
        rename = "defaultGuid",
        alias = "DefaultGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_guid: Option<String>,
    /// The Guid of the lookup table associated with a custom field.
    #[serde(
        rename = "lookupUid",
        alias = "LookupUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub lookup_uid: Option<String>,
    /// The phonetic pronunciation of the alias of a custom field.
    #[serde(
        rename = "phoneticsAlias",
        alias = "PhoneticsAlias",
        skip_serializing_if = "Option::is_none"
    )]
    pub phonetics_alias: Option<String>,
    /// The way rollups are calculated.
    #[serde(
        rename = "rollupType",
        alias = "RollupType",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollup_type: Option<RollupType>,
    /// Determines whether rollups are calculated for a task and group summary rows.
    #[serde(
        rename = "calculationType",
        alias = "CalculationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub calculation_type: Option<CalculationType>,
    /// Gets or sets the type of calculation of the custom attribute's value for summary rows.
    #[serde(
        rename = "summaryRowsCalculationType",
        alias = "SummaryRowsCalculationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub summary_rows_calculation_type: Option<SummaryRowsCalculationType>,
    /// The formula that Microsoft Project uses to populate a custom task field.
    #[serde(
        rename = "formula",
        alias = "Formula",
        skip_serializing_if = "Option::is_none"
    )]
    pub formula: Option<String>,
    /// Determines whether only values in the list are allowed in a file.
    #[serde(
        rename = "restrictValues",
        alias = "RestrictValues",
        skip_serializing_if = "Option::is_none"
    )]
    pub restrict_values: Option<bool>,
    /// The way value lists are sorted. Values are: 0=Descending, 1=Ascending.
    #[serde(
        rename = "valuelistSortOrder",
        alias = "ValuelistSortOrder",
        skip_serializing_if = "Option::is_none"
    )]
    pub valuelist_sort_order: Option<i32>,
    /// Determines whether new values added to a project are automatically added to the list.
    #[serde(
        rename = "appendNewValues",
        alias = "AppendNewValues",
        skip_serializing_if = "Option::is_none"
    )]
    pub append_new_values: Option<bool>,
    /// The default value in the list.
    #[serde(
        rename = "default",
        alias = "Default",
        skip_serializing_if = "Option::is_none"
    )]
    pub default: Option<String>,
    /// Returns list of Extended Attribute Values.
    #[serde(
        rename = "valueList",
        alias = "ValueList",
        skip_serializing_if = "Option::is_none"
    )]
    pub value_list: Option<Vec<Value>>,
    /// Secondary guid of extended attribute.
    #[serde(
        rename = "secondaryGuid",
        alias = "SecondaryGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub secondary_guid: Option<String>,
}

/// ExtendedAttributeItem model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttributeItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "index",
        alias = "Index",
        skip_serializing_if = "Option::is_none"
    )]
    pub index: Option<i32>,
    #[serde(
        rename = "fieldName",
        alias = "FieldName",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_name: Option<String>,
    #[serde(
        rename = "alias",
        alias = "Alias",
        skip_serializing_if = "Option::is_none"
    )]
    pub alias: Option<String>,
    #[serde(
        rename = "fieldId",
        alias = "FieldId",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_id: Option<String>,
}

/// ExtendedAttributeItemResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttributeItemResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Extended attribute definition info.
    #[serde(
        rename = "extendedAttribute",
        alias = "ExtendedAttribute",
        skip_serializing_if = "Option::is_none"
    )]
    pub extended_attribute: Option<ExtendedAttributeItem>,
}

/// ExtendedAttributeItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttributeItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "list",
        alias = "List",
        skip_serializing_if = "Option::is_none"
    )]
    pub list: Option<Vec<ExtendedAttributeItem>>,
}

/// ExtendedAttributeItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttributeItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "extendedAttributes",
        alias = "ExtendedAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    pub extended_attributes: Option<ExtendedAttributeItems>,
}

/// ExtendedAttributeResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtendedAttributeResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Extended attribute definition.
    #[serde(
        rename = "extendedAttribute",
        alias = "ExtendedAttribute",
        skip_serializing_if = "Option::is_none"
    )]
    pub extended_attribute: Option<ExtendedAttributeDefinition>,
}

/// Specifies a field in the Microsoft Office Project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Field {
    Undefined,
    TaskWork,
    TaskBaselineWork,
    TaskActualWork,
    TaskWorkVariance,
    TaskRemainingWork,
    TaskCost,
    TaskBaselineCost,
    TaskActualCost,
    TaskFixedCost,
    TaskCostVariance,
    TaskRemainingCost,
    TaskBCWP,
    TaskBCWS,
    TaskSV,
    TaskName,
    TaskNotes,
    TaskWBS,
    TaskConstraintType,
    TaskConstraintDate,
    TaskCritical,
    TaskLevelDelay,
    TaskFreeSlack,
    TaskTotalSlack,
    TaskID,
    TaskMilestone,
    TaskPriority,
    TaskSubproject,
    TaskBaselineDuration,
    TaskActualDuration,
    TaskDuration,
    TaskDurationVariance,
    TaskRemainingDuration,
    TaskPercentComplete,
    TaskPercentWorkComplete,
    TaskFixedDuration,
    TaskStart,
    TaskFinish,
    TaskEarlyStart,
    TaskEarlyFinish,
    TaskLateStart,
    TaskLateFinish,
    TaskActualStart,
    TaskActualFinish,
    TaskBaselineStart,
    TaskBaselineFinish,
    TaskStartVariance,
    TaskFinishVariance,
    TaskPredecessors,
    TaskSuccessors,
    TaskResourceNames,
    TaskResourceInitials,
    TaskText1,
    TaskStart1,
    TaskFinish1,
    TaskText2,
    TaskStart2,
    TaskFinish2,
    TaskText3,
    TaskStart3,
    TaskFinish3,
    TaskText4,
    TaskStart4,
    TaskFinish4,
    TaskText5,
    TaskStart5,
    TaskFinish5,
    TaskText6,
    TaskText7,
    TaskText8,
    TaskText9,
    TaskText10,
    TaskMarked,
    TaskFlag1,
    TaskFlag2,
    TaskFlag3,
    TaskFlag4,
    TaskFlag5,
    TaskFlag6,
    TaskFlag7,
    TaskFlag8,
    TaskFlag9,
    TaskFlag10,
    TaskRollup,
    TaskCV,
    TaskProject,
    TaskOutlineLevel,
    TaskUniqueID,
    TaskNumber1,
    TaskNumber2,
    TaskNumber3,
    TaskNumber4,
    TaskNumber5,
    TaskSummary,
    TaskCreated,
    TaskSheetNotes,
    TaskUniquePredecessors,
    TaskUniqueSuccessors,
    TaskObjects,
    TaskLinkedFields,
    TaskResume,
    TaskStop,
    TaskResumeNoEarlierThan,
    TaskOutlineNumber,
    TaskDuration1,
    TaskDuration2,
    TaskDuration3,
    TaskCost1,
    TaskCost2,
    TaskCost3,
    TaskHideBar,
    TaskConfirmed,
    TaskUpdateNeeded,
    TaskContact,
    TaskResourceGroup,
    TaskCompleteThrough,
    TaskACWP,
    TaskType,
    TaskRecurring,
    TaskEffortDriven,
    TaskParentTask,
    TaskOvertimeWork,
    TaskActualOvertimeWork,
    TaskRemainingOvertimeWork,
    TaskRegularWork,
    TaskOvertimeCost,
    TaskActualOvertimeCost,
    TaskRemainingOvertimeCost,
    TaskFixedCostAccrual,
    TaskIndicators,
    TaskHyperlinkId,
    TaskHyperlink,
    TaskHyperlinkAddress,
    TaskHyperlinkSubAddress,
    TaskHyperlinkHref,
    TaskIsAssignment,
    TaskOverallocated,
    TaskExternalTask,
    TaskSubprojectReadOnly,
    TaskResponsePending,
    TaskTeamStatusPending,
    TaskLevelCanSplit,
    TaskLevelAssignments,
    TaskWorkContour,
    TaskCost4,
    TaskCost5,
    TaskCost6,
    TaskCost7,
    TaskCost8,
    TaskCost9,
    TaskCost10,
    TaskDate1,
    TaskDate2,
    TaskDate3,
    TaskDate4,
    TaskDate5,
    TaskDate6,
    TaskDate7,
    TaskDate8,
    TaskDate9,
    TaskDate10,
    TaskDuration4,
    TaskDuration5,
    TaskDuration6,
    TaskDuration7,
    TaskDuration8,
    TaskDuration9,
    TaskDuration10,
    TaskStart6,
    TaskFinish6,
    TaskStart7,
    TaskFinish7,
    TaskStart8,
    TaskFinish8,
    TaskStart9,
    TaskFinish9,
    TaskStart10,
    TaskFinish10,
    TaskFlag11,
    TaskFlag12,
    TaskFlag13,
    TaskFlag14,
    TaskFlag15,
    TaskFlag16,
    TaskFlag17,
    TaskFlag18,
    TaskFlag19,
    TaskFlag20,
    TaskNumber6,
    TaskNumber7,
    TaskNumber8,
    TaskNumber9,
    TaskNumber10,
    TaskNumber11,
    TaskNumber12,
    TaskNumber13,
    TaskNumber14,
    TaskNumber15,
    TaskNumber16,
    TaskNumber17,
    TaskNumber18,
    TaskNumber19,
    TaskNumber20,
    TaskText11,
    TaskText12,
    TaskText13,
    TaskText14,
    TaskText15,
    TaskText16,
    TaskText17,
    TaskText18,
    TaskText19,
    TaskText20,
    TaskText21,
    TaskText22,
    TaskText23,
    TaskText24,
    TaskText25,
    TaskText26,
    TaskText27,
    TaskText28,
    TaskText29,
    TaskText30,
    TaskResourcePhonetics,
    TaskIndex,
    TaskAssignmentDelay,
    TaskAssignmentUnits,
    TaskCostRateTable,
    TaskPreleveledStart,
    TaskPreleveledFinish,
    TaskEstimated,
    TaskIgnoreResourceCalendar,
    TaskCalendar,
    TaskDuration1Estimated,
    TaskDuration2Estimated,
    TaskDuration3Estimated,
    TaskDuration4Estimated,
    TaskDuration5Estimated,
    TaskDuration6Estimated,
    TaskDuration7Estimated,
    TaskDuration8Estimated,
    TaskDuration9Estimated,
    TaskDuration10Estimated,
    TaskBaselineDurationEstimated,
    TaskOutlineCode1,
    TaskOutlineCode2,
    TaskOutlineCode3,
    TaskOutlineCode4,
    TaskOutlineCode5,
    TaskOutlineCode6,
    TaskOutlineCode7,
    TaskOutlineCode8,
    TaskOutlineCode9,
    TaskOutlineCode10,
    TaskDeadline,
    TaskStartSlack,
    TaskFinishSlack,
    TaskVAC,
    TaskGroupBySummary,
    TaskWBSPredecessors,
    TaskWBSSuccessors,
    TaskResourceType,
    TaskHyperlinkScreenTip,
    TaskBaseLineFixedCost,
    TaskBaseline1Start,
    TaskBaseline1Finish,
    TaskBaseline1Cost,
    TaskBaseline1Work,
    TaskBaseline1Duration,
    TaskBaseline2Start,
    TaskBaseline2Finish,
    TaskBaseline2Cost,
    TaskBaseline2Work,
    TaskBaseline2Duration,
    TaskBaseline3Start,
    TaskBaseline3Finish,
    TaskBaseline3Cost,
    TaskBaseline3Work,
    TaskBaseline3Duration,
    TaskBaseline4Start,
    TaskBaseline4Finish,
    TaskBaseline4Cost,
    TaskBaseline4Work,
    TaskBaseline4Duration,
    TaskBaseline5Start,
    TaskBaseline5Finish,
    TaskBaseline5Cost,
    TaskBaseline5Work,
    TaskBaseline5Duration,
    TaskCPI,
    TaskSPI,
    TaskCVPercent,
    TaskSVPercent,
    TaskEAC,
    TaskTCPI,
    TaskStatus,
    TaskBaseline6Start,
    TaskBaseline6Finish,
    TaskBaseline6Cost,
    TaskBaseline6Work,
    TaskBaseline6Duration,
    TaskBaseline7Start,
    TaskBaseline7Finish,
    TaskBaseline7Cost,
    TaskBaseline7Work,
    TaskBaseline7Duration,
    TaskBaseline8Start,
    TaskBaseline8Finish,
    TaskBaseline8Cost,
    TaskBaseline8Work,
    TaskBaseline8Duration,
    TaskBaseline9Start,
    TaskBaseline9Finish,
    TaskBaseline9Cost,
    TaskBaseline9Work,
    TaskBaseline9Duration,
    TaskBaseline10Start,
    TaskBaseline10Finish,
    TaskBaseline10Cost,
    TaskBaseline10Work,
    TaskBaseline10Duration,
    TaskEnterpriseCost1,
    TaskEnterpriseCost2,
    TaskEnterpriseCost3,
    TaskEnterpriseCost4,
    TaskEnterpriseCost5,
    TaskEnterpriseCost6,
    TaskEnterpriseCost7,
    TaskEnterpriseCost8,
    TaskEnterpriseCost9,
    TaskEnterpriseCost10,
    TaskEnterpriseDate1,
    TaskEnterpriseDate2,
    TaskEnterpriseDate3,
    TaskEnterpriseDate4,
    TaskEnterpriseDate5,
    TaskEnterpriseDate6,
    TaskEnterpriseDate7,
    TaskEnterpriseDate8,
    TaskEnterpriseDate9,
    TaskEnterpriseDate10,
    TaskEnterpriseDate11,
    TaskEnterpriseDate12,
    TaskEnterpriseDate13,
    TaskEnterpriseDate14,
    TaskEnterpriseDate15,
    TaskEnterpriseDate16,
    TaskEnterpriseDate17,
    TaskEnterpriseDate18,
    TaskEnterpriseDate19,
    TaskEnterpriseDate20,
    TaskEnterpriseDate21,
    TaskEnterpriseDate22,
    TaskEnterpriseDate23,
    TaskEnterpriseDate24,
    TaskEnterpriseDate25,
    TaskEnterpriseDate26,
    TaskEnterpriseDate27,
    TaskEnterpriseDate28,
    TaskEnterpriseDate29,
    TaskEnterpriseDate30,
    TaskEnterpriseDuration1,
    TaskEnterpriseDuration2,
    TaskEnterpriseDuration3,
    TaskEnterpriseDuration4,
    TaskEnterpriseDuration5,
    TaskEnterpriseDuration6,
    TaskEnterpriseDuration7,
    TaskEnterpriseDuration8,
    TaskEnterpriseDuration9,
    TaskEnterpriseDuration10,
    TaskEnterpriseFlag1,
    TaskEnterpriseFlag2,
    TaskEnterpriseFlag3,
    TaskEnterpriseFlag4,
    TaskEnterpriseFlag5,
    TaskEnterpriseFlag6,
    TaskEnterpriseFlag7,
    TaskEnterpriseFlag8,
    TaskEnterpriseFlag9,
    TaskEnterpriseFlag10,
    TaskEnterpriseFlag11,
    TaskEnterpriseFlag12,
    TaskEnterpriseFlag13,
    TaskEnterpriseFlag14,
    TaskEnterpriseFlag15,
    TaskEnterpriseFlag16,
    TaskEnterpriseFlag17,
    TaskEnterpriseFlag18,
    TaskEnterpriseFlag19,
    TaskEnterpriseFlag20,
    TaskEnterpriseNumber1,
    TaskEnterpriseNumber2,
    TaskEnterpriseNumber3,
    TaskEnterpriseNumber4,
    TaskEnterpriseNumber5,
    TaskEnterpriseNumber6,
    TaskEnterpriseNumber7,
    TaskEnterpriseNumber8,
    TaskEnterpriseNumber9,
    TaskEnterpriseNumber10,
    TaskEnterpriseNumber11,
    TaskEnterpriseNumber12,
    TaskEnterpriseNumber13,
    TaskEnterpriseNumber14,
    TaskEnterpriseNumber15,
    TaskEnterpriseNumber16,
    TaskEnterpriseNumber17,
    TaskEnterpriseNumber18,
    TaskEnterpriseNumber19,
    TaskEnterpriseNumber20,
    TaskEnterpriseNumber21,
    TaskEnterpriseNumber22,
    TaskEnterpriseNumber23,
    TaskEnterpriseNumber24,
    TaskEnterpriseNumber25,
    TaskEnterpriseNumber26,
    TaskEnterpriseNumber27,
    TaskEnterpriseNumber28,
    TaskEnterpriseNumber29,
    TaskEnterpriseNumber30,
    TaskEnterpriseNumber31,
    TaskEnterpriseNumber32,
    TaskEnterpriseNumber33,
    TaskEnterpriseNumber34,
    TaskEnterpriseNumber35,
    TaskEnterpriseNumber36,
    TaskEnterpriseNumber37,
    TaskEnterpriseNumber38,
    TaskEnterpriseNumber39,
    TaskEnterpriseNumber40,
    TaskEnterpriseOutlineCode1,
    TaskEnterpriseOutlineCode2,
    TaskEnterpriseOutlineCode3,
    TaskEnterpriseOutlineCode4,
    TaskEnterpriseOutlineCode5,
    TaskEnterpriseOutlineCode6,
    TaskEnterpriseOutlineCode7,
    TaskEnterpriseOutlineCode8,
    TaskEnterpriseOutlineCode9,
    TaskEnterpriseOutlineCode10,
    TaskEnterpriseOutlineCode11,
    TaskEnterpriseOutlineCode12,
    TaskEnterpriseOutlineCode13,
    TaskEnterpriseOutlineCode14,
    TaskEnterpriseOutlineCode15,
    TaskEnterpriseOutlineCode16,
    TaskEnterpriseOutlineCode17,
    TaskEnterpriseOutlineCode18,
    TaskEnterpriseOutlineCode19,
    TaskEnterpriseOutlineCode20,
    TaskEnterpriseOutlineCode21,
    TaskEnterpriseOutlineCode22,
    TaskEnterpriseOutlineCode23,
    TaskEnterpriseOutlineCode24,
    TaskEnterpriseOutlineCode25,
    TaskEnterpriseOutlineCode26,
    TaskEnterpriseOutlineCode27,
    TaskEnterpriseOutlineCode28,
    TaskEnterpriseOutlineCode29,
    TaskEnterpriseOutlineCode30,
    TaskEnterpriseText1,
    TaskEnterpriseText2,
    TaskEnterpriseText3,
    TaskEnterpriseText4,
    TaskEnterpriseText5,
    TaskEnterpriseText6,
    TaskEnterpriseText7,
    TaskEnterpriseText8,
    TaskEnterpriseText9,
    TaskEnterpriseText10,
    TaskEnterpriseText11,
    TaskEnterpriseText12,
    TaskEnterpriseText13,
    TaskEnterpriseText14,
    TaskEnterpriseText15,
    TaskEnterpriseText16,
    TaskEnterpriseText17,
    TaskEnterpriseText18,
    TaskEnterpriseText19,
    TaskEnterpriseText20,
    TaskEnterpriseText21,
    TaskEnterpriseText22,
    TaskEnterpriseText23,
    TaskEnterpriseText24,
    TaskEnterpriseText25,
    TaskEnterpriseText26,
    TaskEnterpriseText27,
    TaskEnterpriseText28,
    TaskEnterpriseText29,
    TaskEnterpriseText30,
    TaskEnterpriseText31,
    TaskEnterpriseText32,
    TaskEnterpriseText33,
    TaskEnterpriseText34,
    TaskEnterpriseText35,
    TaskEnterpriseText36,
    TaskEnterpriseText37,
    TaskEnterpriseText38,
    TaskEnterpriseText39,
    TaskEnterpriseText40,
    TaskBaseline1DurationEstimated,
    TaskBaseline2DurationEstimated,
    TaskBaseline3DurationEstimated,
    TaskBaseline4DurationEstimated,
    TaskBaseline5DurationEstimated,
    TaskBaseline6DurationEstimated,
    TaskBaseline7DurationEstimated,
    TaskBaseline8DurationEstimated,
    TaskBaseline9DurationEstimated,
    TaskBaseline10DurationEstimated,
    TaskEnterpriseProjectCost1,
    TaskEnterpriseProjectCost2,
    TaskEnterpriseProjectCost3,
    TaskEnterpriseProjectCost4,
    TaskEnterpriseProjectCost5,
    TaskEnterpriseProjectCost6,
    TaskEnterpriseProjectCost7,
    TaskEnterpriseProjectCost8,
    TaskEnterpriseProjectCost9,
    TaskEnterpriseProjectCost10,
    TaskEnterpriseProjectDate1,
    TaskEnterpriseProjectDate2,
    TaskEnterpriseProjectDate3,
    TaskEnterpriseProjectDate4,
    TaskEnterpriseProjectDate5,
    TaskEnterpriseProjectDate6,
    TaskEnterpriseProjectDate7,
    TaskEnterpriseProjectDate8,
    TaskEnterpriseProjectDate9,
    TaskEnterpriseProjectDate10,
    TaskEnterpriseProjectDate11,
    TaskEnterpriseProjectDate12,
    TaskEnterpriseProjectDate13,
    TaskEnterpriseProjectDate14,
    TaskEnterpriseProjectDate15,
    TaskEnterpriseProjectDate16,
    TaskEnterpriseProjectDate17,
    TaskEnterpriseProjectDate18,
    TaskEnterpriseProjectDate19,
    TaskEnterpriseProjectDate20,
    TaskEnterpriseProjectDate21,
    TaskEnterpriseProjectDate22,
    TaskEnterpriseProjectDate23,
    TaskEnterpriseProjectDate24,
    TaskEnterpriseProjectDate25,
    TaskEnterpriseProjectDate26,
    TaskEnterpriseProjectDate27,
    TaskEnterpriseProjectDate28,
    TaskEnterpriseProjectDate29,
    TaskEnterpriseProjectDate30,
    TaskEnterpriseProjectDuration1,
    TaskEnterpriseProjectDuration2,
    TaskEnterpriseProjectDuration3,
    TaskEnterpriseProjectDuration4,
    TaskEnterpriseProjectDuration5,
    TaskEnterpriseProjectDuration6,
    TaskEnterpriseProjectDuration7,
    TaskEnterpriseProjectDuration8,
    TaskEnterpriseProjectDuration9,
    TaskEnterpriseProjectDuration10,
    TaskEnterpriseProjectOutlineCode1,
    TaskEnterpriseProjectOutlineCode2,
    TaskEnterpriseProjectOutlineCode3,
    TaskEnterpriseProjectOutlineCode4,
    TaskEnterpriseProjectOutlineCode5,
    TaskEnterpriseProjectOutlineCode6,
    TaskEnterpriseProjectOutlineCode7,
    TaskEnterpriseProjectOutlineCode8,
    TaskEnterpriseProjectOutlineCode9,
    TaskEnterpriseProjectOutlineCode10,
    TaskEnterpriseProjectOutlineCode11,
    TaskEnterpriseProjectOutlineCode12,
    TaskEnterpriseProjectOutlineCode13,
    TaskEnterpriseProjectOutlineCode14,
    TaskEnterpriseProjectOutlineCode15,
    TaskEnterpriseProjectOutlineCode16,
    TaskEnterpriseProjectOutlineCode17,
    TaskEnterpriseProjectOutlineCode18,
    TaskEnterpriseProjectOutlineCode19,
    TaskEnterpriseProjectOutlineCode20,
    TaskEnterpriseProjectOutlineCode21,
    TaskEnterpriseProjectOutlineCode22,
    TaskEnterpriseProjectOutlineCode23,
    TaskEnterpriseProjectOutlineCode24,
    TaskEnterpriseProjectOutlineCode25,
    TaskEnterpriseProjectOutlineCode26,
    TaskEnterpriseProjectOutlineCode27,
    TaskEnterpriseProjectOutlineCode28,
    TaskEnterpriseProjectOutlineCode29,
    TaskEnterpriseProjectOutlineCode30,
    TaskEnterpriseProjectFlag1,
    TaskEnterpriseProjectFlag2,
    TaskEnterpriseProjectFlag3,
    TaskEnterpriseProjectFlag4,
    TaskEnterpriseProjectFlag5,
    TaskEnterpriseProjectFlag6,
    TaskEnterpriseProjectFlag7,
    TaskEnterpriseProjectFlag8,
    TaskEnterpriseProjectFlag9,
    TaskEnterpriseProjectFlag10,
    TaskEnterpriseProjectFlag11,
    TaskEnterpriseProjectFlag12,
    TaskEnterpriseProjectFlag13,
    TaskEnterpriseProjectFlag14,
    TaskEnterpriseProjectFlag15,
    TaskEnterpriseProjectFlag16,
    TaskEnterpriseProjectFlag17,
    TaskEnterpriseProjectFlag18,
    TaskEnterpriseProjectFlag19,
    TaskEnterpriseProjectFlag20,
    TaskEnterpriseProjectNumber1,
    TaskEnterpriseProjectNumber2,
    TaskEnterpriseProjectNumber3,
    TaskEnterpriseProjectNumber4,
    TaskEnterpriseProjectNumber5,
    TaskEnterpriseProjectNumber6,
    TaskEnterpriseProjectNumber7,
    TaskEnterpriseProjectNumber8,
    TaskEnterpriseProjectNumber9,
    TaskEnterpriseProjectNumber10,
    TaskEnterpriseProjectNumber11,
    TaskEnterpriseProjectNumber12,
    TaskEnterpriseProjectNumber13,
    TaskEnterpriseProjectNumber14,
    TaskEnterpriseProjectNumber15,
    TaskEnterpriseProjectNumber16,
    TaskEnterpriseProjectNumber17,
    TaskEnterpriseProjectNumber18,
    TaskEnterpriseProjectNumber19,
    TaskEnterpriseProjectNumber20,
    TaskEnterpriseProjectNumber21,
    TaskEnterpriseProjectNumber22,
    TaskEnterpriseProjectNumber23,
    TaskEnterpriseProjectNumber24,
    TaskEnterpriseProjectNumber25,
    TaskEnterpriseProjectNumber26,
    TaskEnterpriseProjectNumber27,
    TaskEnterpriseProjectNumber28,
    TaskEnterpriseProjectNumber29,
    TaskEnterpriseProjectNumber30,
    TaskEnterpriseProjectNumber31,
    TaskEnterpriseProjectNumber32,
    TaskEnterpriseProjectNumber33,
    TaskEnterpriseProjectNumber34,
    TaskEnterpriseProjectNumber35,
    TaskEnterpriseProjectNumber36,
    TaskEnterpriseProjectNumber37,
    TaskEnterpriseProjectNumber38,
    TaskEnterpriseProjectNumber39,
    TaskEnterpriseProjectNumber40,
    TaskEnterpriseProjectText1,
    TaskEnterpriseProjectText2,
    TaskEnterpriseProjectText3,
    TaskEnterpriseProjectText4,
    TaskEnterpriseProjectText5,
    TaskEnterpriseProjectText6,
    TaskEnterpriseProjectText7,
    TaskEnterpriseProjectText8,
    TaskEnterpriseProjectText9,
    TaskEnterpriseProjectText10,
    TaskEnterpriseProjectText11,
    TaskEnterpriseProjectText12,
    TaskEnterpriseProjectText13,
    TaskEnterpriseProjectText14,
    TaskEnterpriseProjectText15,
    TaskEnterpriseProjectText16,
    TaskEnterpriseProjectText17,
    TaskEnterpriseProjectText18,
    TaskEnterpriseProjectText19,
    TaskEnterpriseProjectText20,
    TaskEnterpriseProjectText21,
    TaskEnterpriseProjectText22,
    TaskEnterpriseProjectText23,
    TaskEnterpriseProjectText24,
    TaskEnterpriseProjectText25,
    TaskEnterpriseProjectText26,
    TaskEnterpriseProjectText27,
    TaskEnterpriseProjectText28,
    TaskEnterpriseProjectText29,
    TaskEnterpriseProjectText30,
    TaskEnterpriseProjectText31,
    TaskEnterpriseProjectText32,
    TaskEnterpriseProjectText33,
    TaskEnterpriseProjectText34,
    TaskEnterpriseProjectText35,
    TaskEnterpriseProjectText36,
    TaskEnterpriseProjectText37,
    TaskEnterpriseProjectText38,
    TaskEnterpriseProjectText39,
    TaskEnterpriseProjectText40,
    TaskResourceEnterpriseOutlineCode1,
    TaskResourceEnterpriseOutlineCode2,
    TaskResourceEnterpriseOutlineCode3,
    TaskResourceEnterpriseOutlineCode4,
    TaskResourceEnterpriseOutlineCode5,
    TaskResourceEnterpriseOutlineCode6,
    TaskResourceEnterpriseOutlineCode7,
    TaskResourceEnterpriseOutlineCode8,
    TaskResourceEnterpriseOutlineCode9,
    TaskResourceEnterpriseOutlineCode10,
    TaskResourceEnterpriseOutlineCode11,
    TaskResourceEnterpriseOutlineCode12,
    TaskResourceEnterpriseOutlineCode13,
    TaskResourceEnterpriseOutlineCode14,
    TaskResourceEnterpriseOutlineCode15,
    TaskResourceEnterpriseOutlineCode16,
    TaskResourceEnterpriseOutlineCode17,
    TaskResourceEnterpriseOutlineCode18,
    TaskResourceEnterpriseOutlineCode19,
    TaskResourceEnterpriseOutlineCode20,
    TaskResourceEnterpriseOutlineCode21,
    TaskResourceEnterpriseOutlineCode22,
    TaskResourceEnterpriseOutlineCode23,
    TaskResourceEnterpriseOutlineCode24,
    TaskResourceEnterpriseOutlineCode25,
    TaskResourceEnterpriseOutlineCode26,
    TaskResourceEnterpriseOutlineCode27,
    TaskResourceEnterpriseOutlineCode28,
    TaskResourceEnterpriseOutlineCode29,
    TaskResourceEnterpriseRBS,
    TaskPhysicalPercentComplete,
    TaskDemandedRequested,
    TaskStatusIndicator,
    TaskEarnedValueMethod,
    TaskResourceEnterpriseMultiValueCode20,
    TaskResourceEnterpriseMultiValueCode21,
    TaskResourceEnterpriseMultiValueCode22,
    TaskResourceEnterpriseMultiValueCode23,
    TaskResourceEnterpriseMultiValueCode24,
    TaskResourceEnterpriseMultiValueCode25,
    TaskResourceEnterpriseMultiValueCode26,
    TaskResourceEnterpriseMultiValueCode27,
    TaskResourceEnterpriseMultiValueCode28,
    TaskResourceEnterpriseMultiValueCode29,
    TaskActualWorkProtected,
    TaskActualOvertimeWorkProtected,
    TaskGuid,
    TaskCalendarGuid,
    TaskDeliverableGuid,
    TaskDeliverableType,
    TaskDeliverableStart,
    TaskDeliverableFinish,
    TaskIsPublished,
    TaskStatusManagerName,
    TaskErrorMessage,
    TaskAssignmentOwner,
    TaskBudgetWork,
    TaskBudgetCost,
    TaskBaselineFixedCostAccrual,
    TaskBaselineDeliverableStart,
    TaskBaselineDeliverableFinish,
    TaskBaselineBudgetWork,
    TaskBaselineBudgetCost,
    TaskBaseline1FixedCostAccrual,
    TaskBaseline1DeliverableStart,
    TaskBaseline1DeliverableFinish,
    TaskBaseline1BudgetWork,
    TaskBaseline1BudgetCost,
    TaskBaseline2FixedCostAccrual,
    TaskBaseline2DeliverableStart,
    TaskBaseline2DeliverableFinish,
    TaskBaseline2BudgetWork,
    TaskBaseline2BudgetCost,
    TaskBaseline3FixedCostAccrual,
    TaskBaseline3DeliverableStart,
    TaskBaseline3DeliverableFinish,
    TaskBaseline3BudgetWork,
    TaskBaseline3BudgetCost,
    TaskBaseline4FixedCostAccrual,
    TaskBaseline4DeliverableStart,
    TaskBaseline4DeliverableFinish,
    TaskBaseline4BudgetWork,
    TaskBaseline4BudgetCost,
    TaskBaseline5FixedCostAccrual,
    TaskBaseline5DeliverableStart,
    TaskBaseline5DeliverableFinish,
    TaskBaseline5BudgetWork,
    TaskBaseline5BudgetCost,
    TaskBaseline6FixedCostAccrual,
    TaskBaseline6DeliverableStart,
    TaskBaseline6DeliverableFinish,
    TaskBaseline6BudgetWork,
    TaskBaseline6BudgetCost,
    TaskBaseline7FixedCostAccrual,
    TaskBaseline7DeliverableStart,
    TaskBaseline7DeliverableFinish,
    TaskBaseline7BudgetWork,
    TaskBaseline7BudgetCost,
    TaskBaseline8FixedCostAccrual,
    TaskBaseline8DeliverableStart,
    TaskBaseline8DeliverableFinish,
    TaskBaseline8BudgetWork,
    TaskBaseline8BudgetCost,
    TaskBaseline9FixedCostAccrual,
    TaskBaseline9DeliverableStart,
    TaskBaseline9DeliverableFinish,
    TaskBaseline9BudgetWork,
    TaskBaseline9BudgetCost,
    TaskBaseline10FixedCostAccrual,
    TaskBaseline10DeliverableStart,
    TaskBaseline10DeliverableFinish,
    TaskBaseline10BudgetWork,
    TaskBaseline10BudgetCost,
    TaskRecalcFlags,
    TaskDeliverableName,
    TaskActive,
    TaskManual,
    TaskPlaceholder,
    TaskWarning,
    TaskStartText,
    TaskFinishText,
    TaskDurationText,
    TaskIsStartValid,
    TaskIsFinishValid,
    TaskIsDurationValid,
    TaskBaselineStartText,
    TaskBaselineFinishText,
    TaskBaselineDurationText,
    TaskBaseline1StartText,
    TaskBaseline1FinishText,
    TaskBaseline1DurationText,
    TaskBaseline2StartText,
    TaskBaseline2FinishText,
    TaskBaseline2DurationText,
    TaskBaseline3StartText,
    TaskBaseline3FinishText,
    TaskBaseline3DurationText,
    TaskBaseline4StartText,
    TaskBaseline4FinishText,
    TaskBaseline4DurationText,
    TaskBaseline5StartText,
    TaskBaseline5FinishText,
    TaskBaseline5DurationText,
    TaskBaseline6StartText,
    TaskBaseline6FinishText,
    TaskBaseline6DurationText,
    TaskBaseline7StartText,
    TaskBaseline7FinishText,
    TaskBaseline7DurationText,
    TaskBaseline8StartText,
    TaskBaseline8FinishText,
    TaskBaseline8DurationText,
    TaskBaseline9StartText,
    TaskBaseline9FinishText,
    TaskBaseline9DurationText,
    TaskBaseline10StartText,
    TaskBaseline10FinishText,
    TaskBaseline10DurationText,
    TaskIgnoreWarnings,
    TaskAssignmentPeakUnits,
    TaskScheduledStart,
    TaskScheduledFinish,
    TaskScheduledDuration,
    TaskPathDrivingPredecessor,
    TaskPathPredecessor,
    TaskPathDrivenSuccessor,
    TaskPathSuccessor,
    TaskSummaryName,
    ResourceID,
    ResourceName,
    ResourceInitials,
    ResourceGroup,
    ResourceMaxUnits,
    ResourceBaseCalendar,
    ResourceStandardRate,
    ResourceOvertimeRate,
    ResourceText1,
    ResourceText2,
    ResourceCode,
    ResourceActualCost,
    ResourceCost,
    ResourceWork,
    ResourceActualWork,
    ResourceBaselineWork,
    ResourceOvertimeWork,
    ResourceBaselineCost,
    ResourceCostPerUse,
    ResourceAccrueAt,
    ResourceNotes,
    ResourceRemainingCost,
    ResourceRemainingWork,
    ResourceWorkVariance,
    ResourceCostVariance,
    ResourceOverallocated,
    ResourcePeakUnits,
    ResourceUniqueID,
    ResourceSheetNotes,
    ResourcePercentWorkComplete,
    ResourceText3,
    ResourceText4,
    ResourceText5,
    ResourceObjects,
    ResourceLinkedFields,
    ResourceEMailAddress,
    ResourceRegularWork,
    ResourceActualOvertimeWork,
    ResourceRemainingOvertimeWork,
    ResourceOvertimeCost,
    ResourceActualOvertimeCost,
    ResourceRemainingOvertimeCost,
    ResourceBCWS,
    ResourceBCWP,
    ResourceACWP,
    ResourceSV,
    ResourceAvailableFrom,
    ResourceAvailableTo,
    ResourceIndicators,
    ResourceText6,
    ResourceText7,
    ResourceText8,
    ResourceText9,
    ResourceText10,
    ResourceStart1,
    ResourceStart2,
    ResourceStart3,
    ResourceStart4,
    ResourceStart5,
    ResourceFinish1,
    ResourceFinish2,
    ResourceFinish3,
    ResourceFinish4,
    ResourceFinish5,
    ResourceNumber1,
    ResourceNumber2,
    ResourceNumber3,
    ResourceNumber4,
    ResourceNumber5,
    ResourceDuration1,
    ResourceDuration2,
    ResourceDuration3,
    ResourceCost1,
    ResourceCost2,
    ResourceCost3,
    ResourceFlag10,
    ResourceFlag1,
    ResourceFlag2,
    ResourceFlag3,
    ResourceFlag4,
    ResourceFlag5,
    ResourceFlag6,
    ResourceFlag7,
    ResourceFlag8,
    ResourceFlag9,
    ResourceHyperlink,
    ResourceHyperlinkAddress,
    ResourceHyperlinkSubAddress,
    ResourceHyperlinkHref,
    ResourceIsAssignment,
    ResourceTaskSummaryName,
    ResourceCanLevel,
    ResourceWorkContour,
    ResourceCost4,
    ResourceCost5,
    ResourceCost6,
    ResourceCost7,
    ResourceCost8,
    ResourceCost9,
    ResourceCost10,
    ResourceDate1,
    ResourceDate2,
    ResourceDate3,
    ResourceDate4,
    ResourceDate5,
    ResourceDate6,
    ResourceDate7,
    ResourceDate8,
    ResourceDate9,
    ResourceDate10,
    ResourceDuration4,
    ResourceDuration5,
    ResourceDuration6,
    ResourceDuration7,
    ResourceDuration8,
    ResourceDuration9,
    ResourceDuration10,
    ResourceFinish6,
    ResourceFinish7,
    ResourceFinish8,
    ResourceFinish9,
    ResourceFinish10,
    ResourceFlag11,
    ResourceFlag12,
    ResourceFlag13,
    ResourceFlag14,
    ResourceFlag15,
    ResourceFlag16,
    ResourceFlag17,
    ResourceFlag18,
    ResourceFlag19,
    ResourceFlag20,
    ResourceNumber6,
    ResourceNumber7,
    ResourceNumber8,
    ResourceNumber9,
    ResourceNumber10,
    ResourceNumber11,
    ResourceNumber12,
    ResourceNumber13,
    ResourceNumber14,
    ResourceNumber15,
    ResourceNumber16,
    ResourceNumber17,
    ResourceNumber18,
    ResourceNumber19,
    ResourceNumber20,
    ResourceStart6,
    ResourceStart7,
    ResourceStart8,
    ResourceStart9,
    ResourceStart10,
    ResourceText11,
    ResourceText12,
    ResourceText13,
    ResourceText14,
    ResourceText15,
    ResourceText16,
    ResourceText17,
    ResourceText18,
    ResourceText19,
    ResourceText20,
    ResourceText21,
    ResourceText22,
    ResourceText23,
    ResourceText24,
    ResourceText25,
    ResourceText26,
    ResourceText27,
    ResourceText28,
    ResourceText29,
    ResourceText30,
    ResourcePhonetics,
    ResourceIndex,
    ResourceAssignmentDelay,
    ResourceAssignmentUnits,
    ResourceBaselineStart,
    ResourceBaselineFinish,
    ResourceConfirmed,
    ResourceFinish,
    ResourceLevelingDelay,
    ResourceResponsePending,
    ResourceStart,
    ResourceTeamStatusPending,
    ResourceUpdateNeeded,
    ResourceCV,
    ResourceCostRateTable,
    ResourceWorkgroup,
    ResourceProject,
    ResourceOutlineCode1,
    ResourceOutlineCode2,
    ResourceOutlineCode3,
    ResourceOutlineCode4,
    ResourceOutlineCode5,
    ResourceOutlineCode6,
    ResourceOutlineCode7,
    ResourceOutlineCode8,
    ResourceOutlineCode9,
    ResourceOutlineCode10,
    ResourceMaterialLabel,
    ResourceType,
    ResourceVAC,
    ResourceGroupBySummary,
    ResourceWindowsUserAccount,
    ResourceHyperlinkScreenTip,
    ResourceWBS,
    ResourceBaseline1Work,
    ResourceBaseline1Cost,
    ResourceBaseline1Start,
    ResourceBaseline1Finish,
    ResourceBaseline2Work,
    ResourceBaseline2Cost,
    ResourceBaseline2Start,
    ResourceBaseline2Finish,
    ResourceBaseline3Work,
    ResourceBaseline3Cost,
    ResourceBaseline3Start,
    ResourceBaseline3Finish,
    ResourceBaseline4Work,
    ResourceBaseline4Cost,
    ResourceBaseline4Start,
    ResourceBaseline4Finish,
    ResourceBaseline5Work,
    ResourceBaseline5Cost,
    ResourceBaseline5Start,
    ResourceBaseline5Finish,
    ResourceBaseline6Work,
    ResourceBaseline6Cost,
    ResourceBaseline6Start,
    ResourceBaseline6Finish,
    ResourceBaseline7Work,
    ResourceBaseline7Cost,
    ResourceBaseline7Start,
    ResourceBaseline7Finish,
    ResourceBaseline8Work,
    ResourceBaseline8Cost,
    ResourceBaseline8Start,
    ResourceBaseline8Finish,
    ResourceBaseline9Work,
    ResourceBaseline9Cost,
    ResourceBaseline9Start,
    ResourceBaseline9Finish,
    ResourceBaseline10Work,
    ResourceBaseline10Cost,
    ResourceBaseline10Start,
    ResourceBaseline10Finish,
    ResourceEnterpriseUniqueID,
    ResourceEnterpriseCost1,
    ResourceEnterpriseCost2,
    ResourceEnterpriseCost3,
    ResourceEnterpriseCost4,
    ResourceEnterpriseCost5,
    ResourceEnterpriseCost6,
    ResourceEnterpriseCost7,
    ResourceEnterpriseCost8,
    ResourceEnterpriseCost9,
    ResourceEnterpriseCost10,
    ResourceEnterpriseDate1,
    ResourceEnterpriseDate2,
    ResourceEnterpriseDate3,
    ResourceEnterpriseDate4,
    ResourceEnterpriseDate5,
    ResourceEnterpriseDate6,
    ResourceEnterpriseDate7,
    ResourceEnterpriseDate8,
    ResourceEnterpriseDate9,
    ResourceEnterpriseDate10,
    ResourceEnterpriseDate11,
    ResourceEnterpriseDate12,
    ResourceEnterpriseDate13,
    ResourceEnterpriseDate14,
    ResourceEnterpriseDate15,
    ResourceEnterpriseDate16,
    ResourceEnterpriseDate17,
    ResourceEnterpriseDate18,
    ResourceEnterpriseDate19,
    ResourceEnterpriseDate20,
    ResourceEnterpriseDate21,
    ResourceEnterpriseDate22,
    ResourceEnterpriseDate23,
    ResourceEnterpriseDate24,
    ResourceEnterpriseDate25,
    ResourceEnterpriseDate26,
    ResourceEnterpriseDate27,
    ResourceEnterpriseDate28,
    ResourceEnterpriseDate29,
    ResourceEnterpriseDate30,
    ResourceEnterpriseDuration1,
    ResourceEnterpriseDuration2,
    ResourceEnterpriseDuration3,
    ResourceEnterpriseDuration4,
    ResourceEnterpriseDuration5,
    ResourceEnterpriseDuration6,
    ResourceEnterpriseDuration7,
    ResourceEnterpriseDuration8,
    ResourceEnterpriseDuration9,
    ResourceEnterpriseDuration10,
    ResourceEnterpriseFlag1,
    ResourceEnterpriseFlag2,
    ResourceEnterpriseFlag3,
    ResourceEnterpriseFlag4,
    ResourceEnterpriseFlag5,
    ResourceEnterpriseFlag6,
    ResourceEnterpriseFlag7,
    ResourceEnterpriseFlag8,
    ResourceEnterpriseFlag9,
    ResourceEnterpriseFlag10,
    ResourceEnterpriseFlag11,
    ResourceEnterpriseFlag12,
    ResourceEnterpriseFlag13,
    ResourceEnterpriseFlag14,
    ResourceEnterpriseFlag15,
    ResourceEnterpriseFlag16,
    ResourceEnterpriseFlag17,
    ResourceEnterpriseFlag18,
    ResourceEnterpriseFlag19,
    ResourceEnterpriseFlag20,
    ResourceEnterpriseNumber1,
    ResourceEnterpriseNumber2,
    ResourceEnterpriseNumber3,
    ResourceEnterpriseNumber4,
    ResourceEnterpriseNumber5,
    ResourceEnterpriseNumber6,
    ResourceEnterpriseNumber7,
    ResourceEnterpriseNumber8,
    ResourceEnterpriseNumber9,
    ResourceEnterpriseNumber10,
    ResourceEnterpriseNumber11,
    ResourceEnterpriseNumber12,
    ResourceEnterpriseNumber13,
    ResourceEnterpriseNumber14,
    ResourceEnterpriseNumber15,
    ResourceEnterpriseNumber16,
    ResourceEnterpriseNumber17,
    ResourceEnterpriseNumber18,
    ResourceEnterpriseNumber19,
    ResourceEnterpriseNumber20,
    ResourceEnterpriseNumber21,
    ResourceEnterpriseNumber22,
    ResourceEnterpriseNumber23,
    ResourceEnterpriseNumber24,
    ResourceEnterpriseNumber25,
    ResourceEnterpriseNumber26,
    ResourceEnterpriseNumber27,
    ResourceEnterpriseNumber28,
    ResourceEnterpriseNumber29,
    ResourceEnterpriseNumber30,
    ResourceEnterpriseNumber31,
    ResourceEnterpriseNumber32,
    ResourceEnterpriseNumber33,
    ResourceEnterpriseNumber34,
    ResourceEnterpriseNumber35,
    ResourceEnterpriseNumber36,
    ResourceEnterpriseNumber37,
    ResourceEnterpriseNumber38,
    ResourceEnterpriseNumber39,
    ResourceEnterpriseNumber40,
    ResourceEnterpriseOutlineCode1,
    ResourceEnterpriseOutlineCode2,
    ResourceEnterpriseOutlineCode3,
    ResourceEnterpriseOutlineCode4,
    ResourceEnterpriseOutlineCode5,
    ResourceEnterpriseOutlineCode6,
    ResourceEnterpriseOutlineCode7,
    ResourceEnterpriseOutlineCode8,
    ResourceEnterpriseOutlineCode9,
    ResourceEnterpriseOutlineCode10,
    ResourceEnterpriseOutlineCode11,
    ResourceEnterpriseOutlineCode12,
    ResourceEnterpriseOutlineCode13,
    ResourceEnterpriseOutlineCode14,
    ResourceEnterpriseOutlineCode15,
    ResourceEnterpriseOutlineCode16,
    ResourceEnterpriseOutlineCode17,
    ResourceEnterpriseOutlineCode18,
    ResourceEnterpriseOutlineCode19,
    ResourceEnterpriseOutlineCode20,
    ResourceEnterpriseOutlineCode21,
    ResourceEnterpriseOutlineCode22,
    ResourceEnterpriseOutlineCode23,
    ResourceEnterpriseOutlineCode24,
    ResourceEnterpriseOutlineCode25,
    ResourceEnterpriseOutlineCode26,
    ResourceEnterpriseOutlineCode27,
    ResourceEnterpriseOutlineCode28,
    ResourceEnterpriseOutlineCode29,
    ResourceEnterpriseRBS,
    ResourceEnterpriseText1,
    ResourceEnterpriseText2,
    ResourceEnterpriseText3,
    ResourceEnterpriseText4,
    ResourceEnterpriseText5,
    ResourceEnterpriseText6,
    ResourceEnterpriseText7,
    ResourceEnterpriseText8,
    ResourceEnterpriseText9,
    ResourceEnterpriseText10,
    ResourceEnterpriseText11,
    ResourceEnterpriseText12,
    ResourceEnterpriseText13,
    ResourceEnterpriseText14,
    ResourceEnterpriseText15,
    ResourceEnterpriseText16,
    ResourceEnterpriseText17,
    ResourceEnterpriseText18,
    ResourceEnterpriseText19,
    ResourceEnterpriseText20,
    ResourceEnterpriseText21,
    ResourceEnterpriseText22,
    ResourceEnterpriseText23,
    ResourceEnterpriseText24,
    ResourceEnterpriseText25,
    ResourceEnterpriseText26,
    ResourceEnterpriseText27,
    ResourceEnterpriseText28,
    ResourceEnterpriseText29,
    ResourceEnterpriseText30,
    ResourceEnterpriseText31,
    ResourceEnterpriseText32,
    ResourceEnterpriseText33,
    ResourceEnterpriseText34,
    ResourceEnterpriseText35,
    ResourceEnterpriseText36,
    ResourceEnterpriseText37,
    ResourceEnterpriseText38,
    ResourceEnterpriseText39,
    ResourceEnterpriseText40,
    ResourceEnterpriseGeneric,
    ResourceEnterpriseBaseCalendar,
    ResourceEnterpriseRequiredValues,
    ResourceEnterpriseNameUsed,
    ResourceDemandedRequested,
    ResourceEnterprise,
    ResourceEnterpriseIsCheckedOut,
    ResourceEnterpriseCheckedOutBy,
    ResourceEnterpriseLastModifiedDate,
    ResourceEnterpriseTeamMember,
    ResourceEnterpriseInactive,
    ResourceBookingType,
    ResourceEnterpriseMultiValue20,
    ResourceEnterpriseMultiValue21,
    ResourceEnterpriseMultiValue22,
    ResourceEnterpriseMultiValue23,
    ResourceEnterpriseMultiValue24,
    ResourceEnterpriseMultiValue25,
    ResourceEnterpriseMultiValue26,
    ResourceEnterpriseMultiValue27,
    ResourceEnterpriseMultiValue28,
    ResourceEnterpriseMultiValue29,
    ResourceActualWorkProtected,
    ResourceActualOvertimeWorkProtected,
    ResourceCreated,
    ResourceGuid,
    ResourceCalendarGuid,
    ResourceTypeIsCost,
    ResourceErrorMessage,
    ResourceDefaultAssignmentOwner,
    ResourceBudget,
    ResourceBudgetWork,
    ResourceBudgetCost,
    ImportResource,
    ResourceBaselineBudgetWork,
    ResourceBaselineBudgetCost,
    ResourceBaseline1BudgetWork,
    ResourceBaseline1BudgetCost,
    ResourceBaseline2BudgetWork,
    ResourceBaseline2BudgetCost,
    ResourceBaseline3BudgetWork,
    ResourceBaseline3BudgetCost,
    ResourceBaseline4BudgetWork,
    ResourceBaseline4BudgetCost,
    ResourceBaseline5BudgetWork,
    ResourceBaseline5BudgetCost,
    ResourceBaseline6BudgetWork,
    ResourceBaseline6BudgetCost,
    ResourceBaseline7BudgetWork,
    ResourceBaseline7BudgetCost,
    ResourceBaseline8BudgetWork,
    ResourceBaseline8BudgetCost,
    ResourceBaseline9BudgetWork,
    ResourceBaseline9BudgetCost,
    ResourceBaseline10BudgetWork,
    ResourceBaseline10BudgetCost,
    ResourceIsTeam,
    ResourceCostCenter,
    ResourceAssignmentBaseLineWork,
    ResourceAssignmentBaseLineCost,
    ResourceAssignmentBaseLineStart,
    ResourceAssignmentBaseLineFinish,
    ResourceAssignmentBaseLineCostPerUse,
    ResourceAssignmentGuid,
}

impl std::fmt::Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Field::Undefined => "Undefined",
            Field::TaskWork => "TaskWork",
            Field::TaskBaselineWork => "TaskBaselineWork",
            Field::TaskActualWork => "TaskActualWork",
            Field::TaskWorkVariance => "TaskWorkVariance",
            Field::TaskRemainingWork => "TaskRemainingWork",
            Field::TaskCost => "TaskCost",
            Field::TaskBaselineCost => "TaskBaselineCost",
            Field::TaskActualCost => "TaskActualCost",
            Field::TaskFixedCost => "TaskFixedCost",
            Field::TaskCostVariance => "TaskCostVariance",
            Field::TaskRemainingCost => "TaskRemainingCost",
            Field::TaskBCWP => "TaskBCWP",
            Field::TaskBCWS => "TaskBCWS",
            Field::TaskSV => "TaskSV",
            Field::TaskName => "TaskName",
            Field::TaskNotes => "TaskNotes",
            Field::TaskWBS => "TaskWBS",
            Field::TaskConstraintType => "TaskConstraintType",
            Field::TaskConstraintDate => "TaskConstraintDate",
            Field::TaskCritical => "TaskCritical",
            Field::TaskLevelDelay => "TaskLevelDelay",
            Field::TaskFreeSlack => "TaskFreeSlack",
            Field::TaskTotalSlack => "TaskTotalSlack",
            Field::TaskID => "TaskID",
            Field::TaskMilestone => "TaskMilestone",
            Field::TaskPriority => "TaskPriority",
            Field::TaskSubproject => "TaskSubproject",
            Field::TaskBaselineDuration => "TaskBaselineDuration",
            Field::TaskActualDuration => "TaskActualDuration",
            Field::TaskDuration => "TaskDuration",
            Field::TaskDurationVariance => "TaskDurationVariance",
            Field::TaskRemainingDuration => "TaskRemainingDuration",
            Field::TaskPercentComplete => "TaskPercentComplete",
            Field::TaskPercentWorkComplete => "TaskPercentWorkComplete",
            Field::TaskFixedDuration => "TaskFixedDuration",
            Field::TaskStart => "TaskStart",
            Field::TaskFinish => "TaskFinish",
            Field::TaskEarlyStart => "TaskEarlyStart",
            Field::TaskEarlyFinish => "TaskEarlyFinish",
            Field::TaskLateStart => "TaskLateStart",
            Field::TaskLateFinish => "TaskLateFinish",
            Field::TaskActualStart => "TaskActualStart",
            Field::TaskActualFinish => "TaskActualFinish",
            Field::TaskBaselineStart => "TaskBaselineStart",
            Field::TaskBaselineFinish => "TaskBaselineFinish",
            Field::TaskStartVariance => "TaskStartVariance",
            Field::TaskFinishVariance => "TaskFinishVariance",
            Field::TaskPredecessors => "TaskPredecessors",
            Field::TaskSuccessors => "TaskSuccessors",
            Field::TaskResourceNames => "TaskResourceNames",
            Field::TaskResourceInitials => "TaskResourceInitials",
            Field::TaskText1 => "TaskText1",
            Field::TaskStart1 => "TaskStart1",
            Field::TaskFinish1 => "TaskFinish1",
            Field::TaskText2 => "TaskText2",
            Field::TaskStart2 => "TaskStart2",
            Field::TaskFinish2 => "TaskFinish2",
            Field::TaskText3 => "TaskText3",
            Field::TaskStart3 => "TaskStart3",
            Field::TaskFinish3 => "TaskFinish3",
            Field::TaskText4 => "TaskText4",
            Field::TaskStart4 => "TaskStart4",
            Field::TaskFinish4 => "TaskFinish4",
            Field::TaskText5 => "TaskText5",
            Field::TaskStart5 => "TaskStart5",
            Field::TaskFinish5 => "TaskFinish5",
            Field::TaskText6 => "TaskText6",
            Field::TaskText7 => "TaskText7",
            Field::TaskText8 => "TaskText8",
            Field::TaskText9 => "TaskText9",
            Field::TaskText10 => "TaskText10",
            Field::TaskMarked => "TaskMarked",
            Field::TaskFlag1 => "TaskFlag1",
            Field::TaskFlag2 => "TaskFlag2",
            Field::TaskFlag3 => "TaskFlag3",
            Field::TaskFlag4 => "TaskFlag4",
            Field::TaskFlag5 => "TaskFlag5",
            Field::TaskFlag6 => "TaskFlag6",
            Field::TaskFlag7 => "TaskFlag7",
            Field::TaskFlag8 => "TaskFlag8",
            Field::TaskFlag9 => "TaskFlag9",
            Field::TaskFlag10 => "TaskFlag10",
            Field::TaskRollup => "TaskRollup",
            Field::TaskCV => "TaskCV",
            Field::TaskProject => "TaskProject",
            Field::TaskOutlineLevel => "TaskOutlineLevel",
            Field::TaskUniqueID => "TaskUniqueID",
            Field::TaskNumber1 => "TaskNumber1",
            Field::TaskNumber2 => "TaskNumber2",
            Field::TaskNumber3 => "TaskNumber3",
            Field::TaskNumber4 => "TaskNumber4",
            Field::TaskNumber5 => "TaskNumber5",
            Field::TaskSummary => "TaskSummary",
            Field::TaskCreated => "TaskCreated",
            Field::TaskSheetNotes => "TaskSheetNotes",
            Field::TaskUniquePredecessors => "TaskUniquePredecessors",
            Field::TaskUniqueSuccessors => "TaskUniqueSuccessors",
            Field::TaskObjects => "TaskObjects",
            Field::TaskLinkedFields => "TaskLinkedFields",
            Field::TaskResume => "TaskResume",
            Field::TaskStop => "TaskStop",
            Field::TaskResumeNoEarlierThan => "TaskResumeNoEarlierThan",
            Field::TaskOutlineNumber => "TaskOutlineNumber",
            Field::TaskDuration1 => "TaskDuration1",
            Field::TaskDuration2 => "TaskDuration2",
            Field::TaskDuration3 => "TaskDuration3",
            Field::TaskCost1 => "TaskCost1",
            Field::TaskCost2 => "TaskCost2",
            Field::TaskCost3 => "TaskCost3",
            Field::TaskHideBar => "TaskHideBar",
            Field::TaskConfirmed => "TaskConfirmed",
            Field::TaskUpdateNeeded => "TaskUpdateNeeded",
            Field::TaskContact => "TaskContact",
            Field::TaskResourceGroup => "TaskResourceGroup",
            Field::TaskCompleteThrough => "TaskCompleteThrough",
            Field::TaskACWP => "TaskACWP",
            Field::TaskType => "TaskType",
            Field::TaskRecurring => "TaskRecurring",
            Field::TaskEffortDriven => "TaskEffortDriven",
            Field::TaskParentTask => "TaskParentTask",
            Field::TaskOvertimeWork => "TaskOvertimeWork",
            Field::TaskActualOvertimeWork => "TaskActualOvertimeWork",
            Field::TaskRemainingOvertimeWork => "TaskRemainingOvertimeWork",
            Field::TaskRegularWork => "TaskRegularWork",
            Field::TaskOvertimeCost => "TaskOvertimeCost",
            Field::TaskActualOvertimeCost => "TaskActualOvertimeCost",
            Field::TaskRemainingOvertimeCost => "TaskRemainingOvertimeCost",
            Field::TaskFixedCostAccrual => "TaskFixedCostAccrual",
            Field::TaskIndicators => "TaskIndicators",
            Field::TaskHyperlinkId => "TaskHyperlinkId",
            Field::TaskHyperlink => "TaskHyperlink",
            Field::TaskHyperlinkAddress => "TaskHyperlinkAddress",
            Field::TaskHyperlinkSubAddress => "TaskHyperlinkSubAddress",
            Field::TaskHyperlinkHref => "TaskHyperlinkHref",
            Field::TaskIsAssignment => "TaskIsAssignment",
            Field::TaskOverallocated => "TaskOverallocated",
            Field::TaskExternalTask => "TaskExternalTask",
            Field::TaskSubprojectReadOnly => "TaskSubprojectReadOnly",
            Field::TaskResponsePending => "TaskResponsePending",
            Field::TaskTeamStatusPending => "TaskTeamStatusPending",
            Field::TaskLevelCanSplit => "TaskLevelCanSplit",
            Field::TaskLevelAssignments => "TaskLevelAssignments",
            Field::TaskWorkContour => "TaskWorkContour",
            Field::TaskCost4 => "TaskCost4",
            Field::TaskCost5 => "TaskCost5",
            Field::TaskCost6 => "TaskCost6",
            Field::TaskCost7 => "TaskCost7",
            Field::TaskCost8 => "TaskCost8",
            Field::TaskCost9 => "TaskCost9",
            Field::TaskCost10 => "TaskCost10",
            Field::TaskDate1 => "TaskDate1",
            Field::TaskDate2 => "TaskDate2",
            Field::TaskDate3 => "TaskDate3",
            Field::TaskDate4 => "TaskDate4",
            Field::TaskDate5 => "TaskDate5",
            Field::TaskDate6 => "TaskDate6",
            Field::TaskDate7 => "TaskDate7",
            Field::TaskDate8 => "TaskDate8",
            Field::TaskDate9 => "TaskDate9",
            Field::TaskDate10 => "TaskDate10",
            Field::TaskDuration4 => "TaskDuration4",
            Field::TaskDuration5 => "TaskDuration5",
            Field::TaskDuration6 => "TaskDuration6",
            Field::TaskDuration7 => "TaskDuration7",
            Field::TaskDuration8 => "TaskDuration8",
            Field::TaskDuration9 => "TaskDuration9",
            Field::TaskDuration10 => "TaskDuration10",
            Field::TaskStart6 => "TaskStart6",
            Field::TaskFinish6 => "TaskFinish6",
            Field::TaskStart7 => "TaskStart7",
            Field::TaskFinish7 => "TaskFinish7",
            Field::TaskStart8 => "TaskStart8",
            Field::TaskFinish8 => "TaskFinish8",
            Field::TaskStart9 => "TaskStart9",
            Field::TaskFinish9 => "TaskFinish9",
            Field::TaskStart10 => "TaskStart10",
            Field::TaskFinish10 => "TaskFinish10",
            Field::TaskFlag11 => "TaskFlag11",
            Field::TaskFlag12 => "TaskFlag12",
            Field::TaskFlag13 => "TaskFlag13",
            Field::TaskFlag14 => "TaskFlag14",
            Field::TaskFlag15 => "TaskFlag15",
            Field::TaskFlag16 => "TaskFlag16",
            Field::TaskFlag17 => "TaskFlag17",
            Field::TaskFlag18 => "TaskFlag18",
            Field::TaskFlag19 => "TaskFlag19",
            Field::TaskFlag20 => "TaskFlag20",
            Field::TaskNumber6 => "TaskNumber6",
            Field::TaskNumber7 => "TaskNumber7",
            Field::TaskNumber8 => "TaskNumber8",
            Field::TaskNumber9 => "TaskNumber9",
            Field::TaskNumber10 => "TaskNumber10",
            Field::TaskNumber11 => "TaskNumber11",
            Field::TaskNumber12 => "TaskNumber12",
            Field::TaskNumber13 => "TaskNumber13",
            Field::TaskNumber14 => "TaskNumber14",
            Field::TaskNumber15 => "TaskNumber15",
            Field::TaskNumber16 => "TaskNumber16",
            Field::TaskNumber17 => "TaskNumber17",
            Field::TaskNumber18 => "TaskNumber18",
            Field::TaskNumber19 => "TaskNumber19",
            Field::TaskNumber20 => "TaskNumber20",
            Field::TaskText11 => "TaskText11",
            Field::TaskText12 => "TaskText12",
            Field::TaskText13 => "TaskText13",
            Field::TaskText14 => "TaskText14",
            Field::TaskText15 => "TaskText15",
            Field::TaskText16 => "TaskText16",
            Field::TaskText17 => "TaskText17",
            Field::TaskText18 => "TaskText18",
            Field::TaskText19 => "TaskText19",
            Field::TaskText20 => "TaskText20",
            Field::TaskText21 => "TaskText21",
            Field::TaskText22 => "TaskText22",
            Field::TaskText23 => "TaskText23",
            Field::TaskText24 => "TaskText24",
            Field::TaskText25 => "TaskText25",
            Field::TaskText26 => "TaskText26",
            Field::TaskText27 => "TaskText27",
            Field::TaskText28 => "TaskText28",
            Field::TaskText29 => "TaskText29",
            Field::TaskText30 => "TaskText30",
            Field::TaskResourcePhonetics => "TaskResourcePhonetics",
            Field::TaskIndex => "TaskIndex",
            Field::TaskAssignmentDelay => "TaskAssignmentDelay",
            Field::TaskAssignmentUnits => "TaskAssignmentUnits",
            Field::TaskCostRateTable => "TaskCostRateTable",
            Field::TaskPreleveledStart => "TaskPreleveledStart",
            Field::TaskPreleveledFinish => "TaskPreleveledFinish",
            Field::TaskEstimated => "TaskEstimated",
            Field::TaskIgnoreResourceCalendar => "TaskIgnoreResourceCalendar",
            Field::TaskCalendar => "TaskCalendar",
            Field::TaskDuration1Estimated => "TaskDuration1Estimated",
            Field::TaskDuration2Estimated => "TaskDuration2Estimated",
            Field::TaskDuration3Estimated => "TaskDuration3Estimated",
            Field::TaskDuration4Estimated => "TaskDuration4Estimated",
            Field::TaskDuration5Estimated => "TaskDuration5Estimated",
            Field::TaskDuration6Estimated => "TaskDuration6Estimated",
            Field::TaskDuration7Estimated => "TaskDuration7Estimated",
            Field::TaskDuration8Estimated => "TaskDuration8Estimated",
            Field::TaskDuration9Estimated => "TaskDuration9Estimated",
            Field::TaskDuration10Estimated => "TaskDuration10Estimated",
            Field::TaskBaselineDurationEstimated => "TaskBaselineDurationEstimated",
            Field::TaskOutlineCode1 => "TaskOutlineCode1",
            Field::TaskOutlineCode2 => "TaskOutlineCode2",
            Field::TaskOutlineCode3 => "TaskOutlineCode3",
            Field::TaskOutlineCode4 => "TaskOutlineCode4",
            Field::TaskOutlineCode5 => "TaskOutlineCode5",
            Field::TaskOutlineCode6 => "TaskOutlineCode6",
            Field::TaskOutlineCode7 => "TaskOutlineCode7",
            Field::TaskOutlineCode8 => "TaskOutlineCode8",
            Field::TaskOutlineCode9 => "TaskOutlineCode9",
            Field::TaskOutlineCode10 => "TaskOutlineCode10",
            Field::TaskDeadline => "TaskDeadline",
            Field::TaskStartSlack => "TaskStartSlack",
            Field::TaskFinishSlack => "TaskFinishSlack",
            Field::TaskVAC => "TaskVAC",
            Field::TaskGroupBySummary => "TaskGroupBySummary",
            Field::TaskWBSPredecessors => "TaskWBSPredecessors",
            Field::TaskWBSSuccessors => "TaskWBSSuccessors",
            Field::TaskResourceType => "TaskResourceType",
            Field::TaskHyperlinkScreenTip => "TaskHyperlinkScreenTip",
            Field::TaskBaseLineFixedCost => "TaskBaseLineFixedCost",
            Field::TaskBaseline1Start => "TaskBaseline1Start",
            Field::TaskBaseline1Finish => "TaskBaseline1Finish",
            Field::TaskBaseline1Cost => "TaskBaseline1Cost",
            Field::TaskBaseline1Work => "TaskBaseline1Work",
            Field::TaskBaseline1Duration => "TaskBaseline1Duration",
            Field::TaskBaseline2Start => "TaskBaseline2Start",
            Field::TaskBaseline2Finish => "TaskBaseline2Finish",
            Field::TaskBaseline2Cost => "TaskBaseline2Cost",
            Field::TaskBaseline2Work => "TaskBaseline2Work",
            Field::TaskBaseline2Duration => "TaskBaseline2Duration",
            Field::TaskBaseline3Start => "TaskBaseline3Start",
            Field::TaskBaseline3Finish => "TaskBaseline3Finish",
            Field::TaskBaseline3Cost => "TaskBaseline3Cost",
            Field::TaskBaseline3Work => "TaskBaseline3Work",
            Field::TaskBaseline3Duration => "TaskBaseline3Duration",
            Field::TaskBaseline4Start => "TaskBaseline4Start",
            Field::TaskBaseline4Finish => "TaskBaseline4Finish",
            Field::TaskBaseline4Cost => "TaskBaseline4Cost",
            Field::TaskBaseline4Work => "TaskBaseline4Work",
            Field::TaskBaseline4Duration => "TaskBaseline4Duration",
            Field::TaskBaseline5Start => "TaskBaseline5Start",
            Field::TaskBaseline5Finish => "TaskBaseline5Finish",
            Field::TaskBaseline5Cost => "TaskBaseline5Cost",
            Field::TaskBaseline5Work => "TaskBaseline5Work",
            Field::TaskBaseline5Duration => "TaskBaseline5Duration",
            Field::TaskCPI => "TaskCPI",
            Field::TaskSPI => "TaskSPI",
            Field::TaskCVPercent => "TaskCVPercent",
            Field::TaskSVPercent => "TaskSVPercent",
            Field::TaskEAC => "TaskEAC",
            Field::TaskTCPI => "TaskTCPI",
            Field::TaskStatus => "TaskStatus",
            Field::TaskBaseline6Start => "TaskBaseline6Start",
            Field::TaskBaseline6Finish => "TaskBaseline6Finish",
            Field::TaskBaseline6Cost => "TaskBaseline6Cost",
            Field::TaskBaseline6Work => "TaskBaseline6Work",
            Field::TaskBaseline6Duration => "TaskBaseline6Duration",
            Field::TaskBaseline7Start => "TaskBaseline7Start",
            Field::TaskBaseline7Finish => "TaskBaseline7Finish",
            Field::TaskBaseline7Cost => "TaskBaseline7Cost",
            Field::TaskBaseline7Work => "TaskBaseline7Work",
            Field::TaskBaseline7Duration => "TaskBaseline7Duration",
            Field::TaskBaseline8Start => "TaskBaseline8Start",
            Field::TaskBaseline8Finish => "TaskBaseline8Finish",
            Field::TaskBaseline8Cost => "TaskBaseline8Cost",
            Field::TaskBaseline8Work => "TaskBaseline8Work",
            Field::TaskBaseline8Duration => "TaskBaseline8Duration",
            Field::TaskBaseline9Start => "TaskBaseline9Start",
            Field::TaskBaseline9Finish => "TaskBaseline9Finish",
            Field::TaskBaseline9Cost => "TaskBaseline9Cost",
            Field::TaskBaseline9Work => "TaskBaseline9Work",
            Field::TaskBaseline9Duration => "TaskBaseline9Duration",
            Field::TaskBaseline10Start => "TaskBaseline10Start",
            Field::TaskBaseline10Finish => "TaskBaseline10Finish",
            Field::TaskBaseline10Cost => "TaskBaseline10Cost",
            Field::TaskBaseline10Work => "TaskBaseline10Work",
            Field::TaskBaseline10Duration => "TaskBaseline10Duration",
            Field::TaskEnterpriseCost1 => "TaskEnterpriseCost1",
            Field::TaskEnterpriseCost2 => "TaskEnterpriseCost2",
            Field::TaskEnterpriseCost3 => "TaskEnterpriseCost3",
            Field::TaskEnterpriseCost4 => "TaskEnterpriseCost4",
            Field::TaskEnterpriseCost5 => "TaskEnterpriseCost5",
            Field::TaskEnterpriseCost6 => "TaskEnterpriseCost6",
            Field::TaskEnterpriseCost7 => "TaskEnterpriseCost7",
            Field::TaskEnterpriseCost8 => "TaskEnterpriseCost8",
            Field::TaskEnterpriseCost9 => "TaskEnterpriseCost9",
            Field::TaskEnterpriseCost10 => "TaskEnterpriseCost10",
            Field::TaskEnterpriseDate1 => "TaskEnterpriseDate1",
            Field::TaskEnterpriseDate2 => "TaskEnterpriseDate2",
            Field::TaskEnterpriseDate3 => "TaskEnterpriseDate3",
            Field::TaskEnterpriseDate4 => "TaskEnterpriseDate4",
            Field::TaskEnterpriseDate5 => "TaskEnterpriseDate5",
            Field::TaskEnterpriseDate6 => "TaskEnterpriseDate6",
            Field::TaskEnterpriseDate7 => "TaskEnterpriseDate7",
            Field::TaskEnterpriseDate8 => "TaskEnterpriseDate8",
            Field::TaskEnterpriseDate9 => "TaskEnterpriseDate9",
            Field::TaskEnterpriseDate10 => "TaskEnterpriseDate10",
            Field::TaskEnterpriseDate11 => "TaskEnterpriseDate11",
            Field::TaskEnterpriseDate12 => "TaskEnterpriseDate12",
            Field::TaskEnterpriseDate13 => "TaskEnterpriseDate13",
            Field::TaskEnterpriseDate14 => "TaskEnterpriseDate14",
            Field::TaskEnterpriseDate15 => "TaskEnterpriseDate15",
            Field::TaskEnterpriseDate16 => "TaskEnterpriseDate16",
            Field::TaskEnterpriseDate17 => "TaskEnterpriseDate17",
            Field::TaskEnterpriseDate18 => "TaskEnterpriseDate18",
            Field::TaskEnterpriseDate19 => "TaskEnterpriseDate19",
            Field::TaskEnterpriseDate20 => "TaskEnterpriseDate20",
            Field::TaskEnterpriseDate21 => "TaskEnterpriseDate21",
            Field::TaskEnterpriseDate22 => "TaskEnterpriseDate22",
            Field::TaskEnterpriseDate23 => "TaskEnterpriseDate23",
            Field::TaskEnterpriseDate24 => "TaskEnterpriseDate24",
            Field::TaskEnterpriseDate25 => "TaskEnterpriseDate25",
            Field::TaskEnterpriseDate26 => "TaskEnterpriseDate26",
            Field::TaskEnterpriseDate27 => "TaskEnterpriseDate27",
            Field::TaskEnterpriseDate28 => "TaskEnterpriseDate28",
            Field::TaskEnterpriseDate29 => "TaskEnterpriseDate29",
            Field::TaskEnterpriseDate30 => "TaskEnterpriseDate30",
            Field::TaskEnterpriseDuration1 => "TaskEnterpriseDuration1",
            Field::TaskEnterpriseDuration2 => "TaskEnterpriseDuration2",
            Field::TaskEnterpriseDuration3 => "TaskEnterpriseDuration3",
            Field::TaskEnterpriseDuration4 => "TaskEnterpriseDuration4",
            Field::TaskEnterpriseDuration5 => "TaskEnterpriseDuration5",
            Field::TaskEnterpriseDuration6 => "TaskEnterpriseDuration6",
            Field::TaskEnterpriseDuration7 => "TaskEnterpriseDuration7",
            Field::TaskEnterpriseDuration8 => "TaskEnterpriseDuration8",
            Field::TaskEnterpriseDuration9 => "TaskEnterpriseDuration9",
            Field::TaskEnterpriseDuration10 => "TaskEnterpriseDuration10",
            Field::TaskEnterpriseFlag1 => "TaskEnterpriseFlag1",
            Field::TaskEnterpriseFlag2 => "TaskEnterpriseFlag2",
            Field::TaskEnterpriseFlag3 => "TaskEnterpriseFlag3",
            Field::TaskEnterpriseFlag4 => "TaskEnterpriseFlag4",
            Field::TaskEnterpriseFlag5 => "TaskEnterpriseFlag5",
            Field::TaskEnterpriseFlag6 => "TaskEnterpriseFlag6",
            Field::TaskEnterpriseFlag7 => "TaskEnterpriseFlag7",
            Field::TaskEnterpriseFlag8 => "TaskEnterpriseFlag8",
            Field::TaskEnterpriseFlag9 => "TaskEnterpriseFlag9",
            Field::TaskEnterpriseFlag10 => "TaskEnterpriseFlag10",
            Field::TaskEnterpriseFlag11 => "TaskEnterpriseFlag11",
            Field::TaskEnterpriseFlag12 => "TaskEnterpriseFlag12",
            Field::TaskEnterpriseFlag13 => "TaskEnterpriseFlag13",
            Field::TaskEnterpriseFlag14 => "TaskEnterpriseFlag14",
            Field::TaskEnterpriseFlag15 => "TaskEnterpriseFlag15",
            Field::TaskEnterpriseFlag16 => "TaskEnterpriseFlag16",
            Field::TaskEnterpriseFlag17 => "TaskEnterpriseFlag17",
            Field::TaskEnterpriseFlag18 => "TaskEnterpriseFlag18",
            Field::TaskEnterpriseFlag19 => "TaskEnterpriseFlag19",
            Field::TaskEnterpriseFlag20 => "TaskEnterpriseFlag20",
            Field::TaskEnterpriseNumber1 => "TaskEnterpriseNumber1",
            Field::TaskEnterpriseNumber2 => "TaskEnterpriseNumber2",
            Field::TaskEnterpriseNumber3 => "TaskEnterpriseNumber3",
            Field::TaskEnterpriseNumber4 => "TaskEnterpriseNumber4",
            Field::TaskEnterpriseNumber5 => "TaskEnterpriseNumber5",
            Field::TaskEnterpriseNumber6 => "TaskEnterpriseNumber6",
            Field::TaskEnterpriseNumber7 => "TaskEnterpriseNumber7",
            Field::TaskEnterpriseNumber8 => "TaskEnterpriseNumber8",
            Field::TaskEnterpriseNumber9 => "TaskEnterpriseNumber9",
            Field::TaskEnterpriseNumber10 => "TaskEnterpriseNumber10",
            Field::TaskEnterpriseNumber11 => "TaskEnterpriseNumber11",
            Field::TaskEnterpriseNumber12 => "TaskEnterpriseNumber12",
            Field::TaskEnterpriseNumber13 => "TaskEnterpriseNumber13",
            Field::TaskEnterpriseNumber14 => "TaskEnterpriseNumber14",
            Field::TaskEnterpriseNumber15 => "TaskEnterpriseNumber15",
            Field::TaskEnterpriseNumber16 => "TaskEnterpriseNumber16",
            Field::TaskEnterpriseNumber17 => "TaskEnterpriseNumber17",
            Field::TaskEnterpriseNumber18 => "TaskEnterpriseNumber18",
            Field::TaskEnterpriseNumber19 => "TaskEnterpriseNumber19",
            Field::TaskEnterpriseNumber20 => "TaskEnterpriseNumber20",
            Field::TaskEnterpriseNumber21 => "TaskEnterpriseNumber21",
            Field::TaskEnterpriseNumber22 => "TaskEnterpriseNumber22",
            Field::TaskEnterpriseNumber23 => "TaskEnterpriseNumber23",
            Field::TaskEnterpriseNumber24 => "TaskEnterpriseNumber24",
            Field::TaskEnterpriseNumber25 => "TaskEnterpriseNumber25",
            Field::TaskEnterpriseNumber26 => "TaskEnterpriseNumber26",
            Field::TaskEnterpriseNumber27 => "TaskEnterpriseNumber27",
            Field::TaskEnterpriseNumber28 => "TaskEnterpriseNumber28",
            Field::TaskEnterpriseNumber29 => "TaskEnterpriseNumber29",
            Field::TaskEnterpriseNumber30 => "TaskEnterpriseNumber30",
            Field::TaskEnterpriseNumber31 => "TaskEnterpriseNumber31",
            Field::TaskEnterpriseNumber32 => "TaskEnterpriseNumber32",
            Field::TaskEnterpriseNumber33 => "TaskEnterpriseNumber33",
            Field::TaskEnterpriseNumber34 => "TaskEnterpriseNumber34",
            Field::TaskEnterpriseNumber35 => "TaskEnterpriseNumber35",
            Field::TaskEnterpriseNumber36 => "TaskEnterpriseNumber36",
            Field::TaskEnterpriseNumber37 => "TaskEnterpriseNumber37",
            Field::TaskEnterpriseNumber38 => "TaskEnterpriseNumber38",
            Field::TaskEnterpriseNumber39 => "TaskEnterpriseNumber39",
            Field::TaskEnterpriseNumber40 => "TaskEnterpriseNumber40",
            Field::TaskEnterpriseOutlineCode1 => "TaskEnterpriseOutlineCode1",
            Field::TaskEnterpriseOutlineCode2 => "TaskEnterpriseOutlineCode2",
            Field::TaskEnterpriseOutlineCode3 => "TaskEnterpriseOutlineCode3",
            Field::TaskEnterpriseOutlineCode4 => "TaskEnterpriseOutlineCode4",
            Field::TaskEnterpriseOutlineCode5 => "TaskEnterpriseOutlineCode5",
            Field::TaskEnterpriseOutlineCode6 => "TaskEnterpriseOutlineCode6",
            Field::TaskEnterpriseOutlineCode7 => "TaskEnterpriseOutlineCode7",
            Field::TaskEnterpriseOutlineCode8 => "TaskEnterpriseOutlineCode8",
            Field::TaskEnterpriseOutlineCode9 => "TaskEnterpriseOutlineCode9",
            Field::TaskEnterpriseOutlineCode10 => "TaskEnterpriseOutlineCode10",
            Field::TaskEnterpriseOutlineCode11 => "TaskEnterpriseOutlineCode11",
            Field::TaskEnterpriseOutlineCode12 => "TaskEnterpriseOutlineCode12",
            Field::TaskEnterpriseOutlineCode13 => "TaskEnterpriseOutlineCode13",
            Field::TaskEnterpriseOutlineCode14 => "TaskEnterpriseOutlineCode14",
            Field::TaskEnterpriseOutlineCode15 => "TaskEnterpriseOutlineCode15",
            Field::TaskEnterpriseOutlineCode16 => "TaskEnterpriseOutlineCode16",
            Field::TaskEnterpriseOutlineCode17 => "TaskEnterpriseOutlineCode17",
            Field::TaskEnterpriseOutlineCode18 => "TaskEnterpriseOutlineCode18",
            Field::TaskEnterpriseOutlineCode19 => "TaskEnterpriseOutlineCode19",
            Field::TaskEnterpriseOutlineCode20 => "TaskEnterpriseOutlineCode20",
            Field::TaskEnterpriseOutlineCode21 => "TaskEnterpriseOutlineCode21",
            Field::TaskEnterpriseOutlineCode22 => "TaskEnterpriseOutlineCode22",
            Field::TaskEnterpriseOutlineCode23 => "TaskEnterpriseOutlineCode23",
            Field::TaskEnterpriseOutlineCode24 => "TaskEnterpriseOutlineCode24",
            Field::TaskEnterpriseOutlineCode25 => "TaskEnterpriseOutlineCode25",
            Field::TaskEnterpriseOutlineCode26 => "TaskEnterpriseOutlineCode26",
            Field::TaskEnterpriseOutlineCode27 => "TaskEnterpriseOutlineCode27",
            Field::TaskEnterpriseOutlineCode28 => "TaskEnterpriseOutlineCode28",
            Field::TaskEnterpriseOutlineCode29 => "TaskEnterpriseOutlineCode29",
            Field::TaskEnterpriseOutlineCode30 => "TaskEnterpriseOutlineCode30",
            Field::TaskEnterpriseText1 => "TaskEnterpriseText1",
            Field::TaskEnterpriseText2 => "TaskEnterpriseText2",
            Field::TaskEnterpriseText3 => "TaskEnterpriseText3",
            Field::TaskEnterpriseText4 => "TaskEnterpriseText4",
            Field::TaskEnterpriseText5 => "TaskEnterpriseText5",
            Field::TaskEnterpriseText6 => "TaskEnterpriseText6",
            Field::TaskEnterpriseText7 => "TaskEnterpriseText7",
            Field::TaskEnterpriseText8 => "TaskEnterpriseText8",
            Field::TaskEnterpriseText9 => "TaskEnterpriseText9",
            Field::TaskEnterpriseText10 => "TaskEnterpriseText10",
            Field::TaskEnterpriseText11 => "TaskEnterpriseText11",
            Field::TaskEnterpriseText12 => "TaskEnterpriseText12",
            Field::TaskEnterpriseText13 => "TaskEnterpriseText13",
            Field::TaskEnterpriseText14 => "TaskEnterpriseText14",
            Field::TaskEnterpriseText15 => "TaskEnterpriseText15",
            Field::TaskEnterpriseText16 => "TaskEnterpriseText16",
            Field::TaskEnterpriseText17 => "TaskEnterpriseText17",
            Field::TaskEnterpriseText18 => "TaskEnterpriseText18",
            Field::TaskEnterpriseText19 => "TaskEnterpriseText19",
            Field::TaskEnterpriseText20 => "TaskEnterpriseText20",
            Field::TaskEnterpriseText21 => "TaskEnterpriseText21",
            Field::TaskEnterpriseText22 => "TaskEnterpriseText22",
            Field::TaskEnterpriseText23 => "TaskEnterpriseText23",
            Field::TaskEnterpriseText24 => "TaskEnterpriseText24",
            Field::TaskEnterpriseText25 => "TaskEnterpriseText25",
            Field::TaskEnterpriseText26 => "TaskEnterpriseText26",
            Field::TaskEnterpriseText27 => "TaskEnterpriseText27",
            Field::TaskEnterpriseText28 => "TaskEnterpriseText28",
            Field::TaskEnterpriseText29 => "TaskEnterpriseText29",
            Field::TaskEnterpriseText30 => "TaskEnterpriseText30",
            Field::TaskEnterpriseText31 => "TaskEnterpriseText31",
            Field::TaskEnterpriseText32 => "TaskEnterpriseText32",
            Field::TaskEnterpriseText33 => "TaskEnterpriseText33",
            Field::TaskEnterpriseText34 => "TaskEnterpriseText34",
            Field::TaskEnterpriseText35 => "TaskEnterpriseText35",
            Field::TaskEnterpriseText36 => "TaskEnterpriseText36",
            Field::TaskEnterpriseText37 => "TaskEnterpriseText37",
            Field::TaskEnterpriseText38 => "TaskEnterpriseText38",
            Field::TaskEnterpriseText39 => "TaskEnterpriseText39",
            Field::TaskEnterpriseText40 => "TaskEnterpriseText40",
            Field::TaskBaseline1DurationEstimated => "TaskBaseline1DurationEstimated",
            Field::TaskBaseline2DurationEstimated => "TaskBaseline2DurationEstimated",
            Field::TaskBaseline3DurationEstimated => "TaskBaseline3DurationEstimated",
            Field::TaskBaseline4DurationEstimated => "TaskBaseline4DurationEstimated",
            Field::TaskBaseline5DurationEstimated => "TaskBaseline5DurationEstimated",
            Field::TaskBaseline6DurationEstimated => "TaskBaseline6DurationEstimated",
            Field::TaskBaseline7DurationEstimated => "TaskBaseline7DurationEstimated",
            Field::TaskBaseline8DurationEstimated => "TaskBaseline8DurationEstimated",
            Field::TaskBaseline9DurationEstimated => "TaskBaseline9DurationEstimated",
            Field::TaskBaseline10DurationEstimated => "TaskBaseline10DurationEstimated",
            Field::TaskEnterpriseProjectCost1 => "TaskEnterpriseProjectCost1",
            Field::TaskEnterpriseProjectCost2 => "TaskEnterpriseProjectCost2",
            Field::TaskEnterpriseProjectCost3 => "TaskEnterpriseProjectCost3",
            Field::TaskEnterpriseProjectCost4 => "TaskEnterpriseProjectCost4",
            Field::TaskEnterpriseProjectCost5 => "TaskEnterpriseProjectCost5",
            Field::TaskEnterpriseProjectCost6 => "TaskEnterpriseProjectCost6",
            Field::TaskEnterpriseProjectCost7 => "TaskEnterpriseProjectCost7",
            Field::TaskEnterpriseProjectCost8 => "TaskEnterpriseProjectCost8",
            Field::TaskEnterpriseProjectCost9 => "TaskEnterpriseProjectCost9",
            Field::TaskEnterpriseProjectCost10 => "TaskEnterpriseProjectCost10",
            Field::TaskEnterpriseProjectDate1 => "TaskEnterpriseProjectDate1",
            Field::TaskEnterpriseProjectDate2 => "TaskEnterpriseProjectDate2",
            Field::TaskEnterpriseProjectDate3 => "TaskEnterpriseProjectDate3",
            Field::TaskEnterpriseProjectDate4 => "TaskEnterpriseProjectDate4",
            Field::TaskEnterpriseProjectDate5 => "TaskEnterpriseProjectDate5",
            Field::TaskEnterpriseProjectDate6 => "TaskEnterpriseProjectDate6",
            Field::TaskEnterpriseProjectDate7 => "TaskEnterpriseProjectDate7",
            Field::TaskEnterpriseProjectDate8 => "TaskEnterpriseProjectDate8",
            Field::TaskEnterpriseProjectDate9 => "TaskEnterpriseProjectDate9",
            Field::TaskEnterpriseProjectDate10 => "TaskEnterpriseProjectDate10",
            Field::TaskEnterpriseProjectDate11 => "TaskEnterpriseProjectDate11",
            Field::TaskEnterpriseProjectDate12 => "TaskEnterpriseProjectDate12",
            Field::TaskEnterpriseProjectDate13 => "TaskEnterpriseProjectDate13",
            Field::TaskEnterpriseProjectDate14 => "TaskEnterpriseProjectDate14",
            Field::TaskEnterpriseProjectDate15 => "TaskEnterpriseProjectDate15",
            Field::TaskEnterpriseProjectDate16 => "TaskEnterpriseProjectDate16",
            Field::TaskEnterpriseProjectDate17 => "TaskEnterpriseProjectDate17",
            Field::TaskEnterpriseProjectDate18 => "TaskEnterpriseProjectDate18",
            Field::TaskEnterpriseProjectDate19 => "TaskEnterpriseProjectDate19",
            Field::TaskEnterpriseProjectDate20 => "TaskEnterpriseProjectDate20",
            Field::TaskEnterpriseProjectDate21 => "TaskEnterpriseProjectDate21",
            Field::TaskEnterpriseProjectDate22 => "TaskEnterpriseProjectDate22",
            Field::TaskEnterpriseProjectDate23 => "TaskEnterpriseProjectDate23",
            Field::TaskEnterpriseProjectDate24 => "TaskEnterpriseProjectDate24",
            Field::TaskEnterpriseProjectDate25 => "TaskEnterpriseProjectDate25",
            Field::TaskEnterpriseProjectDate26 => "TaskEnterpriseProjectDate26",
            Field::TaskEnterpriseProjectDate27 => "TaskEnterpriseProjectDate27",
            Field::TaskEnterpriseProjectDate28 => "TaskEnterpriseProjectDate28",
            Field::TaskEnterpriseProjectDate29 => "TaskEnterpriseProjectDate29",
            Field::TaskEnterpriseProjectDate30 => "TaskEnterpriseProjectDate30",
            Field::TaskEnterpriseProjectDuration1 => "TaskEnterpriseProjectDuration1",
            Field::TaskEnterpriseProjectDuration2 => "TaskEnterpriseProjectDuration2",
            Field::TaskEnterpriseProjectDuration3 => "TaskEnterpriseProjectDuration3",
            Field::TaskEnterpriseProjectDuration4 => "TaskEnterpriseProjectDuration4",
            Field::TaskEnterpriseProjectDuration5 => "TaskEnterpriseProjectDuration5",
            Field::TaskEnterpriseProjectDuration6 => "TaskEnterpriseProjectDuration6",
            Field::TaskEnterpriseProjectDuration7 => "TaskEnterpriseProjectDuration7",
            Field::TaskEnterpriseProjectDuration8 => "TaskEnterpriseProjectDuration8",
            Field::TaskEnterpriseProjectDuration9 => "TaskEnterpriseProjectDuration9",
            Field::TaskEnterpriseProjectDuration10 => "TaskEnterpriseProjectDuration10",
            Field::TaskEnterpriseProjectOutlineCode1 => "TaskEnterpriseProjectOutlineCode1",
            Field::TaskEnterpriseProjectOutlineCode2 => "TaskEnterpriseProjectOutlineCode2",
            Field::TaskEnterpriseProjectOutlineCode3 => "TaskEnterpriseProjectOutlineCode3",
            Field::TaskEnterpriseProjectOutlineCode4 => "TaskEnterpriseProjectOutlineCode4",
            Field::TaskEnterpriseProjectOutlineCode5 => "TaskEnterpriseProjectOutlineCode5",
            Field::TaskEnterpriseProjectOutlineCode6 => "TaskEnterpriseProjectOutlineCode6",
            Field::TaskEnterpriseProjectOutlineCode7 => "TaskEnterpriseProjectOutlineCode7",
            Field::TaskEnterpriseProjectOutlineCode8 => "TaskEnterpriseProjectOutlineCode8",
            Field::TaskEnterpriseProjectOutlineCode9 => "TaskEnterpriseProjectOutlineCode9",
            Field::TaskEnterpriseProjectOutlineCode10 => "TaskEnterpriseProjectOutlineCode10",
            Field::TaskEnterpriseProjectOutlineCode11 => "TaskEnterpriseProjectOutlineCode11",
            Field::TaskEnterpriseProjectOutlineCode12 => "TaskEnterpriseProjectOutlineCode12",
            Field::TaskEnterpriseProjectOutlineCode13 => "TaskEnterpriseProjectOutlineCode13",
            Field::TaskEnterpriseProjectOutlineCode14 => "TaskEnterpriseProjectOutlineCode14",
            Field::TaskEnterpriseProjectOutlineCode15 => "TaskEnterpriseProjectOutlineCode15",
            Field::TaskEnterpriseProjectOutlineCode16 => "TaskEnterpriseProjectOutlineCode16",
            Field::TaskEnterpriseProjectOutlineCode17 => "TaskEnterpriseProjectOutlineCode17",
            Field::TaskEnterpriseProjectOutlineCode18 => "TaskEnterpriseProjectOutlineCode18",
            Field::TaskEnterpriseProjectOutlineCode19 => "TaskEnterpriseProjectOutlineCode19",
            Field::TaskEnterpriseProjectOutlineCode20 => "TaskEnterpriseProjectOutlineCode20",
            Field::TaskEnterpriseProjectOutlineCode21 => "TaskEnterpriseProjectOutlineCode21",
            Field::TaskEnterpriseProjectOutlineCode22 => "TaskEnterpriseProjectOutlineCode22",
            Field::TaskEnterpriseProjectOutlineCode23 => "TaskEnterpriseProjectOutlineCode23",
            Field::TaskEnterpriseProjectOutlineCode24 => "TaskEnterpriseProjectOutlineCode24",
            Field::TaskEnterpriseProjectOutlineCode25 => "TaskEnterpriseProjectOutlineCode25",
            Field::TaskEnterpriseProjectOutlineCode26 => "TaskEnterpriseProjectOutlineCode26",
            Field::TaskEnterpriseProjectOutlineCode27 => "TaskEnterpriseProjectOutlineCode27",
            Field::TaskEnterpriseProjectOutlineCode28 => "TaskEnterpriseProjectOutlineCode28",
            Field::TaskEnterpriseProjectOutlineCode29 => "TaskEnterpriseProjectOutlineCode29",
            Field::TaskEnterpriseProjectOutlineCode30 => "TaskEnterpriseProjectOutlineCode30",
            Field::TaskEnterpriseProjectFlag1 => "TaskEnterpriseProjectFlag1",
            Field::TaskEnterpriseProjectFlag2 => "TaskEnterpriseProjectFlag2",
            Field::TaskEnterpriseProjectFlag3 => "TaskEnterpriseProjectFlag3",
            Field::TaskEnterpriseProjectFlag4 => "TaskEnterpriseProjectFlag4",
            Field::TaskEnterpriseProjectFlag5 => "TaskEnterpriseProjectFlag5",
            Field::TaskEnterpriseProjectFlag6 => "TaskEnterpriseProjectFlag6",
            Field::TaskEnterpriseProjectFlag7 => "TaskEnterpriseProjectFlag7",
            Field::TaskEnterpriseProjectFlag8 => "TaskEnterpriseProjectFlag8",
            Field::TaskEnterpriseProjectFlag9 => "TaskEnterpriseProjectFlag9",
            Field::TaskEnterpriseProjectFlag10 => "TaskEnterpriseProjectFlag10",
            Field::TaskEnterpriseProjectFlag11 => "TaskEnterpriseProjectFlag11",
            Field::TaskEnterpriseProjectFlag12 => "TaskEnterpriseProjectFlag12",
            Field::TaskEnterpriseProjectFlag13 => "TaskEnterpriseProjectFlag13",
            Field::TaskEnterpriseProjectFlag14 => "TaskEnterpriseProjectFlag14",
            Field::TaskEnterpriseProjectFlag15 => "TaskEnterpriseProjectFlag15",
            Field::TaskEnterpriseProjectFlag16 => "TaskEnterpriseProjectFlag16",
            Field::TaskEnterpriseProjectFlag17 => "TaskEnterpriseProjectFlag17",
            Field::TaskEnterpriseProjectFlag18 => "TaskEnterpriseProjectFlag18",
            Field::TaskEnterpriseProjectFlag19 => "TaskEnterpriseProjectFlag19",
            Field::TaskEnterpriseProjectFlag20 => "TaskEnterpriseProjectFlag20",
            Field::TaskEnterpriseProjectNumber1 => "TaskEnterpriseProjectNumber1",
            Field::TaskEnterpriseProjectNumber2 => "TaskEnterpriseProjectNumber2",
            Field::TaskEnterpriseProjectNumber3 => "TaskEnterpriseProjectNumber3",
            Field::TaskEnterpriseProjectNumber4 => "TaskEnterpriseProjectNumber4",
            Field::TaskEnterpriseProjectNumber5 => "TaskEnterpriseProjectNumber5",
            Field::TaskEnterpriseProjectNumber6 => "TaskEnterpriseProjectNumber6",
            Field::TaskEnterpriseProjectNumber7 => "TaskEnterpriseProjectNumber7",
            Field::TaskEnterpriseProjectNumber8 => "TaskEnterpriseProjectNumber8",
            Field::TaskEnterpriseProjectNumber9 => "TaskEnterpriseProjectNumber9",
            Field::TaskEnterpriseProjectNumber10 => "TaskEnterpriseProjectNumber10",
            Field::TaskEnterpriseProjectNumber11 => "TaskEnterpriseProjectNumber11",
            Field::TaskEnterpriseProjectNumber12 => "TaskEnterpriseProjectNumber12",
            Field::TaskEnterpriseProjectNumber13 => "TaskEnterpriseProjectNumber13",
            Field::TaskEnterpriseProjectNumber14 => "TaskEnterpriseProjectNumber14",
            Field::TaskEnterpriseProjectNumber15 => "TaskEnterpriseProjectNumber15",
            Field::TaskEnterpriseProjectNumber16 => "TaskEnterpriseProjectNumber16",
            Field::TaskEnterpriseProjectNumber17 => "TaskEnterpriseProjectNumber17",
            Field::TaskEnterpriseProjectNumber18 => "TaskEnterpriseProjectNumber18",
            Field::TaskEnterpriseProjectNumber19 => "TaskEnterpriseProjectNumber19",
            Field::TaskEnterpriseProjectNumber20 => "TaskEnterpriseProjectNumber20",
            Field::TaskEnterpriseProjectNumber21 => "TaskEnterpriseProjectNumber21",
            Field::TaskEnterpriseProjectNumber22 => "TaskEnterpriseProjectNumber22",
            Field::TaskEnterpriseProjectNumber23 => "TaskEnterpriseProjectNumber23",
            Field::TaskEnterpriseProjectNumber24 => "TaskEnterpriseProjectNumber24",
            Field::TaskEnterpriseProjectNumber25 => "TaskEnterpriseProjectNumber25",
            Field::TaskEnterpriseProjectNumber26 => "TaskEnterpriseProjectNumber26",
            Field::TaskEnterpriseProjectNumber27 => "TaskEnterpriseProjectNumber27",
            Field::TaskEnterpriseProjectNumber28 => "TaskEnterpriseProjectNumber28",
            Field::TaskEnterpriseProjectNumber29 => "TaskEnterpriseProjectNumber29",
            Field::TaskEnterpriseProjectNumber30 => "TaskEnterpriseProjectNumber30",
            Field::TaskEnterpriseProjectNumber31 => "TaskEnterpriseProjectNumber31",
            Field::TaskEnterpriseProjectNumber32 => "TaskEnterpriseProjectNumber32",
            Field::TaskEnterpriseProjectNumber33 => "TaskEnterpriseProjectNumber33",
            Field::TaskEnterpriseProjectNumber34 => "TaskEnterpriseProjectNumber34",
            Field::TaskEnterpriseProjectNumber35 => "TaskEnterpriseProjectNumber35",
            Field::TaskEnterpriseProjectNumber36 => "TaskEnterpriseProjectNumber36",
            Field::TaskEnterpriseProjectNumber37 => "TaskEnterpriseProjectNumber37",
            Field::TaskEnterpriseProjectNumber38 => "TaskEnterpriseProjectNumber38",
            Field::TaskEnterpriseProjectNumber39 => "TaskEnterpriseProjectNumber39",
            Field::TaskEnterpriseProjectNumber40 => "TaskEnterpriseProjectNumber40",
            Field::TaskEnterpriseProjectText1 => "TaskEnterpriseProjectText1",
            Field::TaskEnterpriseProjectText2 => "TaskEnterpriseProjectText2",
            Field::TaskEnterpriseProjectText3 => "TaskEnterpriseProjectText3",
            Field::TaskEnterpriseProjectText4 => "TaskEnterpriseProjectText4",
            Field::TaskEnterpriseProjectText5 => "TaskEnterpriseProjectText5",
            Field::TaskEnterpriseProjectText6 => "TaskEnterpriseProjectText6",
            Field::TaskEnterpriseProjectText7 => "TaskEnterpriseProjectText7",
            Field::TaskEnterpriseProjectText8 => "TaskEnterpriseProjectText8",
            Field::TaskEnterpriseProjectText9 => "TaskEnterpriseProjectText9",
            Field::TaskEnterpriseProjectText10 => "TaskEnterpriseProjectText10",
            Field::TaskEnterpriseProjectText11 => "TaskEnterpriseProjectText11",
            Field::TaskEnterpriseProjectText12 => "TaskEnterpriseProjectText12",
            Field::TaskEnterpriseProjectText13 => "TaskEnterpriseProjectText13",
            Field::TaskEnterpriseProjectText14 => "TaskEnterpriseProjectText14",
            Field::TaskEnterpriseProjectText15 => "TaskEnterpriseProjectText15",
            Field::TaskEnterpriseProjectText16 => "TaskEnterpriseProjectText16",
            Field::TaskEnterpriseProjectText17 => "TaskEnterpriseProjectText17",
            Field::TaskEnterpriseProjectText18 => "TaskEnterpriseProjectText18",
            Field::TaskEnterpriseProjectText19 => "TaskEnterpriseProjectText19",
            Field::TaskEnterpriseProjectText20 => "TaskEnterpriseProjectText20",
            Field::TaskEnterpriseProjectText21 => "TaskEnterpriseProjectText21",
            Field::TaskEnterpriseProjectText22 => "TaskEnterpriseProjectText22",
            Field::TaskEnterpriseProjectText23 => "TaskEnterpriseProjectText23",
            Field::TaskEnterpriseProjectText24 => "TaskEnterpriseProjectText24",
            Field::TaskEnterpriseProjectText25 => "TaskEnterpriseProjectText25",
            Field::TaskEnterpriseProjectText26 => "TaskEnterpriseProjectText26",
            Field::TaskEnterpriseProjectText27 => "TaskEnterpriseProjectText27",
            Field::TaskEnterpriseProjectText28 => "TaskEnterpriseProjectText28",
            Field::TaskEnterpriseProjectText29 => "TaskEnterpriseProjectText29",
            Field::TaskEnterpriseProjectText30 => "TaskEnterpriseProjectText30",
            Field::TaskEnterpriseProjectText31 => "TaskEnterpriseProjectText31",
            Field::TaskEnterpriseProjectText32 => "TaskEnterpriseProjectText32",
            Field::TaskEnterpriseProjectText33 => "TaskEnterpriseProjectText33",
            Field::TaskEnterpriseProjectText34 => "TaskEnterpriseProjectText34",
            Field::TaskEnterpriseProjectText35 => "TaskEnterpriseProjectText35",
            Field::TaskEnterpriseProjectText36 => "TaskEnterpriseProjectText36",
            Field::TaskEnterpriseProjectText37 => "TaskEnterpriseProjectText37",
            Field::TaskEnterpriseProjectText38 => "TaskEnterpriseProjectText38",
            Field::TaskEnterpriseProjectText39 => "TaskEnterpriseProjectText39",
            Field::TaskEnterpriseProjectText40 => "TaskEnterpriseProjectText40",
            Field::TaskResourceEnterpriseOutlineCode1 => "TaskResourceEnterpriseOutlineCode1",
            Field::TaskResourceEnterpriseOutlineCode2 => "TaskResourceEnterpriseOutlineCode2",
            Field::TaskResourceEnterpriseOutlineCode3 => "TaskResourceEnterpriseOutlineCode3",
            Field::TaskResourceEnterpriseOutlineCode4 => "TaskResourceEnterpriseOutlineCode4",
            Field::TaskResourceEnterpriseOutlineCode5 => "TaskResourceEnterpriseOutlineCode5",
            Field::TaskResourceEnterpriseOutlineCode6 => "TaskResourceEnterpriseOutlineCode6",
            Field::TaskResourceEnterpriseOutlineCode7 => "TaskResourceEnterpriseOutlineCode7",
            Field::TaskResourceEnterpriseOutlineCode8 => "TaskResourceEnterpriseOutlineCode8",
            Field::TaskResourceEnterpriseOutlineCode9 => "TaskResourceEnterpriseOutlineCode9",
            Field::TaskResourceEnterpriseOutlineCode10 => "TaskResourceEnterpriseOutlineCode10",
            Field::TaskResourceEnterpriseOutlineCode11 => "TaskResourceEnterpriseOutlineCode11",
            Field::TaskResourceEnterpriseOutlineCode12 => "TaskResourceEnterpriseOutlineCode12",
            Field::TaskResourceEnterpriseOutlineCode13 => "TaskResourceEnterpriseOutlineCode13",
            Field::TaskResourceEnterpriseOutlineCode14 => "TaskResourceEnterpriseOutlineCode14",
            Field::TaskResourceEnterpriseOutlineCode15 => "TaskResourceEnterpriseOutlineCode15",
            Field::TaskResourceEnterpriseOutlineCode16 => "TaskResourceEnterpriseOutlineCode16",
            Field::TaskResourceEnterpriseOutlineCode17 => "TaskResourceEnterpriseOutlineCode17",
            Field::TaskResourceEnterpriseOutlineCode18 => "TaskResourceEnterpriseOutlineCode18",
            Field::TaskResourceEnterpriseOutlineCode19 => "TaskResourceEnterpriseOutlineCode19",
            Field::TaskResourceEnterpriseOutlineCode20 => "TaskResourceEnterpriseOutlineCode20",
            Field::TaskResourceEnterpriseOutlineCode21 => "TaskResourceEnterpriseOutlineCode21",
            Field::TaskResourceEnterpriseOutlineCode22 => "TaskResourceEnterpriseOutlineCode22",
            Field::TaskResourceEnterpriseOutlineCode23 => "TaskResourceEnterpriseOutlineCode23",
            Field::TaskResourceEnterpriseOutlineCode24 => "TaskResourceEnterpriseOutlineCode24",
            Field::TaskResourceEnterpriseOutlineCode25 => "TaskResourceEnterpriseOutlineCode25",
            Field::TaskResourceEnterpriseOutlineCode26 => "TaskResourceEnterpriseOutlineCode26",
            Field::TaskResourceEnterpriseOutlineCode27 => "TaskResourceEnterpriseOutlineCode27",
            Field::TaskResourceEnterpriseOutlineCode28 => "TaskResourceEnterpriseOutlineCode28",
            Field::TaskResourceEnterpriseOutlineCode29 => "TaskResourceEnterpriseOutlineCode29",
            Field::TaskResourceEnterpriseRBS => "TaskResourceEnterpriseRBS",
            Field::TaskPhysicalPercentComplete => "TaskPhysicalPercentComplete",
            Field::TaskDemandedRequested => "TaskDemandedRequested",
            Field::TaskStatusIndicator => "TaskStatusIndicator",
            Field::TaskEarnedValueMethod => "TaskEarnedValueMethod",
            Field::TaskResourceEnterpriseMultiValueCode20 => {
                "TaskResourceEnterpriseMultiValueCode20"
            }
            Field::TaskResourceEnterpriseMultiValueCode21 => {
                "TaskResourceEnterpriseMultiValueCode21"
            }
            Field::TaskResourceEnterpriseMultiValueCode22 => {
                "TaskResourceEnterpriseMultiValueCode22"
            }
            Field::TaskResourceEnterpriseMultiValueCode23 => {
                "TaskResourceEnterpriseMultiValueCode23"
            }
            Field::TaskResourceEnterpriseMultiValueCode24 => {
                "TaskResourceEnterpriseMultiValueCode24"
            }
            Field::TaskResourceEnterpriseMultiValueCode25 => {
                "TaskResourceEnterpriseMultiValueCode25"
            }
            Field::TaskResourceEnterpriseMultiValueCode26 => {
                "TaskResourceEnterpriseMultiValueCode26"
            }
            Field::TaskResourceEnterpriseMultiValueCode27 => {
                "TaskResourceEnterpriseMultiValueCode27"
            }
            Field::TaskResourceEnterpriseMultiValueCode28 => {
                "TaskResourceEnterpriseMultiValueCode28"
            }
            Field::TaskResourceEnterpriseMultiValueCode29 => {
                "TaskResourceEnterpriseMultiValueCode29"
            }
            Field::TaskActualWorkProtected => "TaskActualWorkProtected",
            Field::TaskActualOvertimeWorkProtected => "TaskActualOvertimeWorkProtected",
            Field::TaskGuid => "TaskGuid",
            Field::TaskCalendarGuid => "TaskCalendarGuid",
            Field::TaskDeliverableGuid => "TaskDeliverableGuid",
            Field::TaskDeliverableType => "TaskDeliverableType",
            Field::TaskDeliverableStart => "TaskDeliverableStart",
            Field::TaskDeliverableFinish => "TaskDeliverableFinish",
            Field::TaskIsPublished => "TaskIsPublished",
            Field::TaskStatusManagerName => "TaskStatusManagerName",
            Field::TaskErrorMessage => "TaskErrorMessage",
            Field::TaskAssignmentOwner => "TaskAssignmentOwner",
            Field::TaskBudgetWork => "TaskBudgetWork",
            Field::TaskBudgetCost => "TaskBudgetCost",
            Field::TaskBaselineFixedCostAccrual => "TaskBaselineFixedCostAccrual",
            Field::TaskBaselineDeliverableStart => "TaskBaselineDeliverableStart",
            Field::TaskBaselineDeliverableFinish => "TaskBaselineDeliverableFinish",
            Field::TaskBaselineBudgetWork => "TaskBaselineBudgetWork",
            Field::TaskBaselineBudgetCost => "TaskBaselineBudgetCost",
            Field::TaskBaseline1FixedCostAccrual => "TaskBaseline1FixedCostAccrual",
            Field::TaskBaseline1DeliverableStart => "TaskBaseline1DeliverableStart",
            Field::TaskBaseline1DeliverableFinish => "TaskBaseline1DeliverableFinish",
            Field::TaskBaseline1BudgetWork => "TaskBaseline1BudgetWork",
            Field::TaskBaseline1BudgetCost => "TaskBaseline1BudgetCost",
            Field::TaskBaseline2FixedCostAccrual => "TaskBaseline2FixedCostAccrual",
            Field::TaskBaseline2DeliverableStart => "TaskBaseline2DeliverableStart",
            Field::TaskBaseline2DeliverableFinish => "TaskBaseline2DeliverableFinish",
            Field::TaskBaseline2BudgetWork => "TaskBaseline2BudgetWork",
            Field::TaskBaseline2BudgetCost => "TaskBaseline2BudgetCost",
            Field::TaskBaseline3FixedCostAccrual => "TaskBaseline3FixedCostAccrual",
            Field::TaskBaseline3DeliverableStart => "TaskBaseline3DeliverableStart",
            Field::TaskBaseline3DeliverableFinish => "TaskBaseline3DeliverableFinish",
            Field::TaskBaseline3BudgetWork => "TaskBaseline3BudgetWork",
            Field::TaskBaseline3BudgetCost => "TaskBaseline3BudgetCost",
            Field::TaskBaseline4FixedCostAccrual => "TaskBaseline4FixedCostAccrual",
            Field::TaskBaseline4DeliverableStart => "TaskBaseline4DeliverableStart",
            Field::TaskBaseline4DeliverableFinish => "TaskBaseline4DeliverableFinish",
            Field::TaskBaseline4BudgetWork => "TaskBaseline4BudgetWork",
            Field::TaskBaseline4BudgetCost => "TaskBaseline4BudgetCost",
            Field::TaskBaseline5FixedCostAccrual => "TaskBaseline5FixedCostAccrual",
            Field::TaskBaseline5DeliverableStart => "TaskBaseline5DeliverableStart",
            Field::TaskBaseline5DeliverableFinish => "TaskBaseline5DeliverableFinish",
            Field::TaskBaseline5BudgetWork => "TaskBaseline5BudgetWork",
            Field::TaskBaseline5BudgetCost => "TaskBaseline5BudgetCost",
            Field::TaskBaseline6FixedCostAccrual => "TaskBaseline6FixedCostAccrual",
            Field::TaskBaseline6DeliverableStart => "TaskBaseline6DeliverableStart",
            Field::TaskBaseline6DeliverableFinish => "TaskBaseline6DeliverableFinish",
            Field::TaskBaseline6BudgetWork => "TaskBaseline6BudgetWork",
            Field::TaskBaseline6BudgetCost => "TaskBaseline6BudgetCost",
            Field::TaskBaseline7FixedCostAccrual => "TaskBaseline7FixedCostAccrual",
            Field::TaskBaseline7DeliverableStart => "TaskBaseline7DeliverableStart",
            Field::TaskBaseline7DeliverableFinish => "TaskBaseline7DeliverableFinish",
            Field::TaskBaseline7BudgetWork => "TaskBaseline7BudgetWork",
            Field::TaskBaseline7BudgetCost => "TaskBaseline7BudgetCost",
            Field::TaskBaseline8FixedCostAccrual => "TaskBaseline8FixedCostAccrual",
            Field::TaskBaseline8DeliverableStart => "TaskBaseline8DeliverableStart",
            Field::TaskBaseline8DeliverableFinish => "TaskBaseline8DeliverableFinish",
            Field::TaskBaseline8BudgetWork => "TaskBaseline8BudgetWork",
            Field::TaskBaseline8BudgetCost => "TaskBaseline8BudgetCost",
            Field::TaskBaseline9FixedCostAccrual => "TaskBaseline9FixedCostAccrual",
            Field::TaskBaseline9DeliverableStart => "TaskBaseline9DeliverableStart",
            Field::TaskBaseline9DeliverableFinish => "TaskBaseline9DeliverableFinish",
            Field::TaskBaseline9BudgetWork => "TaskBaseline9BudgetWork",
            Field::TaskBaseline9BudgetCost => "TaskBaseline9BudgetCost",
            Field::TaskBaseline10FixedCostAccrual => "TaskBaseline10FixedCostAccrual",
            Field::TaskBaseline10DeliverableStart => "TaskBaseline10DeliverableStart",
            Field::TaskBaseline10DeliverableFinish => "TaskBaseline10DeliverableFinish",
            Field::TaskBaseline10BudgetWork => "TaskBaseline10BudgetWork",
            Field::TaskBaseline10BudgetCost => "TaskBaseline10BudgetCost",
            Field::TaskRecalcFlags => "TaskRecalcFlags",
            Field::TaskDeliverableName => "TaskDeliverableName",
            Field::TaskActive => "TaskActive",
            Field::TaskManual => "TaskManual",
            Field::TaskPlaceholder => "TaskPlaceholder",
            Field::TaskWarning => "TaskWarning",
            Field::TaskStartText => "TaskStartText",
            Field::TaskFinishText => "TaskFinishText",
            Field::TaskDurationText => "TaskDurationText",
            Field::TaskIsStartValid => "TaskIsStartValid",
            Field::TaskIsFinishValid => "TaskIsFinishValid",
            Field::TaskIsDurationValid => "TaskIsDurationValid",
            Field::TaskBaselineStartText => "TaskBaselineStartText",
            Field::TaskBaselineFinishText => "TaskBaselineFinishText",
            Field::TaskBaselineDurationText => "TaskBaselineDurationText",
            Field::TaskBaseline1StartText => "TaskBaseline1StartText",
            Field::TaskBaseline1FinishText => "TaskBaseline1FinishText",
            Field::TaskBaseline1DurationText => "TaskBaseline1DurationText",
            Field::TaskBaseline2StartText => "TaskBaseline2StartText",
            Field::TaskBaseline2FinishText => "TaskBaseline2FinishText",
            Field::TaskBaseline2DurationText => "TaskBaseline2DurationText",
            Field::TaskBaseline3StartText => "TaskBaseline3StartText",
            Field::TaskBaseline3FinishText => "TaskBaseline3FinishText",
            Field::TaskBaseline3DurationText => "TaskBaseline3DurationText",
            Field::TaskBaseline4StartText => "TaskBaseline4StartText",
            Field::TaskBaseline4FinishText => "TaskBaseline4FinishText",
            Field::TaskBaseline4DurationText => "TaskBaseline4DurationText",
            Field::TaskBaseline5StartText => "TaskBaseline5StartText",
            Field::TaskBaseline5FinishText => "TaskBaseline5FinishText",
            Field::TaskBaseline5DurationText => "TaskBaseline5DurationText",
            Field::TaskBaseline6StartText => "TaskBaseline6StartText",
            Field::TaskBaseline6FinishText => "TaskBaseline6FinishText",
            Field::TaskBaseline6DurationText => "TaskBaseline6DurationText",
            Field::TaskBaseline7StartText => "TaskBaseline7StartText",
            Field::TaskBaseline7FinishText => "TaskBaseline7FinishText",
            Field::TaskBaseline7DurationText => "TaskBaseline7DurationText",
            Field::TaskBaseline8StartText => "TaskBaseline8StartText",
            Field::TaskBaseline8FinishText => "TaskBaseline8FinishText",
            Field::TaskBaseline8DurationText => "TaskBaseline8DurationText",
            Field::TaskBaseline9StartText => "TaskBaseline9StartText",
            Field::TaskBaseline9FinishText => "TaskBaseline9FinishText",
            Field::TaskBaseline9DurationText => "TaskBaseline9DurationText",
            Field::TaskBaseline10StartText => "TaskBaseline10StartText",
            Field::TaskBaseline10FinishText => "TaskBaseline10FinishText",
            Field::TaskBaseline10DurationText => "TaskBaseline10DurationText",
            Field::TaskIgnoreWarnings => "TaskIgnoreWarnings",
            Field::TaskAssignmentPeakUnits => "TaskAssignmentPeakUnits",
            Field::TaskScheduledStart => "TaskScheduledStart",
            Field::TaskScheduledFinish => "TaskScheduledFinish",
            Field::TaskScheduledDuration => "TaskScheduledDuration",
            Field::TaskPathDrivingPredecessor => "TaskPathDrivingPredecessor",
            Field::TaskPathPredecessor => "TaskPathPredecessor",
            Field::TaskPathDrivenSuccessor => "TaskPathDrivenSuccessor",
            Field::TaskPathSuccessor => "TaskPathSuccessor",
            Field::TaskSummaryName => "TaskSummaryName",
            Field::ResourceID => "ResourceID",
            Field::ResourceName => "ResourceName",
            Field::ResourceInitials => "ResourceInitials",
            Field::ResourceGroup => "ResourceGroup",
            Field::ResourceMaxUnits => "ResourceMaxUnits",
            Field::ResourceBaseCalendar => "ResourceBaseCalendar",
            Field::ResourceStandardRate => "ResourceStandardRate",
            Field::ResourceOvertimeRate => "ResourceOvertimeRate",
            Field::ResourceText1 => "ResourceText1",
            Field::ResourceText2 => "ResourceText2",
            Field::ResourceCode => "ResourceCode",
            Field::ResourceActualCost => "ResourceActualCost",
            Field::ResourceCost => "ResourceCost",
            Field::ResourceWork => "ResourceWork",
            Field::ResourceActualWork => "ResourceActualWork",
            Field::ResourceBaselineWork => "ResourceBaselineWork",
            Field::ResourceOvertimeWork => "ResourceOvertimeWork",
            Field::ResourceBaselineCost => "ResourceBaselineCost",
            Field::ResourceCostPerUse => "ResourceCostPerUse",
            Field::ResourceAccrueAt => "ResourceAccrueAt",
            Field::ResourceNotes => "ResourceNotes",
            Field::ResourceRemainingCost => "ResourceRemainingCost",
            Field::ResourceRemainingWork => "ResourceRemainingWork",
            Field::ResourceWorkVariance => "ResourceWorkVariance",
            Field::ResourceCostVariance => "ResourceCostVariance",
            Field::ResourceOverallocated => "ResourceOverallocated",
            Field::ResourcePeakUnits => "ResourcePeakUnits",
            Field::ResourceUniqueID => "ResourceUniqueID",
            Field::ResourceSheetNotes => "ResourceSheetNotes",
            Field::ResourcePercentWorkComplete => "ResourcePercentWorkComplete",
            Field::ResourceText3 => "ResourceText3",
            Field::ResourceText4 => "ResourceText4",
            Field::ResourceText5 => "ResourceText5",
            Field::ResourceObjects => "ResourceObjects",
            Field::ResourceLinkedFields => "ResourceLinkedFields",
            Field::ResourceEMailAddress => "ResourceEMailAddress",
            Field::ResourceRegularWork => "ResourceRegularWork",
            Field::ResourceActualOvertimeWork => "ResourceActualOvertimeWork",
            Field::ResourceRemainingOvertimeWork => "ResourceRemainingOvertimeWork",
            Field::ResourceOvertimeCost => "ResourceOvertimeCost",
            Field::ResourceActualOvertimeCost => "ResourceActualOvertimeCost",
            Field::ResourceRemainingOvertimeCost => "ResourceRemainingOvertimeCost",
            Field::ResourceBCWS => "ResourceBCWS",
            Field::ResourceBCWP => "ResourceBCWP",
            Field::ResourceACWP => "ResourceACWP",
            Field::ResourceSV => "ResourceSV",
            Field::ResourceAvailableFrom => "ResourceAvailableFrom",
            Field::ResourceAvailableTo => "ResourceAvailableTo",
            Field::ResourceIndicators => "ResourceIndicators",
            Field::ResourceText6 => "ResourceText6",
            Field::ResourceText7 => "ResourceText7",
            Field::ResourceText8 => "ResourceText8",
            Field::ResourceText9 => "ResourceText9",
            Field::ResourceText10 => "ResourceText10",
            Field::ResourceStart1 => "ResourceStart1",
            Field::ResourceStart2 => "ResourceStart2",
            Field::ResourceStart3 => "ResourceStart3",
            Field::ResourceStart4 => "ResourceStart4",
            Field::ResourceStart5 => "ResourceStart5",
            Field::ResourceFinish1 => "ResourceFinish1",
            Field::ResourceFinish2 => "ResourceFinish2",
            Field::ResourceFinish3 => "ResourceFinish3",
            Field::ResourceFinish4 => "ResourceFinish4",
            Field::ResourceFinish5 => "ResourceFinish5",
            Field::ResourceNumber1 => "ResourceNumber1",
            Field::ResourceNumber2 => "ResourceNumber2",
            Field::ResourceNumber3 => "ResourceNumber3",
            Field::ResourceNumber4 => "ResourceNumber4",
            Field::ResourceNumber5 => "ResourceNumber5",
            Field::ResourceDuration1 => "ResourceDuration1",
            Field::ResourceDuration2 => "ResourceDuration2",
            Field::ResourceDuration3 => "ResourceDuration3",
            Field::ResourceCost1 => "ResourceCost1",
            Field::ResourceCost2 => "ResourceCost2",
            Field::ResourceCost3 => "ResourceCost3",
            Field::ResourceFlag10 => "ResourceFlag10",
            Field::ResourceFlag1 => "ResourceFlag1",
            Field::ResourceFlag2 => "ResourceFlag2",
            Field::ResourceFlag3 => "ResourceFlag3",
            Field::ResourceFlag4 => "ResourceFlag4",
            Field::ResourceFlag5 => "ResourceFlag5",
            Field::ResourceFlag6 => "ResourceFlag6",
            Field::ResourceFlag7 => "ResourceFlag7",
            Field::ResourceFlag8 => "ResourceFlag8",
            Field::ResourceFlag9 => "ResourceFlag9",
            Field::ResourceHyperlink => "ResourceHyperlink",
            Field::ResourceHyperlinkAddress => "ResourceHyperlinkAddress",
            Field::ResourceHyperlinkSubAddress => "ResourceHyperlinkSubAddress",
            Field::ResourceHyperlinkHref => "ResourceHyperlinkHref",
            Field::ResourceIsAssignment => "ResourceIsAssignment",
            Field::ResourceTaskSummaryName => "ResourceTaskSummaryName",
            Field::ResourceCanLevel => "ResourceCanLevel",
            Field::ResourceWorkContour => "ResourceWorkContour",
            Field::ResourceCost4 => "ResourceCost4",
            Field::ResourceCost5 => "ResourceCost5",
            Field::ResourceCost6 => "ResourceCost6",
            Field::ResourceCost7 => "ResourceCost7",
            Field::ResourceCost8 => "ResourceCost8",
            Field::ResourceCost9 => "ResourceCost9",
            Field::ResourceCost10 => "ResourceCost10",
            Field::ResourceDate1 => "ResourceDate1",
            Field::ResourceDate2 => "ResourceDate2",
            Field::ResourceDate3 => "ResourceDate3",
            Field::ResourceDate4 => "ResourceDate4",
            Field::ResourceDate5 => "ResourceDate5",
            Field::ResourceDate6 => "ResourceDate6",
            Field::ResourceDate7 => "ResourceDate7",
            Field::ResourceDate8 => "ResourceDate8",
            Field::ResourceDate9 => "ResourceDate9",
            Field::ResourceDate10 => "ResourceDate10",
            Field::ResourceDuration4 => "ResourceDuration4",
            Field::ResourceDuration5 => "ResourceDuration5",
            Field::ResourceDuration6 => "ResourceDuration6",
            Field::ResourceDuration7 => "ResourceDuration7",
            Field::ResourceDuration8 => "ResourceDuration8",
            Field::ResourceDuration9 => "ResourceDuration9",
            Field::ResourceDuration10 => "ResourceDuration10",
            Field::ResourceFinish6 => "ResourceFinish6",
            Field::ResourceFinish7 => "ResourceFinish7",
            Field::ResourceFinish8 => "ResourceFinish8",
            Field::ResourceFinish9 => "ResourceFinish9",
            Field::ResourceFinish10 => "ResourceFinish10",
            Field::ResourceFlag11 => "ResourceFlag11",
            Field::ResourceFlag12 => "ResourceFlag12",
            Field::ResourceFlag13 => "ResourceFlag13",
            Field::ResourceFlag14 => "ResourceFlag14",
            Field::ResourceFlag15 => "ResourceFlag15",
            Field::ResourceFlag16 => "ResourceFlag16",
            Field::ResourceFlag17 => "ResourceFlag17",
            Field::ResourceFlag18 => "ResourceFlag18",
            Field::ResourceFlag19 => "ResourceFlag19",
            Field::ResourceFlag20 => "ResourceFlag20",
            Field::ResourceNumber6 => "ResourceNumber6",
            Field::ResourceNumber7 => "ResourceNumber7",
            Field::ResourceNumber8 => "ResourceNumber8",
            Field::ResourceNumber9 => "ResourceNumber9",
            Field::ResourceNumber10 => "ResourceNumber10",
            Field::ResourceNumber11 => "ResourceNumber11",
            Field::ResourceNumber12 => "ResourceNumber12",
            Field::ResourceNumber13 => "ResourceNumber13",
            Field::ResourceNumber14 => "ResourceNumber14",
            Field::ResourceNumber15 => "ResourceNumber15",
            Field::ResourceNumber16 => "ResourceNumber16",
            Field::ResourceNumber17 => "ResourceNumber17",
            Field::ResourceNumber18 => "ResourceNumber18",
            Field::ResourceNumber19 => "ResourceNumber19",
            Field::ResourceNumber20 => "ResourceNumber20",
            Field::ResourceStart6 => "ResourceStart6",
            Field::ResourceStart7 => "ResourceStart7",
            Field::ResourceStart8 => "ResourceStart8",
            Field::ResourceStart9 => "ResourceStart9",
            Field::ResourceStart10 => "ResourceStart10",
            Field::ResourceText11 => "ResourceText11",
            Field::ResourceText12 => "ResourceText12",
            Field::ResourceText13 => "ResourceText13",
            Field::ResourceText14 => "ResourceText14",
            Field::ResourceText15 => "ResourceText15",
            Field::ResourceText16 => "ResourceText16",
            Field::ResourceText17 => "ResourceText17",
            Field::ResourceText18 => "ResourceText18",
            Field::ResourceText19 => "ResourceText19",
            Field::ResourceText20 => "ResourceText20",
            Field::ResourceText21 => "ResourceText21",
            Field::ResourceText22 => "ResourceText22",
            Field::ResourceText23 => "ResourceText23",
            Field::ResourceText24 => "ResourceText24",
            Field::ResourceText25 => "ResourceText25",
            Field::ResourceText26 => "ResourceText26",
            Field::ResourceText27 => "ResourceText27",
            Field::ResourceText28 => "ResourceText28",
            Field::ResourceText29 => "ResourceText29",
            Field::ResourceText30 => "ResourceText30",
            Field::ResourcePhonetics => "ResourcePhonetics",
            Field::ResourceIndex => "ResourceIndex",
            Field::ResourceAssignmentDelay => "ResourceAssignmentDelay",
            Field::ResourceAssignmentUnits => "ResourceAssignmentUnits",
            Field::ResourceBaselineStart => "ResourceBaselineStart",
            Field::ResourceBaselineFinish => "ResourceBaselineFinish",
            Field::ResourceConfirmed => "ResourceConfirmed",
            Field::ResourceFinish => "ResourceFinish",
            Field::ResourceLevelingDelay => "ResourceLevelingDelay",
            Field::ResourceResponsePending => "ResourceResponsePending",
            Field::ResourceStart => "ResourceStart",
            Field::ResourceTeamStatusPending => "ResourceTeamStatusPending",
            Field::ResourceUpdateNeeded => "ResourceUpdateNeeded",
            Field::ResourceCV => "ResourceCV",
            Field::ResourceCostRateTable => "ResourceCostRateTable",
            Field::ResourceWorkgroup => "ResourceWorkgroup",
            Field::ResourceProject => "ResourceProject",
            Field::ResourceOutlineCode1 => "ResourceOutlineCode1",
            Field::ResourceOutlineCode2 => "ResourceOutlineCode2",
            Field::ResourceOutlineCode3 => "ResourceOutlineCode3",
            Field::ResourceOutlineCode4 => "ResourceOutlineCode4",
            Field::ResourceOutlineCode5 => "ResourceOutlineCode5",
            Field::ResourceOutlineCode6 => "ResourceOutlineCode6",
            Field::ResourceOutlineCode7 => "ResourceOutlineCode7",
            Field::ResourceOutlineCode8 => "ResourceOutlineCode8",
            Field::ResourceOutlineCode9 => "ResourceOutlineCode9",
            Field::ResourceOutlineCode10 => "ResourceOutlineCode10",
            Field::ResourceMaterialLabel => "ResourceMaterialLabel",
            Field::ResourceType => "ResourceType",
            Field::ResourceVAC => "ResourceVAC",
            Field::ResourceGroupBySummary => "ResourceGroupBySummary",
            Field::ResourceWindowsUserAccount => "ResourceWindowsUserAccount",
            Field::ResourceHyperlinkScreenTip => "ResourceHyperlinkScreenTip",
            Field::ResourceWBS => "ResourceWBS",
            Field::ResourceBaseline1Work => "ResourceBaseline1Work",
            Field::ResourceBaseline1Cost => "ResourceBaseline1Cost",
            Field::ResourceBaseline1Start => "ResourceBaseline1Start",
            Field::ResourceBaseline1Finish => "ResourceBaseline1Finish",
            Field::ResourceBaseline2Work => "ResourceBaseline2Work",
            Field::ResourceBaseline2Cost => "ResourceBaseline2Cost",
            Field::ResourceBaseline2Start => "ResourceBaseline2Start",
            Field::ResourceBaseline2Finish => "ResourceBaseline2Finish",
            Field::ResourceBaseline3Work => "ResourceBaseline3Work",
            Field::ResourceBaseline3Cost => "ResourceBaseline3Cost",
            Field::ResourceBaseline3Start => "ResourceBaseline3Start",
            Field::ResourceBaseline3Finish => "ResourceBaseline3Finish",
            Field::ResourceBaseline4Work => "ResourceBaseline4Work",
            Field::ResourceBaseline4Cost => "ResourceBaseline4Cost",
            Field::ResourceBaseline4Start => "ResourceBaseline4Start",
            Field::ResourceBaseline4Finish => "ResourceBaseline4Finish",
            Field::ResourceBaseline5Work => "ResourceBaseline5Work",
            Field::ResourceBaseline5Cost => "ResourceBaseline5Cost",
            Field::ResourceBaseline5Start => "ResourceBaseline5Start",
            Field::ResourceBaseline5Finish => "ResourceBaseline5Finish",
            Field::ResourceBaseline6Work => "ResourceBaseline6Work",
            Field::ResourceBaseline6Cost => "ResourceBaseline6Cost",
            Field::ResourceBaseline6Start => "ResourceBaseline6Start",
            Field::ResourceBaseline6Finish => "ResourceBaseline6Finish",
            Field::ResourceBaseline7Work => "ResourceBaseline7Work",
            Field::ResourceBaseline7Cost => "ResourceBaseline7Cost",
            Field::ResourceBaseline7Start => "ResourceBaseline7Start",
            Field::ResourceBaseline7Finish => "ResourceBaseline7Finish",
            Field::ResourceBaseline8Work => "ResourceBaseline8Work",
            Field::ResourceBaseline8Cost => "ResourceBaseline8Cost",
            Field::ResourceBaseline8Start => "ResourceBaseline8Start",
            Field::ResourceBaseline8Finish => "ResourceBaseline8Finish",
            Field::ResourceBaseline9Work => "ResourceBaseline9Work",
            Field::ResourceBaseline9Cost => "ResourceBaseline9Cost",
            Field::ResourceBaseline9Start => "ResourceBaseline9Start",
            Field::ResourceBaseline9Finish => "ResourceBaseline9Finish",
            Field::ResourceBaseline10Work => "ResourceBaseline10Work",
            Field::ResourceBaseline10Cost => "ResourceBaseline10Cost",
            Field::ResourceBaseline10Start => "ResourceBaseline10Start",
            Field::ResourceBaseline10Finish => "ResourceBaseline10Finish",
            Field::ResourceEnterpriseUniqueID => "ResourceEnterpriseUniqueID",
            Field::ResourceEnterpriseCost1 => "ResourceEnterpriseCost1",
            Field::ResourceEnterpriseCost2 => "ResourceEnterpriseCost2",
            Field::ResourceEnterpriseCost3 => "ResourceEnterpriseCost3",
            Field::ResourceEnterpriseCost4 => "ResourceEnterpriseCost4",
            Field::ResourceEnterpriseCost5 => "ResourceEnterpriseCost5",
            Field::ResourceEnterpriseCost6 => "ResourceEnterpriseCost6",
            Field::ResourceEnterpriseCost7 => "ResourceEnterpriseCost7",
            Field::ResourceEnterpriseCost8 => "ResourceEnterpriseCost8",
            Field::ResourceEnterpriseCost9 => "ResourceEnterpriseCost9",
            Field::ResourceEnterpriseCost10 => "ResourceEnterpriseCost10",
            Field::ResourceEnterpriseDate1 => "ResourceEnterpriseDate1",
            Field::ResourceEnterpriseDate2 => "ResourceEnterpriseDate2",
            Field::ResourceEnterpriseDate3 => "ResourceEnterpriseDate3",
            Field::ResourceEnterpriseDate4 => "ResourceEnterpriseDate4",
            Field::ResourceEnterpriseDate5 => "ResourceEnterpriseDate5",
            Field::ResourceEnterpriseDate6 => "ResourceEnterpriseDate6",
            Field::ResourceEnterpriseDate7 => "ResourceEnterpriseDate7",
            Field::ResourceEnterpriseDate8 => "ResourceEnterpriseDate8",
            Field::ResourceEnterpriseDate9 => "ResourceEnterpriseDate9",
            Field::ResourceEnterpriseDate10 => "ResourceEnterpriseDate10",
            Field::ResourceEnterpriseDate11 => "ResourceEnterpriseDate11",
            Field::ResourceEnterpriseDate12 => "ResourceEnterpriseDate12",
            Field::ResourceEnterpriseDate13 => "ResourceEnterpriseDate13",
            Field::ResourceEnterpriseDate14 => "ResourceEnterpriseDate14",
            Field::ResourceEnterpriseDate15 => "ResourceEnterpriseDate15",
            Field::ResourceEnterpriseDate16 => "ResourceEnterpriseDate16",
            Field::ResourceEnterpriseDate17 => "ResourceEnterpriseDate17",
            Field::ResourceEnterpriseDate18 => "ResourceEnterpriseDate18",
            Field::ResourceEnterpriseDate19 => "ResourceEnterpriseDate19",
            Field::ResourceEnterpriseDate20 => "ResourceEnterpriseDate20",
            Field::ResourceEnterpriseDate21 => "ResourceEnterpriseDate21",
            Field::ResourceEnterpriseDate22 => "ResourceEnterpriseDate22",
            Field::ResourceEnterpriseDate23 => "ResourceEnterpriseDate23",
            Field::ResourceEnterpriseDate24 => "ResourceEnterpriseDate24",
            Field::ResourceEnterpriseDate25 => "ResourceEnterpriseDate25",
            Field::ResourceEnterpriseDate26 => "ResourceEnterpriseDate26",
            Field::ResourceEnterpriseDate27 => "ResourceEnterpriseDate27",
            Field::ResourceEnterpriseDate28 => "ResourceEnterpriseDate28",
            Field::ResourceEnterpriseDate29 => "ResourceEnterpriseDate29",
            Field::ResourceEnterpriseDate30 => "ResourceEnterpriseDate30",
            Field::ResourceEnterpriseDuration1 => "ResourceEnterpriseDuration1",
            Field::ResourceEnterpriseDuration2 => "ResourceEnterpriseDuration2",
            Field::ResourceEnterpriseDuration3 => "ResourceEnterpriseDuration3",
            Field::ResourceEnterpriseDuration4 => "ResourceEnterpriseDuration4",
            Field::ResourceEnterpriseDuration5 => "ResourceEnterpriseDuration5",
            Field::ResourceEnterpriseDuration6 => "ResourceEnterpriseDuration6",
            Field::ResourceEnterpriseDuration7 => "ResourceEnterpriseDuration7",
            Field::ResourceEnterpriseDuration8 => "ResourceEnterpriseDuration8",
            Field::ResourceEnterpriseDuration9 => "ResourceEnterpriseDuration9",
            Field::ResourceEnterpriseDuration10 => "ResourceEnterpriseDuration10",
            Field::ResourceEnterpriseFlag1 => "ResourceEnterpriseFlag1",
            Field::ResourceEnterpriseFlag2 => "ResourceEnterpriseFlag2",
            Field::ResourceEnterpriseFlag3 => "ResourceEnterpriseFlag3",
            Field::ResourceEnterpriseFlag4 => "ResourceEnterpriseFlag4",
            Field::ResourceEnterpriseFlag5 => "ResourceEnterpriseFlag5",
            Field::ResourceEnterpriseFlag6 => "ResourceEnterpriseFlag6",
            Field::ResourceEnterpriseFlag7 => "ResourceEnterpriseFlag7",
            Field::ResourceEnterpriseFlag8 => "ResourceEnterpriseFlag8",
            Field::ResourceEnterpriseFlag9 => "ResourceEnterpriseFlag9",
            Field::ResourceEnterpriseFlag10 => "ResourceEnterpriseFlag10",
            Field::ResourceEnterpriseFlag11 => "ResourceEnterpriseFlag11",
            Field::ResourceEnterpriseFlag12 => "ResourceEnterpriseFlag12",
            Field::ResourceEnterpriseFlag13 => "ResourceEnterpriseFlag13",
            Field::ResourceEnterpriseFlag14 => "ResourceEnterpriseFlag14",
            Field::ResourceEnterpriseFlag15 => "ResourceEnterpriseFlag15",
            Field::ResourceEnterpriseFlag16 => "ResourceEnterpriseFlag16",
            Field::ResourceEnterpriseFlag17 => "ResourceEnterpriseFlag17",
            Field::ResourceEnterpriseFlag18 => "ResourceEnterpriseFlag18",
            Field::ResourceEnterpriseFlag19 => "ResourceEnterpriseFlag19",
            Field::ResourceEnterpriseFlag20 => "ResourceEnterpriseFlag20",
            Field::ResourceEnterpriseNumber1 => "ResourceEnterpriseNumber1",
            Field::ResourceEnterpriseNumber2 => "ResourceEnterpriseNumber2",
            Field::ResourceEnterpriseNumber3 => "ResourceEnterpriseNumber3",
            Field::ResourceEnterpriseNumber4 => "ResourceEnterpriseNumber4",
            Field::ResourceEnterpriseNumber5 => "ResourceEnterpriseNumber5",
            Field::ResourceEnterpriseNumber6 => "ResourceEnterpriseNumber6",
            Field::ResourceEnterpriseNumber7 => "ResourceEnterpriseNumber7",
            Field::ResourceEnterpriseNumber8 => "ResourceEnterpriseNumber8",
            Field::ResourceEnterpriseNumber9 => "ResourceEnterpriseNumber9",
            Field::ResourceEnterpriseNumber10 => "ResourceEnterpriseNumber10",
            Field::ResourceEnterpriseNumber11 => "ResourceEnterpriseNumber11",
            Field::ResourceEnterpriseNumber12 => "ResourceEnterpriseNumber12",
            Field::ResourceEnterpriseNumber13 => "ResourceEnterpriseNumber13",
            Field::ResourceEnterpriseNumber14 => "ResourceEnterpriseNumber14",
            Field::ResourceEnterpriseNumber15 => "ResourceEnterpriseNumber15",
            Field::ResourceEnterpriseNumber16 => "ResourceEnterpriseNumber16",
            Field::ResourceEnterpriseNumber17 => "ResourceEnterpriseNumber17",
            Field::ResourceEnterpriseNumber18 => "ResourceEnterpriseNumber18",
            Field::ResourceEnterpriseNumber19 => "ResourceEnterpriseNumber19",
            Field::ResourceEnterpriseNumber20 => "ResourceEnterpriseNumber20",
            Field::ResourceEnterpriseNumber21 => "ResourceEnterpriseNumber21",
            Field::ResourceEnterpriseNumber22 => "ResourceEnterpriseNumber22",
            Field::ResourceEnterpriseNumber23 => "ResourceEnterpriseNumber23",
            Field::ResourceEnterpriseNumber24 => "ResourceEnterpriseNumber24",
            Field::ResourceEnterpriseNumber25 => "ResourceEnterpriseNumber25",
            Field::ResourceEnterpriseNumber26 => "ResourceEnterpriseNumber26",
            Field::ResourceEnterpriseNumber27 => "ResourceEnterpriseNumber27",
            Field::ResourceEnterpriseNumber28 => "ResourceEnterpriseNumber28",
            Field::ResourceEnterpriseNumber29 => "ResourceEnterpriseNumber29",
            Field::ResourceEnterpriseNumber30 => "ResourceEnterpriseNumber30",
            Field::ResourceEnterpriseNumber31 => "ResourceEnterpriseNumber31",
            Field::ResourceEnterpriseNumber32 => "ResourceEnterpriseNumber32",
            Field::ResourceEnterpriseNumber33 => "ResourceEnterpriseNumber33",
            Field::ResourceEnterpriseNumber34 => "ResourceEnterpriseNumber34",
            Field::ResourceEnterpriseNumber35 => "ResourceEnterpriseNumber35",
            Field::ResourceEnterpriseNumber36 => "ResourceEnterpriseNumber36",
            Field::ResourceEnterpriseNumber37 => "ResourceEnterpriseNumber37",
            Field::ResourceEnterpriseNumber38 => "ResourceEnterpriseNumber38",
            Field::ResourceEnterpriseNumber39 => "ResourceEnterpriseNumber39",
            Field::ResourceEnterpriseNumber40 => "ResourceEnterpriseNumber40",
            Field::ResourceEnterpriseOutlineCode1 => "ResourceEnterpriseOutlineCode1",
            Field::ResourceEnterpriseOutlineCode2 => "ResourceEnterpriseOutlineCode2",
            Field::ResourceEnterpriseOutlineCode3 => "ResourceEnterpriseOutlineCode3",
            Field::ResourceEnterpriseOutlineCode4 => "ResourceEnterpriseOutlineCode4",
            Field::ResourceEnterpriseOutlineCode5 => "ResourceEnterpriseOutlineCode5",
            Field::ResourceEnterpriseOutlineCode6 => "ResourceEnterpriseOutlineCode6",
            Field::ResourceEnterpriseOutlineCode7 => "ResourceEnterpriseOutlineCode7",
            Field::ResourceEnterpriseOutlineCode8 => "ResourceEnterpriseOutlineCode8",
            Field::ResourceEnterpriseOutlineCode9 => "ResourceEnterpriseOutlineCode9",
            Field::ResourceEnterpriseOutlineCode10 => "ResourceEnterpriseOutlineCode10",
            Field::ResourceEnterpriseOutlineCode11 => "ResourceEnterpriseOutlineCode11",
            Field::ResourceEnterpriseOutlineCode12 => "ResourceEnterpriseOutlineCode12",
            Field::ResourceEnterpriseOutlineCode13 => "ResourceEnterpriseOutlineCode13",
            Field::ResourceEnterpriseOutlineCode14 => "ResourceEnterpriseOutlineCode14",
            Field::ResourceEnterpriseOutlineCode15 => "ResourceEnterpriseOutlineCode15",
            Field::ResourceEnterpriseOutlineCode16 => "ResourceEnterpriseOutlineCode16",
            Field::ResourceEnterpriseOutlineCode17 => "ResourceEnterpriseOutlineCode17",
            Field::ResourceEnterpriseOutlineCode18 => "ResourceEnterpriseOutlineCode18",
            Field::ResourceEnterpriseOutlineCode19 => "ResourceEnterpriseOutlineCode19",
            Field::ResourceEnterpriseOutlineCode20 => "ResourceEnterpriseOutlineCode20",
            Field::ResourceEnterpriseOutlineCode21 => "ResourceEnterpriseOutlineCode21",
            Field::ResourceEnterpriseOutlineCode22 => "ResourceEnterpriseOutlineCode22",
            Field::ResourceEnterpriseOutlineCode23 => "ResourceEnterpriseOutlineCode23",
            Field::ResourceEnterpriseOutlineCode24 => "ResourceEnterpriseOutlineCode24",
            Field::ResourceEnterpriseOutlineCode25 => "ResourceEnterpriseOutlineCode25",
            Field::ResourceEnterpriseOutlineCode26 => "ResourceEnterpriseOutlineCode26",
            Field::ResourceEnterpriseOutlineCode27 => "ResourceEnterpriseOutlineCode27",
            Field::ResourceEnterpriseOutlineCode28 => "ResourceEnterpriseOutlineCode28",
            Field::ResourceEnterpriseOutlineCode29 => "ResourceEnterpriseOutlineCode29",
            Field::ResourceEnterpriseRBS => "ResourceEnterpriseRBS",
            Field::ResourceEnterpriseText1 => "ResourceEnterpriseText1",
            Field::ResourceEnterpriseText2 => "ResourceEnterpriseText2",
            Field::ResourceEnterpriseText3 => "ResourceEnterpriseText3",
            Field::ResourceEnterpriseText4 => "ResourceEnterpriseText4",
            Field::ResourceEnterpriseText5 => "ResourceEnterpriseText5",
            Field::ResourceEnterpriseText6 => "ResourceEnterpriseText6",
            Field::ResourceEnterpriseText7 => "ResourceEnterpriseText7",
            Field::ResourceEnterpriseText8 => "ResourceEnterpriseText8",
            Field::ResourceEnterpriseText9 => "ResourceEnterpriseText9",
            Field::ResourceEnterpriseText10 => "ResourceEnterpriseText10",
            Field::ResourceEnterpriseText11 => "ResourceEnterpriseText11",
            Field::ResourceEnterpriseText12 => "ResourceEnterpriseText12",
            Field::ResourceEnterpriseText13 => "ResourceEnterpriseText13",
            Field::ResourceEnterpriseText14 => "ResourceEnterpriseText14",
            Field::ResourceEnterpriseText15 => "ResourceEnterpriseText15",
            Field::ResourceEnterpriseText16 => "ResourceEnterpriseText16",
            Field::ResourceEnterpriseText17 => "ResourceEnterpriseText17",
            Field::ResourceEnterpriseText18 => "ResourceEnterpriseText18",
            Field::ResourceEnterpriseText19 => "ResourceEnterpriseText19",
            Field::ResourceEnterpriseText20 => "ResourceEnterpriseText20",
            Field::ResourceEnterpriseText21 => "ResourceEnterpriseText21",
            Field::ResourceEnterpriseText22 => "ResourceEnterpriseText22",
            Field::ResourceEnterpriseText23 => "ResourceEnterpriseText23",
            Field::ResourceEnterpriseText24 => "ResourceEnterpriseText24",
            Field::ResourceEnterpriseText25 => "ResourceEnterpriseText25",
            Field::ResourceEnterpriseText26 => "ResourceEnterpriseText26",
            Field::ResourceEnterpriseText27 => "ResourceEnterpriseText27",
            Field::ResourceEnterpriseText28 => "ResourceEnterpriseText28",
            Field::ResourceEnterpriseText29 => "ResourceEnterpriseText29",
            Field::ResourceEnterpriseText30 => "ResourceEnterpriseText30",
            Field::ResourceEnterpriseText31 => "ResourceEnterpriseText31",
            Field::ResourceEnterpriseText32 => "ResourceEnterpriseText32",
            Field::ResourceEnterpriseText33 => "ResourceEnterpriseText33",
            Field::ResourceEnterpriseText34 => "ResourceEnterpriseText34",
            Field::ResourceEnterpriseText35 => "ResourceEnterpriseText35",
            Field::ResourceEnterpriseText36 => "ResourceEnterpriseText36",
            Field::ResourceEnterpriseText37 => "ResourceEnterpriseText37",
            Field::ResourceEnterpriseText38 => "ResourceEnterpriseText38",
            Field::ResourceEnterpriseText39 => "ResourceEnterpriseText39",
            Field::ResourceEnterpriseText40 => "ResourceEnterpriseText40",
            Field::ResourceEnterpriseGeneric => "ResourceEnterpriseGeneric",
            Field::ResourceEnterpriseBaseCalendar => "ResourceEnterpriseBaseCalendar",
            Field::ResourceEnterpriseRequiredValues => "ResourceEnterpriseRequiredValues",
            Field::ResourceEnterpriseNameUsed => "ResourceEnterpriseNameUsed",
            Field::ResourceDemandedRequested => "ResourceDemandedRequested",
            Field::ResourceEnterprise => "ResourceEnterprise",
            Field::ResourceEnterpriseIsCheckedOut => "ResourceEnterpriseIsCheckedOut",
            Field::ResourceEnterpriseCheckedOutBy => "ResourceEnterpriseCheckedOutBy",
            Field::ResourceEnterpriseLastModifiedDate => "ResourceEnterpriseLastModifiedDate",
            Field::ResourceEnterpriseTeamMember => "ResourceEnterpriseTeamMember",
            Field::ResourceEnterpriseInactive => "ResourceEnterpriseInactive",
            Field::ResourceBookingType => "ResourceBookingType",
            Field::ResourceEnterpriseMultiValue20 => "ResourceEnterpriseMultiValue20",
            Field::ResourceEnterpriseMultiValue21 => "ResourceEnterpriseMultiValue21",
            Field::ResourceEnterpriseMultiValue22 => "ResourceEnterpriseMultiValue22",
            Field::ResourceEnterpriseMultiValue23 => "ResourceEnterpriseMultiValue23",
            Field::ResourceEnterpriseMultiValue24 => "ResourceEnterpriseMultiValue24",
            Field::ResourceEnterpriseMultiValue25 => "ResourceEnterpriseMultiValue25",
            Field::ResourceEnterpriseMultiValue26 => "ResourceEnterpriseMultiValue26",
            Field::ResourceEnterpriseMultiValue27 => "ResourceEnterpriseMultiValue27",
            Field::ResourceEnterpriseMultiValue28 => "ResourceEnterpriseMultiValue28",
            Field::ResourceEnterpriseMultiValue29 => "ResourceEnterpriseMultiValue29",
            Field::ResourceActualWorkProtected => "ResourceActualWorkProtected",
            Field::ResourceActualOvertimeWorkProtected => "ResourceActualOvertimeWorkProtected",
            Field::ResourceCreated => "ResourceCreated",
            Field::ResourceGuid => "ResourceGuid",
            Field::ResourceCalendarGuid => "ResourceCalendarGuid",
            Field::ResourceTypeIsCost => "ResourceTypeIsCost",
            Field::ResourceErrorMessage => "ResourceErrorMessage",
            Field::ResourceDefaultAssignmentOwner => "ResourceDefaultAssignmentOwner",
            Field::ResourceBudget => "ResourceBudget",
            Field::ResourceBudgetWork => "ResourceBudgetWork",
            Field::ResourceBudgetCost => "ResourceBudgetCost",
            Field::ImportResource => "ImportResource",
            Field::ResourceBaselineBudgetWork => "ResourceBaselineBudgetWork",
            Field::ResourceBaselineBudgetCost => "ResourceBaselineBudgetCost",
            Field::ResourceBaseline1BudgetWork => "ResourceBaseline1BudgetWork",
            Field::ResourceBaseline1BudgetCost => "ResourceBaseline1BudgetCost",
            Field::ResourceBaseline2BudgetWork => "ResourceBaseline2BudgetWork",
            Field::ResourceBaseline2BudgetCost => "ResourceBaseline2BudgetCost",
            Field::ResourceBaseline3BudgetWork => "ResourceBaseline3BudgetWork",
            Field::ResourceBaseline3BudgetCost => "ResourceBaseline3BudgetCost",
            Field::ResourceBaseline4BudgetWork => "ResourceBaseline4BudgetWork",
            Field::ResourceBaseline4BudgetCost => "ResourceBaseline4BudgetCost",
            Field::ResourceBaseline5BudgetWork => "ResourceBaseline5BudgetWork",
            Field::ResourceBaseline5BudgetCost => "ResourceBaseline5BudgetCost",
            Field::ResourceBaseline6BudgetWork => "ResourceBaseline6BudgetWork",
            Field::ResourceBaseline6BudgetCost => "ResourceBaseline6BudgetCost",
            Field::ResourceBaseline7BudgetWork => "ResourceBaseline7BudgetWork",
            Field::ResourceBaseline7BudgetCost => "ResourceBaseline7BudgetCost",
            Field::ResourceBaseline8BudgetWork => "ResourceBaseline8BudgetWork",
            Field::ResourceBaseline8BudgetCost => "ResourceBaseline8BudgetCost",
            Field::ResourceBaseline9BudgetWork => "ResourceBaseline9BudgetWork",
            Field::ResourceBaseline9BudgetCost => "ResourceBaseline9BudgetCost",
            Field::ResourceBaseline10BudgetWork => "ResourceBaseline10BudgetWork",
            Field::ResourceBaseline10BudgetCost => "ResourceBaseline10BudgetCost",
            Field::ResourceIsTeam => "ResourceIsTeam",
            Field::ResourceCostCenter => "ResourceCostCenter",
            Field::ResourceAssignmentBaseLineWork => "ResourceAssignmentBaseLineWork",
            Field::ResourceAssignmentBaseLineCost => "ResourceAssignmentBaseLineCost",
            Field::ResourceAssignmentBaseLineStart => "ResourceAssignmentBaseLineStart",
            Field::ResourceAssignmentBaseLineFinish => "ResourceAssignmentBaseLineFinish",
            Field::ResourceAssignmentBaseLineCostPerUse => "ResourceAssignmentBaseLineCostPerUse",
            Field::ResourceAssignmentGuid => "ResourceAssignmentGuid",
        };
        write!(f, "{}", value)
    }
}

/// File Version
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FileVersion {
    /// File or folder name.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// True if it is a folder.
    #[serde(
        rename = "isFolder",
        alias = "IsFolder",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_folder: Option<bool>,
    /// File or folder last modified DateTime.
    #[serde(
        rename = "modifiedDate",
        alias = "ModifiedDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub modified_date: Option<chrono::NaiveDateTime>,
    /// File or folder size.
    #[serde(
        rename = "size",
        alias = "Size",
        skip_serializing_if = "Option::is_none"
    )]
    pub size: Option<i64>,
    /// File or folder path.
    #[serde(
        rename = "path",
        alias = "Path",
        skip_serializing_if = "Option::is_none"
    )]
    pub path: Option<String>,
    /// File Version ID.
    #[serde(
        rename = "versionId",
        alias = "VersionId",
        skip_serializing_if = "Option::is_none"
    )]
    pub version_id: Option<String>,
    /// Specifies whether the file is (true) or is not (false) the latest version of an file.
    #[serde(
        rename = "isLatest",
        alias = "IsLatest",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_latest: Option<bool>,
}

/// File versions FileVersion.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FileVersions {
    /// File versions FileVersion.
    #[serde(
        rename = "value",
        alias = "Value",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<Vec<FileVersion>>,
}

/// Files list
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FilesList {
    /// Files and folders contained by folder StorageFile.
    #[serde(
        rename = "value",
        alias = "Value",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<Vec<StorageFile>>,
}

/// File upload result
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FilesUploadResult {
    /// List of uploaded file names
    #[serde(
        rename = "uploaded",
        alias = "Uploaded",
        skip_serializing_if = "Option::is_none"
    )]
    pub uploaded: Option<Vec<String>>,
    /// List of errors.
    #[serde(
        rename = "errors",
        alias = "Errors",
        skip_serializing_if = "Option::is_none"
    )]
    pub errors: Option<Vec<Error>>,
}

/// Represents a brief read-only information about a font used in a group criterion.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FontInfo {
    /// Gets or sets the font family name.
    #[serde(
        rename = "fontFamily",
        alias = "FontFamily",
        skip_serializing_if = "Option::is_none"
    )]
    pub font_family: Option<String>,
    /// Gets or sets the em-size of the font.
    #[serde(
        rename = "size",
        alias = "Size",
        skip_serializing_if = "Option::is_none"
    )]
    pub size: Option<f64>,
    /// Gets or sets the style information applied to the font.
    #[serde(
        rename = "style",
        alias = "Style",
        skip_serializing_if = "Option::is_none"
    )]
    pub style: Option<String>,
}

/// Represents a group definition. A Group object is a member of the ResourceGroups collection or the TaskGroups collection.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Group {
    /// Gets or sets a unique identifier of a group.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// Gets or sets a name of a Group object.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Gets or sets a value indicating whether Project shows the group name in the Group drop-down list in the Ribbon.
    #[serde(
        rename = "showInMenu",
        alias = "ShowInMenu",
        skip_serializing_if = "Option::is_none"
    )]
    pub show_in_menu: Option<bool>,
    /// Gets or sets a value indicating whether summary rows are displayed for the group.
    #[serde(
        rename = "showSummary",
        alias = "ShowSummary",
        skip_serializing_if = "Option::is_none"
    )]
    pub show_summary: Option<bool>,
    /// Gets or sets a value indicating whether to show all the levels of summary tasks for subtasks within group.
    #[serde(
        rename = "maintainHierarchy",
        alias = "MaintainHierarchy",
        skip_serializing_if = "Option::is_none"
    )]
    pub maintain_hierarchy: Option<bool>,
    /// Gets or sets a value indicating whether assignments should be grouped instead of tasks.
    #[serde(
        rename = "groupAssignments",
        alias = "GroupAssignments",
        skip_serializing_if = "Option::is_none"
    )]
    pub group_assignments: Option<bool>,
    /// Gets or sets a collection of criteria representing the fields in a group definition.
    #[serde(
        rename = "groupCriteria",
        alias = "GroupCriteria",
        skip_serializing_if = "Option::is_none"
    )]
    pub group_criteria: Option<Vec<GroupCriterion>>,
}

/// Represents a criterion in a group definition.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupCriterion {
    /// Gets or sets the field being grouped by.
    #[serde(
        rename = "field",
        alias = "Field",
        skip_serializing_if = "Option::is_none"
    )]
    pub field: Option<Field>,
    /// Gets or sets a value indicating whether a field used as a criterion in a group definition is sorted in ascending order. False if the field is sorted in descending order.
    #[serde(
        rename = "ascending",
        alias = "Ascending",
        skip_serializing_if = "Option::is_none"
    )]
    pub ascending: Option<bool>,
    /// Gets or sets the type of grouping for a field used as a criterion in a group definition.
    #[serde(
        rename = "groupOn",
        alias = "GroupOn",
        skip_serializing_if = "Option::is_none"
    )]
    pub group_on: Option<GroupOn>,
    /// Gets or sets the interval for a field used as a criterion in a group definition.
    #[serde(
        rename = "groupInterval",
        alias = "GroupInterval",
        skip_serializing_if = "Option::is_none"
    )]
    pub group_interval: Option<String>,
    /// Gets or sets the start of the intervals for a field used as a criterion in a group definition.
    #[serde(
        rename = "startAt",
        alias = "StartAt",
        skip_serializing_if = "Option::is_none"
    )]
    pub start_at: Option<String>,
    /// Gets or sets the color of the cell background for a field used as a criterion in a group definition.
    #[serde(
        rename = "cellColor",
        alias = "CellColor",
        skip_serializing_if = "Option::is_none"
    )]
    pub cell_color: Option<Colors>,
    /// Gets or sets the color of the font for a field used as a criterion in a group definition.
    #[serde(
        rename = "fontColor",
        alias = "FontColor",
        skip_serializing_if = "Option::is_none"
    )]
    pub font_color: Option<Colors>,
    /// Gets or sets the pattern of the cell for a field used as a criterion in a group definition.
    #[serde(
        rename = "pattern",
        alias = "Pattern",
        skip_serializing_if = "Option::is_none"
    )]
    pub pattern: Option<BackgroundPattern>,
    /// Gets or sets the font for a criterion in a group definition.
    #[serde(
        rename = "font",
        alias = "Font",
        skip_serializing_if = "Option::is_none"
    )]
    pub font: Option<FontInfo>,
}

/// Represents a group definition's brief info.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}

/// GroupItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "list",
        alias = "List",
        skip_serializing_if = "Option::is_none"
    )]
    pub list: Option<Vec<GroupItem>>,
}

/// GroupItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "groups",
        alias = "Groups",
        skip_serializing_if = "Option::is_none"
    )]
    pub groups: Option<GroupItems>,
}

/// Specifies the type of grouping for a field used as a criterion in a group definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GroupOn {
    EachValue,
    Interval,
    DateEachValue,
    DateMinute,
    DateHour,
    DateDay,
    DateWeek,
    DateThirdOfMonth,
    DateMonth,
    DateQtr,
    DateYear,
    DurationEachValue,
    DurationMinutes,
    DurationHours,
    DurationDays,
    DurationWeeks,
    DurationMonths,
    OutlineEachValue,
    OutlineLevel,
    PctEachValue,
    PctInterval,
    Pct199,
    Pct150,
    Pct125,
    Pct110,
    TextEachValue,
    TextPrefix,
}

impl std::fmt::Display for GroupOn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            GroupOn::EachValue => "EachValue",
            GroupOn::Interval => "Interval",
            GroupOn::DateEachValue => "DateEachValue",
            GroupOn::DateMinute => "DateMinute",
            GroupOn::DateHour => "DateHour",
            GroupOn::DateDay => "DateDay",
            GroupOn::DateWeek => "DateWeek",
            GroupOn::DateThirdOfMonth => "DateThirdOfMonth",
            GroupOn::DateMonth => "DateMonth",
            GroupOn::DateQtr => "DateQtr",
            GroupOn::DateYear => "DateYear",
            GroupOn::DurationEachValue => "DurationEachValue",
            GroupOn::DurationMinutes => "DurationMinutes",
            GroupOn::DurationHours => "DurationHours",
            GroupOn::DurationDays => "DurationDays",
            GroupOn::DurationWeeks => "DurationWeeks",
            GroupOn::DurationMonths => "DurationMonths",
            GroupOn::OutlineEachValue => "OutlineEachValue",
            GroupOn::OutlineLevel => "OutlineLevel",
            GroupOn::PctEachValue => "PctEachValue",
            GroupOn::PctInterval => "PctInterval",
            GroupOn::Pct199 => "Pct199",
            GroupOn::Pct150 => "Pct150",
            GroupOn::Pct125 => "Pct125",
            GroupOn::Pct110 => "Pct110",
            GroupOn::TextEachValue => "TextEachValue",
            GroupOn::TextPrefix => "TextPrefix",
        };
        write!(f, "{}", value)
    }
}

/// Group response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Group DTO.
    #[serde(
        rename = "group",
        alias = "Group",
        skip_serializing_if = "Option::is_none"
    )]
    pub group: Option<Group>,
}

/// GroupedResourcesResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupedResourcesResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "buckets",
        alias = "Buckets",
        skip_serializing_if = "Option::is_none"
    )]
    pub buckets: Option<Vec<ResourceGroupBucket>>,
}

/// GroupedTasksResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupedTasksResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "buckets",
        alias = "Buckets",
        skip_serializing_if = "Option::is_none"
    )]
    pub buckets: Option<Vec<TaskGroupBucket>>,
}

/// Specifies the type of a database file to import a project from
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImportedProjectType {
    None,
    PrimaveraSqliteDb,
    PrimaveraXml,
}

impl std::fmt::Display for ImportedProjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ImportedProjectType::None => "None",
            ImportedProjectType::PrimaveraSqliteDb => "PrimaveraSqliteDb",
            ImportedProjectType::PrimaveraXml => "PrimaveraXml",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the type of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemType {
    TaskItem,
    ResourceItem,
    OtherItem,
}

impl std::fmt::Display for ItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ItemType::TaskItem => "TaskItem",
            ItemType::ResourceItem => "ResourceItem",
            ItemType::OtherItem => "OtherItem",
        };
        write!(f, "{}", value)
    }
}

/// LevelingOptions model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LevelingOptions {
    /// Leveling period start date. The default value is the project`s start date.
    #[serde(
        rename = "startDate",
        alias = "StartDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start_date: Option<chrono::NaiveDateTime>,
    /// Leveling period end date. The default value is the project`s finish date.
    #[serde(
        rename = "finishDate",
        alias = "FinishDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish_date: Option<chrono::NaiveDateTime>,
    /// The list of the resource uids which will be leveled. If null is set,  all project resources will be leveled.
    #[serde(
        rename = "resourceUids",
        alias = "ResourceUids",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_uids: Option<Vec<i32>>,
    /// The order in which the leveling algorithm delays tasks that have overallocations. After determination of tasks causing the overallocation and which tasks can be delayed, the specified order is used which task should be delayed first.
    #[serde(
        rename = "levelingOrder",
        alias = "LevelingOrder",
        skip_serializing_if = "Option::is_none"
    )]
    pub leveling_order: Option<LevelingOrder>,
}

/// Defines the possible values of leveling order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LevelingOrder {
    Standard,
    IdOnly,
    PriorityThenStandard,
}

impl std::fmt::Display for LevelingOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            LevelingOrder::Standard => "Standard",
            LevelingOrder::IdOnly => "IdOnly",
            LevelingOrder::PriorityThenStandard => "PriorityThenStandard",
        };
        write!(f, "{}", value)
    }
}

/// Represents the results of resource leveling.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LevelingResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Gets a set of task uids affected by resource leveling.
    #[serde(
        rename = "affectedTaskUids",
        alias = "AffectedTaskUids",
        skip_serializing_if = "Option::is_none"
    )]
    pub affected_task_uids: Option<Vec<i32>>,
}

/// Provides information for the object link. This is supposed to be an atom:link, therefore it should have all attributes specified here http://tools.ietf.org/html/rfc4287#section-4.2.7
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Link {
    /// The \"href\" attribute contains the link's IRI. atom:link elements MUST have an href attribute, whose value MUST be a IRI reference
    #[serde(
        rename = "href",
        alias = "Href",
        skip_serializing_if = "Option::is_none"
    )]
    pub href: Option<String>,
    /// atom:link elements MAY have a \"rel\" attribute that indicates the link relation type.  If the \"rel\" attribute is not present, the link element MUST be interpreted as if the link relation type is \"alternate\".
    #[serde(rename = "rel", alias = "Rel", skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,
    /// On the link element, the \"type\" attribute's value is an advisory media type: it is a hint about the type of the representation that is expected to be returned when the value of the href attribute is dereferenced.  Note that the type attribute does not override the actual media type returned with the representation.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<String>,
    /// The \"title\" attribute conveys human-readable information about the link.  The content of the \"title\" attribute is Language-Sensitive.
    #[serde(
        rename = "title",
        alias = "Title",
        skip_serializing_if = "Option::is_none"
    )]
    pub title: Option<String>,
}

/// Reference to document.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LinkElement {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
}

/// Specifies the type of a mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaskType {
    Null,
    Numbers,
    UpperCaseLetters,
    LowerCaseLetters,
    Characters,
    Val4,
    Val5,
    Val6,
    Val7,
    Val8,
    Val9,
}

impl std::fmt::Display for MaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            MaskType::Null => "Null",
            MaskType::Numbers => "Numbers",
            MaskType::UpperCaseLetters => "UpperCaseLetters",
            MaskType::LowerCaseLetters => "LowerCaseLetters",
            MaskType::Characters => "Characters",
            MaskType::Val4 => "Val4",
            MaskType::Val5 => "Val5",
            MaskType::Val6 => "Val6",
            MaskType::Val7 => "Val7",
            MaskType::Val8 => "Val8",
            MaskType::Val9 => "Val9",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Month {
    January,
    February,
    March,
    April,
    May,
    June,
    July,
    August,
    September,
    October,
    November,
    December,
    Undefined,
}

impl std::fmt::Display for Month {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Month::January => "January",
            Month::February => "February",
            Month::March => "March",
            Month::April => "April",
            Month::May => "May",
            Month::June => "June",
            Month::July => "July",
            Month::August => "August",
            Month::September => "September",
            Month::October => "October",
            Month::November => "November",
            Month::December => "December",
            Month::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the month item for which an exception recurrence is scheduled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MonthItemType {
    Day,
    Weekday,
    WeekendDay,
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Undefined,
}

impl std::fmt::Display for MonthItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            MonthItemType::Day => "Day",
            MonthItemType::Weekday => "Weekday",
            MonthItemType::WeekendDay => "WeekendDay",
            MonthItemType::Sunday => "Sunday",
            MonthItemType::Monday => "Monday",
            MonthItemType::Tuesday => "Tuesday",
            MonthItemType::Wednesday => "Wednesday",
            MonthItemType::Thursday => "Thursday",
            MonthItemType::Friday => "Friday",
            MonthItemType::Saturday => "Saturday",
            MonthItemType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the position of a month item within a month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MonthPosition {
    First,
    Second,
    Third,
    Fourth,
    Last,
    Undefined,
}

impl std::fmt::Display for MonthPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            MonthPosition::First => "First",
            MonthPosition::Second => "Second",
            MonthPosition::Third => "Third",
            MonthPosition::Fourth => "Fourth",
            MonthPosition::Last => "Last",
            MonthPosition::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Object exists
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ObjectExist {
    /// Indicates that the file or folder exists.
    #[serde(
        rename = "exists",
        alias = "Exists",
        skip_serializing_if = "Option::is_none"
    )]
    pub exists: Option<bool>,
    /// True if it is a folder, false if it is a file.
    #[serde(
        rename = "isFolder",
        alias = "IsFolder",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_folder: Option<bool>,
}

/// Represents an ordinal number in the instance of RecurringInfo class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrdinalNumber {
    First,
    Second,
    Third,
    Fourth,
    Last,
}

impl std::fmt::Display for OrdinalNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            OrdinalNumber::First => "First",
            OrdinalNumber::Second => "Second",
            OrdinalNumber::Third => "Third",
            OrdinalNumber::Fourth => "Fourth",
            OrdinalNumber::Last => "Last",
        };
        write!(f, "{}", value)
    }
}

/// Represents a value of an outline code.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineCode {
    /// The number value of the project Id (Pid) custom field.
    #[serde(
        rename = "fieldId",
        alias = "FieldId",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_id: Option<String>,
    /// The Id in the value list associated with the definition in the outline code collection.
    #[serde(
        rename = "valueId",
        alias = "ValueId",
        skip_serializing_if = "Option::is_none"
    )]
    pub value_id: Option<i32>,
    /// The Guid of the value in the value list. The ValueGuid matches the FieldGuid in the value list.
    #[serde(
        rename = "valueGuid",
        alias = "ValueGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub value_guid: Option<String>,
}

/// Represents an outline code definition.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineCodeDefinition {
    /// The Guid of an outline code.
    #[serde(
        rename = "guid",
        alias = "Guid",
        skip_serializing_if = "Option::is_none"
    )]
    pub guid: Option<String>,
    /// Corresponds to the field number of an outline code.
    #[serde(
        rename = "fieldId",
        alias = "FieldId",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_id: Option<String>,
    /// The name of a custom outline code.
    #[serde(
        rename = "fieldName",
        alias = "FieldName",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_name: Option<String>,
    /// The alias of a custom outline code.
    #[serde(
        rename = "alias",
        alias = "Alias",
        skip_serializing_if = "Option::is_none"
    )]
    pub alias: Option<String>,
    /// The phonetic pronunciation of the alias of the custom outline code.
    #[serde(
        rename = "phoneticAlias",
        alias = "PhoneticAlias",
        skip_serializing_if = "Option::is_none"
    )]
    pub phonetic_alias: Option<String>,
    /// Returns List<OutlineValue> Values. The values of the table associated with this outline code.
    #[serde(
        rename = "values",
        alias = "Values",
        skip_serializing_if = "Option::is_none"
    )]
    pub values: Option<Vec<OutlineValue>>,
    /// Determines whether a custom outline code is an enterprise custom outline code.
    #[serde(
        rename = "enterprise",
        alias = "Enterprise",
        skip_serializing_if = "Option::is_none"
    )]
    pub enterprise: Option<bool>,
    /// The reference to another custom field for which this outline code definition is an alias.
    #[serde(
        rename = "enterpriseOutlineCodeAlias",
        alias = "EnterpriseOutlineCodeAlias",
        skip_serializing_if = "Option::is_none"
    )]
    pub enterprise_outline_code_alias: Option<i32>,
    /// Determines whether the custom outline code can be used by the Resource Substitution Wizard in Microsoft Project.
    #[serde(
        rename = "resourceSubstitutionEnabled",
        alias = "ResourceSubstitutionEnabled",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_substitution_enabled: Option<bool>,
    /// Determines whether the values specified in this outline code field must be leaf values.
    #[serde(
        rename = "leafOnly",
        alias = "LeafOnly",
        skip_serializing_if = "Option::is_none"
    )]
    pub leaf_only: Option<bool>,
    /// Determines whether the new codes must have all levels. Not available for Enterprise Codes.
    #[serde(
        rename = "allLevelsRequired",
        alias = "AllLevelsRequired",
        skip_serializing_if = "Option::is_none"
    )]
    pub all_levels_required: Option<bool>,
    /// Determines whether the values specified must come from values table.
    #[serde(
        rename = "onlyTableValuesAllowed",
        alias = "OnlyTableValuesAllowed",
        skip_serializing_if = "Option::is_none"
    )]
    pub only_table_values_allowed: Option<bool>,
    /// Returns List<OutlineMask> Masks. The table of entries that define the outline code mask.
    #[serde(
        rename = "masks",
        alias = "Masks",
        skip_serializing_if = "Option::is_none"
    )]
    pub masks: Option<Vec<OutlineMask>>,
    /// Determines whether the indents of this outline code must be shown.
    #[serde(
        rename = "showIndent",
        alias = "ShowIndent",
        skip_serializing_if = "Option::is_none"
    )]
    pub show_indent: Option<bool>,
}

/// Outline code's brief into.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineCodeItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "index",
        alias = "Index",
        skip_serializing_if = "Option::is_none"
    )]
    pub index: Option<i32>,
}

/// OutlineCodeItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineCodeItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "list",
        alias = "List",
        skip_serializing_if = "Option::is_none"
    )]
    pub list: Option<Vec<OutlineCodeItem>>,
}

/// OutlineCodeItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineCodeItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "outlineCodes",
        alias = "OutlineCodes",
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_codes: Option<OutlineCodeItems>,
}

/// OutlineCodeResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineCodeResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Outline code definition.
    #[serde(
        rename = "outlineCode",
        alias = "OutlineCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_code: Option<OutlineCodeDefinition>,
}

/// Represents four elements of a mask which defines an outline code format.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineMask {
    /// The level of a mask.
    #[serde(
        rename = "level",
        alias = "Level",
        skip_serializing_if = "Option::is_none"
    )]
    pub level: Option<i32>,
    /// The type of a mask.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<MaskType>,
    /// The maximum length (in characters) of the outline code values. 0 if length is not defined.
    #[serde(
        rename = "length",
        alias = "Length",
        skip_serializing_if = "Option::is_none"
    )]
    pub length: Option<i32>,
    /// The separator of code values.
    #[serde(
        rename = "separator",
        alias = "Separator",
        skip_serializing_if = "Option::is_none"
    )]
    pub separator: Option<String>,
}

/// Represents an outline value.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OutlineValue {
    /// The unique Id of an outline code value within a project.
    #[serde(
        rename = "valueId",
        alias = "ValueId",
        skip_serializing_if = "Option::is_none"
    )]
    pub value_id: Option<i32>,
    /// The Guid of an outline code value.
    #[serde(
        rename = "fieldGuid",
        alias = "FieldGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub field_guid: Option<String>,
    /// The outline code type.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<OutlineValueType>,
    /// The Id of a parent node of an outline code.
    #[serde(
        rename = "parentValueId",
        alias = "ParentValueId",
        skip_serializing_if = "Option::is_none"
    )]
    pub parent_value_id: Option<i32>,
    /// The actual value.
    #[serde(
        rename = "value",
        alias = "Value",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<String>,
    /// The description of an outline value.
    #[serde(
        rename = "description",
        alias = "Description",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// Determines whether outline value is collapsed or not.
    #[serde(
        rename = "isCollapsed",
        alias = "IsCollapsed",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_collapsed: Option<bool>,
}

/// Specifies the type of an outline value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OutlineValueType {
    Null,
    Date,
    Duration,
    Cost,
    Number,
    Flag,
    Text,
    FinishDate,
}

impl std::fmt::Display for OutlineValueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            OutlineValueType::Null => "Null",
            OutlineValueType::Date => "Date",
            OutlineValueType::Duration => "Duration",
            OutlineValueType::Cost => "Cost",
            OutlineValueType::Number => "Number",
            OutlineValueType::Flag => "Flag",
            OutlineValueType::Text => "Text",
            OutlineValueType::FinishDate => "FinishDate",
        };
        write!(f, "{}", value)
    }
}

/// Response that contains page count.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PageCountResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Number of pages in document.
    #[serde(
        rename = "pageCount",
        alias = "PageCount",
        skip_serializing_if = "Option::is_none"
    )]
    pub page_count: Option<i32>,
}

/// Specifies page size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PageSize {
    Letter,
    Ledger,
    A0,
    A1,
    A2,
    A3,
    A4,
}

impl std::fmt::Display for PageSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            PageSize::Letter => "Letter",
            PageSize::Ledger => "Ledger",
            PageSize::A0 => "A0",
            PageSize::A1 => "A1",
            PageSize::A2 => "A2",
            PageSize::A3 => "A3",
            PageSize::A4 => "A4",
        };
        write!(f, "{}", value)
    }
}

/// Enumeration for presentation format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PresentationFormat {
    GanttChart,
    TaskUsage,
    ResourceUsage,
    ResourceSheet,
    TaskSheet,
}

impl std::fmt::Display for PresentationFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            PresentationFormat::GanttChart => "GanttChart",
            PresentationFormat::TaskUsage => "TaskUsage",
            PresentationFormat::ResourceUsage => "ResourceUsage",
            PresentationFormat::ResourceSheet => "ResourceSheet",
            PresentationFormat::TaskSheet => "TaskSheet",
        };
        write!(f, "{}", value)
    }
}

/// Specifies type of Primavera activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrimaveraActivityType {
    None,
    StartMilestone,
    FinishMilestone,
    TaskDependent,
    ResourceDependent,
    LevelOfEffort,
    WbsSummary,
}

impl std::fmt::Display for PrimaveraActivityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            PrimaveraActivityType::None => "None",
            PrimaveraActivityType::StartMilestone => "StartMilestone",
            PrimaveraActivityType::FinishMilestone => "FinishMilestone",
            PrimaveraActivityType::TaskDependent => "TaskDependent",
            PrimaveraActivityType::ResourceDependent => "ResourceDependent",
            PrimaveraActivityType::LevelOfEffort => "LevelOfEffort",
            PrimaveraActivityType::WbsSummary => "WbsSummary",
        };
        write!(f, "{}", value)
    }
}

/// Specifies a type of activity's constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrimaveraConstraintType {
    None,
    FinishOn,
    FinishOnOrAfter,
    FinishOnOrBefore,
    MandatoryFinish,
    MandatoryStart,
    StartOn,
    StartOnOrAfter,
    StartOnOrBefore,
    AsLateAsPossible,
}

impl std::fmt::Display for PrimaveraConstraintType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            PrimaveraConstraintType::None => "None",
            PrimaveraConstraintType::FinishOn => "FinishOn",
            PrimaveraConstraintType::FinishOnOrAfter => "FinishOnOrAfter",
            PrimaveraConstraintType::FinishOnOrBefore => "FinishOnOrBefore",
            PrimaveraConstraintType::MandatoryFinish => "MandatoryFinish",
            PrimaveraConstraintType::MandatoryStart => "MandatoryStart",
            PrimaveraConstraintType::StartOn => "StartOn",
            PrimaveraConstraintType::StartOnOrAfter => "StartOnOrAfter",
            PrimaveraConstraintType::StartOnOrBefore => "StartOnOrBefore",
            PrimaveraConstraintType::AsLateAsPossible => "AsLateAsPossible",
        };
        write!(f, "{}", value)
    }
}

/// Specifies duration type of Primavera activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrimaveraDurationType {
    None,
    FixedDurationUnits,
    FixedDurationUnitsTime,
    FixedUnits,
    FixedUnitsTime,
}

impl std::fmt::Display for PrimaveraDurationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            PrimaveraDurationType::None => "None",
            PrimaveraDurationType::FixedDurationUnits => "FixedDurationUnits",
            PrimaveraDurationType::FixedDurationUnitsTime => "FixedDurationUnitsTime",
            PrimaveraDurationType::FixedUnits => "FixedUnits",
            PrimaveraDurationType::FixedUnitsTime => "FixedUnitsTime",
        };
        write!(f, "{}", value)
    }
}

/// Specifies value of '% Complete Type' field for Primavera activities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrimaveraPercentCompleteType {
    None,
    Duration,
    Physical,
    Units,
}

impl std::fmt::Display for PrimaveraPercentCompleteType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            PrimaveraPercentCompleteType::None => "None",
            PrimaveraPercentCompleteType::Duration => "Duration",
            PrimaveraPercentCompleteType::Physical => "Physical",
            PrimaveraPercentCompleteType::Units => "Units",
        };
        write!(f, "{}", value)
    }
}

/// Represents Primavera-specific properties for a task read from Primavera format (XER of P6XML).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PrimaveraTaskProperties {
    /// The sequence number of the WBS item (summary tasks). It is used to sort summary tasks in Primavera.
    #[serde(
        rename = "sequenceNumber",
        alias = "SequenceNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub sequence_number: Option<i32>,
    /// Activity id field - a task's unique identifier used by Primavera.
    #[serde(
        rename = "activityId",
        alias = "ActivityId",
        skip_serializing_if = "Option::is_none"
    )]
    pub activity_id: Option<String>,
    /// Remaining early finish date - the date when the remaining work for the activity is scheduled to be finished.
    #[serde(
        rename = "remainingEarlyFinish",
        alias = "RemainingEarlyFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub remaining_early_finish: Option<chrono::NaiveDateTime>,
    /// Remaining early start date - the date when the remaining work for the activity is scheduled to begin.
    #[serde(
        rename = "remainingEarlyStart",
        alias = "RemainingEarlyStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub remaining_early_start: Option<chrono::NaiveDateTime>,
    /// Remaining late start date.
    #[serde(
        rename = "remainingLateStart",
        alias = "RemainingLateStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub remaining_late_start: Option<chrono::NaiveDateTime>,
    /// Remaining late finish date.
    #[serde(
        rename = "remainingLateFinish",
        alias = "RemainingLateFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub remaining_late_finish: Option<chrono::NaiveDateTime>,
    /// Raw text representation (as in source file) of 'Duration Type' field of the activity.
    #[serde(
        rename = "rawDurationType",
        alias = "RawDurationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub raw_duration_type: Option<String>,
    /// Raw text representation (as in source file) of 'Activity Type' field of the activity.
    #[serde(
        rename = "rawActivityType",
        alias = "RawActivityType",
        skip_serializing_if = "Option::is_none"
    )]
    pub raw_activity_type: Option<String>,
    /// Raw text representation (as in source file) of '% Complete Type' field of the activity.
    #[serde(
        rename = "rawCompletePercentType",
        alias = "RawCompletePercentType",
        skip_serializing_if = "Option::is_none"
    )]
    pub raw_complete_percent_type: Option<String>,
    /// Raw text representation (as in source file) of 'Status' field of the activity.
    #[serde(
        rename = "rawStatus",
        alias = "RawStatus",
        skip_serializing_if = "Option::is_none"
    )]
    pub raw_status: Option<String>,
    /// Gets the value of duration percent complete.
    #[serde(
        rename = "durationPercentComplete",
        alias = "DurationPercentComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_percent_complete: Option<f64>,
    /// Gets the value of Physical Percent Complete.
    #[serde(
        rename = "physicalPercentComplete",
        alias = "PhysicalPercentComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub physical_percent_complete: Option<f64>,
    /// Gets the value of actual non labor units.
    #[serde(
        rename = "actualNonLaborUnits",
        alias = "ActualNonLaborUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_non_labor_units: Option<f64>,
    /// Gets the value of actual labor units.
    #[serde(
        rename = "actualLaborUnits",
        alias = "ActualLaborUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_labor_units: Option<f64>,
    /// Gets the value of units percent complete.
    #[serde(
        rename = "unitsPercentComplete",
        alias = "UnitsPercentComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub units_percent_complete: Option<f64>,
    /// Gets the value of remaining labor units.
    #[serde(
        rename = "remainingLaborUnits",
        alias = "RemainingLaborUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_labor_units: Option<f64>,
    /// Gets the value of remaining non labor units.
    #[serde(
        rename = "remainingNonLaborUnits",
        alias = "RemainingNonLaborUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_non_labor_units: Option<f64>,
    /// Gets the value of 'Duration Type' field of the activity.
    #[serde(
        rename = "durationType",
        alias = "DurationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_type: Option<PrimaveraDurationType>,
    /// Gets the value of 'Activity Type' field.
    #[serde(
        rename = "activityType",
        alias = "ActivityType",
        skip_serializing_if = "Option::is_none"
    )]
    pub activity_type: Option<PrimaveraActivityType>,
    /// Gets the value of '% Complete Type' field of the activity.
    #[serde(
        rename = "percentCompleteType",
        alias = "PercentCompleteType",
        skip_serializing_if = "Option::is_none"
    )]
    pub percent_complete_type: Option<PrimaveraPercentCompleteType>,
    /// Gets the value of actual labor cost.
    #[serde(
        rename = "actualLaborCost",
        alias = "ActualLaborCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_labor_cost: Option<f32>,
    /// Gets the value of actual non labor cost.
    #[serde(
        rename = "actualNonlaborCost",
        alias = "ActualNonlaborCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_nonlabor_cost: Option<f32>,
    /// Gets the value of actual material cost.             
    #[serde(
        rename = "actualMaterialCost",
        alias = "ActualMaterialCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_material_cost: Option<f32>,
    /// Gets the value of actual expense cost.
    #[serde(
        rename = "actualExpenseCost",
        alias = "ActualExpenseCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_expense_cost: Option<f32>,
    /// Gets the value of remaining expense cost.
    #[serde(
        rename = "remainingExpenseCost",
        alias = "RemainingExpenseCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_expense_cost: Option<f32>,
    /// Gets the total value of actual costs.
    #[serde(
        rename = "actualTotalCost",
        alias = "ActualTotalCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_total_cost: Option<f32>,
    /// Gets the total value of budgeted (or planned) costs.
    #[serde(
        rename = "budgetedTotalCost",
        alias = "BudgetedTotalCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budgeted_total_cost: Option<f32>,
    /// Gets the value of budgeted (or planned) labor cost.
    #[serde(
        rename = "budgetedLaborCost",
        alias = "BudgetedLaborCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budgeted_labor_cost: Option<f32>,
    /// Gets the value of budgeted (or planned) non labor cost.
    #[serde(
        rename = "budgetedNonlaborCost",
        alias = "BudgetedNonlaborCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budgeted_nonlabor_cost: Option<f32>,
    /// Gets the value of of budgeted (or planned) material cost.
    #[serde(
        rename = "budgetedMaterialCost",
        alias = "BudgetedMaterialCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budgeted_material_cost: Option<f32>,
    /// Gets the value of budgeted (or planned) expense cost.
    #[serde(
        rename = "budgetedExpenseCost",
        alias = "BudgetedExpenseCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budgeted_expense_cost: Option<f32>,
    /// Gets a type of primary constraint.
    #[serde(
        rename = "primaryConstraintType",
        alias = "PrimaryConstraintType",
        skip_serializing_if = "Option::is_none"
    )]
    pub primary_constraint_type: Option<PrimaveraConstraintType>,
    /// Gets the date of primary constraint.
    #[serde(
        rename = "primaryConstraintDate",
        alias = "PrimaryConstraintDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub primary_constraint_date: Option<chrono::NaiveDateTime>,
    /// Gets a type of secondary constraint.
    #[serde(
        rename = "secondaryConstraintType",
        alias = "SecondaryConstraintType",
        skip_serializing_if = "Option::is_none"
    )]
    pub secondary_constraint_type: Option<PrimaveraConstraintType>,
    /// Gets the date of secondary constraint.
    #[serde(
        rename = "secondaryConstraintDate",
        alias = "SecondaryConstraintDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub secondary_constraint_date: Option<chrono::NaiveDateTime>,
    /// Gets the original or planned duration -- the total working time from the task planned start date to the planned finish date.
    #[serde(
        rename = "plannedDuration",
        alias = "PlannedDuration",
        skip_serializing_if = "Option::is_none"
    )]
    pub planned_duration: Option<String>,
}

/// PrimaveraProperties response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PrimaveraTaskPropertiesResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// PrimaveraTaskProperties DTO
    #[serde(
        rename = "primaveraProperties",
        alias = "PrimaveraProperties",
        skip_serializing_if = "Option::is_none"
    )]
    pub primavera_properties: Option<PrimaveraTaskProperties>,
}

/// Specifies types of supported probability distributions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProbabilityDistributionType {
    Uniform,
    Normal,
}

impl std::fmt::Display for ProbabilityDistributionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ProbabilityDistributionType::Uniform => "Uniform",
            ProbabilityDistributionType::Normal => "Normal",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the type of a database to import a project from
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectDatabaseType {
    None,
    Msp,
    Primavera,
}

impl std::fmt::Display for ProjectDatabaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ProjectDatabaseType::None => "None",
            ProjectDatabaseType::Msp => "Msp",
            ProjectDatabaseType::Primavera => "Primavera",
        };
        write!(f, "{}", value)
    }
}

/// Supported formats in which project file can be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectFileFormat {
    #[serde(rename = "mpp", alias = "Mpp")]
    Mpp,
    #[serde(rename = "xml", alias = "Xml")]
    Xml,
    #[serde(rename = "html", alias = "Html")]
    Html,
    #[serde(rename = "bmp", alias = "Bmp")]
    Bmp,
    #[serde(rename = "png", alias = "Png")]
    Png,
    #[serde(rename = "jpeg", alias = "Jpeg")]
    Jpeg,
    #[serde(rename = "pdf", alias = "Pdf")]
    Pdf,
    #[serde(rename = "tiff", alias = "Tiff")]
    Tiff,
    #[serde(rename = "xps", alias = "Xps")]
    Xps,
    #[serde(rename = "svg", alias = "Svg")]
    Svg,
    #[serde(rename = "csv", alias = "Csv")]
    Csv,
    #[serde(rename = "txt", alias = "Txt")]
    Txt,
    #[serde(rename = "spreadsheetML", alias = "SpreadsheetML")]
    SpreadsheetML,
    #[serde(rename = "xlsx", alias = "Xlsx")]
    Xlsx,
    #[serde(rename = "p6xml", alias = "P6xml")]
    P6xml,
    #[serde(rename = "xer", alias = "Xer")]
    Xer,
    #[serde(rename = "mpx", alias = "Mpx")]
    Mpx,
    Gdhtml,
}

impl std::fmt::Display for ProjectFileFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ProjectFileFormat::Mpp => "mpp",
            ProjectFileFormat::Xml => "xml",
            ProjectFileFormat::Html => "html",
            ProjectFileFormat::Bmp => "bmp",
            ProjectFileFormat::Png => "png",
            ProjectFileFormat::Jpeg => "jpeg",
            ProjectFileFormat::Pdf => "pdf",
            ProjectFileFormat::Tiff => "tiff",
            ProjectFileFormat::Xps => "xps",
            ProjectFileFormat::Svg => "svg",
            ProjectFileFormat::Csv => "csv",
            ProjectFileFormat::Txt => "txt",
            ProjectFileFormat::SpreadsheetML => "spreadsheetML",
            ProjectFileFormat::Xlsx => "xlsx",
            ProjectFileFormat::P6xml => "p6xml",
            ProjectFileFormat::Xer => "xer",
            ProjectFileFormat::Mpx => "mpx",
            ProjectFileFormat::Gdhtml => "Gdhtml",
        };
        write!(f, "{}", value)
    }
}

/// ProjectIds response
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectIdsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// UIds of the project
    #[serde(
        rename = "projectIds",
        alias = "ProjectIds",
        skip_serializing_if = "Option::is_none"
    )]
    pub project_ids: Option<Vec<String>>,
}

/// Brief info about the published project available on Project Online.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectInfo {
    /// The unique identifier of the project.
    #[serde(rename = "id", alias = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the project.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// The date and time when the project was created.
    #[serde(
        rename = "createdDate",
        alias = "CreatedDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub created_date: Option<chrono::NaiveDateTime>,
    /// Value indicating whether the project is checked out.
    #[serde(
        rename = "isCheckedOut",
        alias = "IsCheckedOut",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_checked_out: Option<bool>,
    /// The most recent date when the project was published.
    #[serde(
        rename = "lastPublishedDate",
        alias = "LastPublishedDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub last_published_date: Option<chrono::NaiveDateTime>,
    /// The most recent date when the project was saved.
    #[serde(
        rename = "lastSavedDate",
        alias = "LastSavedDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub last_saved_date: Option<chrono::NaiveDateTime>,
    /// The description of the project.
    #[serde(
        rename = "description",
        alias = "Description",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
}

/// ProjectList model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectList {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "projectInfo",
        alias = "ProjectInfo",
        skip_serializing_if = "Option::is_none"
    )]
    pub project_info: Option<Vec<ProjectInfo>>,
}

/// ProjectListResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectListResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "projects",
        alias = "Projects",
        skip_serializing_if = "Option::is_none"
    )]
    pub projects: Option<ProjectList>,
}

/// ProjectRecalculateResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectRecalculateResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "result",
        alias = "Result",
        skip_serializing_if = "Option::is_none"
    )]
    pub result: Option<ProjectRecalculationResult>,
}

/// Specifies the  result of recalculation of the project;
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectRecalculationResult {
    #[serde(
        rename = "validationState",
        alias = "ValidationState",
        skip_serializing_if = "Option::is_none"
    )]
    pub validation_state: Option<ProjectValidationState>,
    #[serde(
        rename = "validationErrorMessage",
        alias = "ValidationErrorMessage",
        skip_serializing_if = "Option::is_none"
    )]
    pub validation_error_message: Option<String>,
    /// Gets the task uid which caused the validation error.
    #[serde(
        rename = "failedTaskUid",
        alias = "FailedTaskUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub failed_task_uid: Option<i32>,
}

/// Allows to specify additional options when project is saved to Project Server or Project Online.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectServerSaveOptionsDto {
    /// Gets or sets name of a project which is displayed in Project Server \\ Project     Online projects list. Should be unique within Project Server \\ Project Online     instance. Is the value is omitted, the value of Prj.Name property will be used     instead.
    #[serde(
        rename = "projectName",
        alias = "ProjectName",
        skip_serializing_if = "Option::is_none"
    )]
    pub project_name: Option<String>,
    /// Gets or sets unique identifier of a project. Should be unique within Project     Server \\ Project Online instance.
    #[serde(
        rename = "projectGuid",
        alias = "ProjectGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub project_guid: Option<String>,
    /// Gets or sets timeout used when waiting for processing of save project request     by a Project Server's queue processing service. The default value for this property     is 1 minute. The processing time may be longer for large projects or in case when Project     Server instance is too busy responding to other requests.
    #[serde(
        rename = "timeout",
        alias = "Timeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub timeout: Option<String>,
    /// Gets or sets interval between queue job status requests. The default value is     2 seconds.
    #[serde(
        rename = "pollingInterval",
        alias = "PollingInterval",
        skip_serializing_if = "Option::is_none"
    )]
    pub polling_interval: Option<String>,
}

/// Specifies the state of the project's validation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectValidationState {
    None,
    NotStarted,
    Valid,
    HasErrors,
}

impl std::fmt::Display for ProjectValidationState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ProjectValidationState::None => "None",
            ProjectValidationState::NotStarted => "NotStarted",
            ProjectValidationState::Valid => "Valid",
            ProjectValidationState::HasErrors => "HasErrors",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the units used by Microsoft Project to display a rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RateFormatType {
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
    MaterialResourceRate,
    Undefined,
}

impl std::fmt::Display for RateFormatType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            RateFormatType::Minute => "Minute",
            RateFormatType::Hour => "Hour",
            RateFormatType::Day => "Day",
            RateFormatType::Week => "Week",
            RateFormatType::Month => "Month",
            RateFormatType::Year => "Year",
            RateFormatType::MaterialResourceRate => "MaterialResourceRate",
            RateFormatType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the rate scale type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RateScaleType {
    Undefined,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

impl std::fmt::Display for RateScaleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            RateScaleType::Undefined => "Undefined",
            RateScaleType::Minute => "Minute",
            RateScaleType::Hour => "Hour",
            RateScaleType::Day => "Day",
            RateScaleType::Week => "Week",
            RateScaleType::Month => "Month",
            RateScaleType::Quarter => "Quarter",
            RateScaleType::Year => "Year",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the unique identifiers of a rate table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RateType {
    A,
    B,
    C,
    D,
    E,
    Undefined,
}

impl std::fmt::Display for RateType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            RateType::A => "A",
            RateType::B => "B",
            RateType::C => "C",
            RateType::D => "D",
            RateType::E => "E",
            RateType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Represents a type of recurrence pattern of a recurring task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecurrencePattern {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl std::fmt::Display for RecurrencePattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            RecurrencePattern::Daily => "Daily",
            RecurrencePattern::Weekly => "Weekly",
            RecurrencePattern::Monthly => "Monthly",
            RecurrencePattern::Yearly => "Yearly",
        };
        write!(f, "{}", value)
    }
}

/// Represents the details of a recurring task in a project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RecurringInfo {
    /// Represents a recurrence pattern of the recurring task. Can be one of the values of RecurrencePattern enum.
    #[serde(
        rename = "recurrencePattern",
        alias = "RecurrencePattern",
        skip_serializing_if = "Option::is_none"
    )]
    pub recurrence_pattern: Option<RecurrencePattern>,
    /// Specifies the date for the occurrences to begin.
    #[serde(
        rename = "startDate",
        alias = "StartDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start_date: Option<chrono::NaiveDateTime>,
    /// Specifies the date for the occurrences to end.
    #[serde(
        rename = "endDate",
        alias = "EndDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub end_date: Option<chrono::NaiveDateTime>,
    /// Specifies the duration for one occurrence of the recurring task. the instance of Duration class.
    #[serde(
        rename = "duration",
        alias = "Duration",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration: Option<String>,
    /// Specifies a number of occurrences of the recurring task.
    #[serde(
        rename = "occurrences",
        alias = "Occurrences",
        skip_serializing_if = "Option::is_none"
    )]
    pub occurrences: Option<i32>,
    /// Determines whether to use the end date or a number of occurrences for the recurring task.
    #[serde(
        rename = "useEndDate",
        alias = "UseEndDate",
        skip_serializing_if = "Option::is_none"
    )]
    pub use_end_date: Option<bool>,
    /// Specifies an interval between repetitions for the daily recurrence pattern.
    #[serde(
        rename = "dailyRepetitions",
        alias = "DailyRepetitions",
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_repetitions: Option<i32>,
    /// Determines whether to use workdays for the daily recurrence pattern.
    #[serde(
        rename = "dailyUseWorkdays",
        alias = "DailyUseWorkdays",
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_use_workdays: Option<bool>,
    /// Specifies an interval between repetitions for the weekly recurrence pattern.
    #[serde(
        rename = "weeklyRepetitions",
        alias = "WeeklyRepetitions",
        skip_serializing_if = "Option::is_none"
    )]
    pub weekly_repetitions: Option<i32>,
    /// Specifies a collection of days used in the weekly recurrence pattern.
    #[serde(
        rename = "weeklyDays",
        alias = "WeeklyDays",
        skip_serializing_if = "Option::is_none"
    )]
    pub weekly_days: Option<WeekDayType>,
    /// Determines whether to use ordinal day for the monthly recurrence pattern.
    #[serde(
        rename = "monthlyUseOrdinalDay",
        alias = "MonthlyUseOrdinalDay",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_use_ordinal_day: Option<bool>,
    /// Specifies an ordinal number of the monthly recurrence pattern. Can be one of the values of OrdinalNumber enum.
    #[serde(
        rename = "monthlyOrdinalNumber",
        alias = "MonthlyOrdinalNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_ordinal_number: Option<OrdinalNumber>,
    /// Specifies a day of the monthly recurrence pattern when using ordinal day. Can be one of the values of DayOfWeek enum.
    #[serde(
        rename = "monthlyOrdinalDay",
        alias = "MonthlyOrdinalDay",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_ordinal_day: Option<DayOfWeek>,
    /// Specifies a number of repetitions for the monthly recurrence pattern when using ordinal day.
    #[serde(
        rename = "monthlyOrdinalRepetitions",
        alias = "MonthlyOrdinalRepetitions",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_ordinal_repetitions: Option<i32>,
    /// Specifies a number of day of the monthly recurrence pattern.
    #[serde(
        rename = "monthlyDay",
        alias = "MonthlyDay",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_day: Option<i32>,
    /// Specifies a number of repetitions for the monthly recurrence pattern.
    #[serde(
        rename = "monthlyRepetitions",
        alias = "MonthlyRepetitions",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_repetitions: Option<i32>,
    /// Determines whether to use ordinal day for the yearly recurrence pattern.
    #[serde(
        rename = "yearlyUseOrdinalDay",
        alias = "YearlyUseOrdinalDay",
        skip_serializing_if = "Option::is_none"
    )]
    pub yearly_use_ordinal_day: Option<bool>,
    /// Specifies a date for the yearly recurrence pattern.
    #[serde(
        rename = "yearlyDate",
        alias = "YearlyDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub yearly_date: Option<chrono::NaiveDateTime>,
    /// Specifies an ordinal number of the yearly recurrence pattern. Can be one of the values of OrdinalNumber enum.
    #[serde(
        rename = "yearlyOrdinalNumber",
        alias = "YearlyOrdinalNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub yearly_ordinal_number: Option<OrdinalNumber>,
    /// Specifies a weekday of the yearly recurrence pattern when using ordinal day. Can be one of the values of DayOfWeek enum.
    #[serde(
        rename = "yearlyOrdinalDay",
        alias = "YearlyOrdinalDay",
        skip_serializing_if = "Option::is_none"
    )]
    pub yearly_ordinal_day: Option<DayOfWeek>,
    /// Specifies a month of the yearly recurrence pattern when using ordinal day. Can be one of the values of Month enum.
    #[serde(
        rename = "yearlyOrdinalMonth",
        alias = "YearlyOrdinalMonth",
        skip_serializing_if = "Option::is_none"
    )]
    pub yearly_ordinal_month: Option<Month>,
}

/// RecurringInfo responce
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RecurringInfoResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Gets or sets RecurringInfo
    #[serde(
        rename = "recurringInfo",
        alias = "RecurringInfo",
        skip_serializing_if = "Option::is_none"
    )]
    pub recurring_info: Option<RecurringInfo>,
}

/// Specifies a type of the project's graphical report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReportType {
    ProjectOverview,
    CostOverview,
    WorkOverview,
    ResourceOverview,
    ResourceCostOverview,
    CriticalTasks,
    LateTasks,
    Milestones,
    UpcomingTask,
    CostOverruns,
    TaskCostOverview,
    OverallocatedResources,
    SlippingTasks,
    BestPracticeAnalyzer,
    Burndown,
    CashFlow,
}

impl std::fmt::Display for ReportType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ReportType::ProjectOverview => "ProjectOverview",
            ReportType::CostOverview => "CostOverview",
            ReportType::WorkOverview => "WorkOverview",
            ReportType::ResourceOverview => "ResourceOverview",
            ReportType::ResourceCostOverview => "ResourceCostOverview",
            ReportType::CriticalTasks => "CriticalTasks",
            ReportType::LateTasks => "LateTasks",
            ReportType::Milestones => "Milestones",
            ReportType::UpcomingTask => "UpcomingTask",
            ReportType::CostOverruns => "CostOverruns",
            ReportType::TaskCostOverview => "TaskCostOverview",
            ReportType::OverallocatedResources => "OverallocatedResources",
            ReportType::SlippingTasks => "SlippingTasks",
            ReportType::BestPracticeAnalyzer => "BestPracticeAnalyzer",
            ReportType::Burndown => "Burndown",
            ReportType::CashFlow => "CashFlow",
        };
        write!(f, "{}", value)
    }
}

/// Represents a project resource.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Resource {
    ///         Gets the flag indicating whether resource is a root resource. Root resource is         a special resource which is intended to support internals of MS Project's formats         and is not intended to be used directly from the user's code.     
    #[serde(
        rename = "isRoot",
        alias = "IsRoot",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_root: Option<bool>,
    /// The name of a resource.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// The unique identifier of a resource.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// The position identifier of a resource within the list of resources.
    #[serde(rename = "id", alias = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Contains the generated unique identification code for the resource.             
    #[serde(
        rename = "guid",
        alias = "Guid",
        skip_serializing_if = "Option::is_none"
    )]
    pub guid: Option<String>,
    /// The type of a resource.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<ResourceType>,
    /// Determines whether a resource is null.
    #[serde(
        rename = "isNull",
        alias = "IsNull",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_null: Option<bool>,
    /// The initials of a resource.
    #[serde(
        rename = "initials",
        alias = "Initials",
        skip_serializing_if = "Option::is_none"
    )]
    pub initials: Option<String>,
    /// The phonetic spelling of the resource name. For use with Japanese only.
    #[serde(
        rename = "phonetics",
        alias = "Phonetics",
        skip_serializing_if = "Option::is_none"
    )]
    pub phonetics: Option<String>,
    /// The NT account associated with a resource.
    #[serde(
        rename = "ntAccount",
        alias = "NtAccount",
        skip_serializing_if = "Option::is_none"
    )]
    pub nt_account: Option<String>,
    /// The NT account associated with a resource.
    #[serde(
        rename = "windowsUserAccount",
        alias = "WindowsUserAccount",
        skip_serializing_if = "Option::is_none"
    )]
    pub windows_user_account: Option<String>,
    /// The type of a workgroup to which a resource belongs. WorkGroupType type.
    #[serde(
        rename = "workgroup",
        alias = "Workgroup",
        skip_serializing_if = "Option::is_none"
    )]
    pub workgroup: Option<WorkGroupType>,
    /// The unit of measure for the material resource. Read/write String.
    #[serde(
        rename = "materialLabel",
        alias = "MaterialLabel",
        skip_serializing_if = "Option::is_none"
    )]
    pub material_label: Option<String>,
    /// The code or other information about a resource.
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<String>,
    /// The group to which a resource belongs.
    #[serde(
        rename = "group",
        alias = "Group",
        skip_serializing_if = "Option::is_none"
    )]
    pub group: Option<String>,
    #[serde(
        rename = "emailAddress",
        alias = "EmailAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub email_address: Option<String>,
    /// The title of a hyperlink associated with a resource.
    #[serde(
        rename = "hyperlink",
        alias = "Hyperlink",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink: Option<String>,
    /// The hyperlink associated with a resource.
    #[serde(
        rename = "hyperlinkAddress",
        alias = "HyperlinkAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink_address: Option<String>,
    /// The document bookmark of a hyperlink associated with a resource. Read/write String.
    #[serde(
        rename = "hyperlinkSubAddress",
        alias = "HyperlinkSubAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink_sub_address: Option<String>,
    /// The maximum number of units of a resource is available.
    #[serde(
        rename = "maxUnits",
        alias = "MaxUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_units: Option<f64>,
    /// The largest number of units assigned to a resource at any time.
    #[serde(
        rename = "peakUnits",
        alias = "PeakUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub peak_units: Option<f64>,
    #[serde(
        rename = "overAllocated",
        alias = "OverAllocated",
        skip_serializing_if = "Option::is_none"
    )]
    pub over_allocated: Option<bool>,
    /// The first date when a resource is available.
    #[serde(
        rename = "availableFrom",
        alias = "AvailableFrom",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub available_from: Option<chrono::NaiveDateTime>,
    /// The last date when a resource is available.
    #[serde(
        rename = "availableTo",
        alias = "AvailableTo",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub available_to: Option<chrono::NaiveDateTime>,
    /// The scheduled start date of a resource. This property is calculated on demand and cannot be set directly.
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    /// The scheduled finish date of a resource. This property is calculated on demand and cannot be set directly.
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
    /// Determines whether a resource can be leveled.
    #[serde(
        rename = "canLevel",
        alias = "CanLevel",
        skip_serializing_if = "Option::is_none"
    )]
    pub can_level: Option<bool>,
    /// Determines how cost is accrued against the resource.
    #[serde(
        rename = "accrueAt",
        alias = "AccrueAt",
        skip_serializing_if = "Option::is_none"
    )]
    pub accrue_at: Option<CostAccrualType>,
    /// The total work assigned to a resource across all assigned tasks.
    #[serde(
        rename = "work",
        alias = "Work",
        skip_serializing_if = "Option::is_none"
    )]
    pub work: Option<String>,
    /// The amount of non-overtime work assigned to a resource.
    #[serde(
        rename = "regularWork",
        alias = "RegularWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub regular_work: Option<String>,
    /// The amount of overtime work assigned to a resource.
    #[serde(
        rename = "overtimeWork",
        alias = "OvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_work: Option<String>,
    /// The amount of actual work performed by a resource.
    #[serde(
        rename = "actualWork",
        alias = "ActualWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_work: Option<String>,
    /// The amount of remaining work required to complete all assigned tasks.
    #[serde(
        rename = "remainingWork",
        alias = "RemainingWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_work: Option<String>,
    /// The amount of actual overtime work performed by a resource.
    #[serde(
        rename = "actualOvertimeWork",
        alias = "ActualOvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_work: Option<String>,
    /// The amount of remaining overtime work required to complete all tasks.
    #[serde(
        rename = "remainingOvertimeWork",
        alias = "RemainingOvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_overtime_work: Option<String>,
    /// The percentage of work completed across all tasks.
    #[serde(
        rename = "percentWorkComplete",
        alias = "PercentWorkComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub percent_work_complete: Option<i32>,
    /// The standard rate of a resource. This value retrieved from the current date if a rate table exists for a resource.
    #[serde(
        rename = "standardRate",
        alias = "StandardRate",
        skip_serializing_if = "Option::is_none"
    )]
    pub standard_rate: Option<f32>,
    /// The units used by Microsoft Project to display the standard rate.
    #[serde(
        rename = "standardRateFormat",
        alias = "StandardRateFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub standard_rate_format: Option<RateFormatType>,
    /// The total project cost for a resource across all assigned tasks.
    #[serde(
        rename = "cost",
        alias = "Cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<f32>,
    /// The units used by Microsoft Project to display the overtime rate.
    #[serde(
        rename = "overtimeRateFormat",
        alias = "OvertimeRateFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_rate_format: Option<RateFormatType>,
    /// The total overtime cost of a resource including actual and remaining overtime costs.
    #[serde(
        rename = "overtimeCost",
        alias = "OvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_cost: Option<f32>,
    /// The cost per use of a resource. This value retrieved from the current date if a rate table exists for the resource.
    #[serde(
        rename = "costPerUse",
        alias = "CostPerUse",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost_per_use: Option<f32>,
    /// The actual cost incurred by the resource across all assigned tasks.
    #[serde(
        rename = "actualCost",
        alias = "ActualCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_cost: Option<f32>,
    /// The actual overtime cost incurred by the resource across all assigned tasks.
    #[serde(
        rename = "actualOvertimeCost",
        alias = "ActualOvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_cost: Option<f32>,
    /// The remaining projected cost of a resource to complete all assigned tasks.
    #[serde(
        rename = "remainingCost",
        alias = "RemainingCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_cost: Option<f32>,
    /// The remaining projected overtime cost of a resource to complete all assigned tasks.
    #[serde(
        rename = "remainingOvertimeCost",
        alias = "RemainingOvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_overtime_cost: Option<f32>,
    /// The difference between a baseline work and a work
    #[serde(
        rename = "workVariance",
        alias = "WorkVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub work_variance: Option<f64>,
    /// The difference between a baseline cost and a cost.
    #[serde(
        rename = "costVariance",
        alias = "CostVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost_variance: Option<f64>,
    /// The earned value schedule variance, through the project status date.
    #[serde(rename = "sv", alias = "Sv", skip_serializing_if = "Option::is_none")]
    pub sv: Option<f64>,
    /// The earned value cost variance, through the project status date.
    #[serde(rename = "cv", alias = "Cv", skip_serializing_if = "Option::is_none")]
    pub cv: Option<f64>,
    /// The actual cost of a work performed by a resource for the project to-date.
    #[serde(
        rename = "acwp",
        alias = "Acwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub acwp: Option<f64>,
    /// The calendar of a resource.
    #[serde(
        rename = "calendarUid",
        alias = "CalendarUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar_uid: Option<i32>,
    /// Notes' plain text extracted from RTF data.
    #[serde(
        rename = "notesText",
        alias = "NotesText",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes_text: Option<String>,
    /// The text notes associated with a resource.
    #[serde(
        rename = "notes",
        alias = "Notes",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes: Option<String>,
    /// The text notes in RTF format. Supported for MPP formats only.
    #[serde(
        rename = "notesRTF",
        alias = "NotesRTF",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes_rtf: Option<String>,
    /// The budget cost of a work scheduled for a resource.
    #[serde(
        rename = "bcws",
        alias = "Bcws",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcws: Option<f64>,
    /// The budgeted cost of a work performed by a resource for the project to-date.
    #[serde(
        rename = "bcwp",
        alias = "Bcwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcwp: Option<f64>,
    /// Determines whether a resource is generic.
    #[serde(
        rename = "isGeneric",
        alias = "IsGeneric",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_generic: Option<bool>,
    /// Determines whether a resource is inactive.
    #[serde(
        rename = "isInactive",
        alias = "IsInactive",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_inactive: Option<bool>,
    /// Determines whether a resource is an Enterprise resource.
    #[serde(
        rename = "isEnterprise",
        alias = "IsEnterprise",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_enterprise: Option<bool>,
    /// The booking type of a resource.
    #[serde(
        rename = "bookingType",
        alias = "BookingType",
        skip_serializing_if = "Option::is_none"
    )]
    pub booking_type: Option<BookingType>,
    /// The duration through which actual work is protected.
    #[serde(
        rename = "actualWorkProtected",
        alias = "ActualWorkProtected",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_work_protected: Option<String>,
    /// The duration through which actual overtime work is protected.
    #[serde(
        rename = "actualOvertimeWorkProtected",
        alias = "ActualOvertimeWorkProtected",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_work_protected: Option<String>,
    /// The Active Directory Guid for a resource.
    #[serde(
        rename = "activeDirectoryGuid",
        alias = "ActiveDirectoryGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub active_directory_guid: Option<String>,
    /// The date when a resource was created.
    #[serde(
        rename = "creationDate",
        alias = "CreationDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub creation_date: Option<chrono::NaiveDateTime>,
    /// Indicates which cost center the costs accrued by the resource should be charged to.
    #[serde(
        rename = "costCenter",
        alias = "CostCenter",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost_center: Option<String>,
    /// Determines whether a resource is a cost resource.
    #[serde(
        rename = "isCostResource",
        alias = "IsCostResource",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_cost_resource: Option<bool>,
    /// Determines whether the current resource is a team resource.             
    #[serde(
        rename = "teamAssignmentPool",
        alias = "TeamAssignmentPool",
        skip_serializing_if = "Option::is_none"
    )]
    pub team_assignment_pool: Option<bool>,
    /// The name of an assignment owner.
    #[serde(
        rename = "assignmentOwner",
        alias = "AssignmentOwner",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignment_owner: Option<String>,
    /// The GUID of an assignment owner.
    #[serde(
        rename = "assignmentOwnerGuid",
        alias = "AssignmentOwnerGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignment_owner_guid: Option<String>,
    /// Determines whether a resource is a budget resource.
    #[serde(
        rename = "isBudget",
        alias = "IsBudget",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_budget: Option<bool>,
    /// The budget work for a budget work or material resource.
    #[serde(
        rename = "budgetWork",
        alias = "BudgetWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_work: Option<String>,
    /// The budget cost for a budget cost resource.
    #[serde(
        rename = "budgetCost",
        alias = "BudgetCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_cost: Option<f32>,
    /// The overtime rate of a resource. This value retrieved from the current date if a rate table exists for a resource.
    #[serde(
        rename = "overtimeRate",
        alias = "OvertimeRate",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_rate: Option<f32>,
    /// Gets or sets the collection of baseline values of the resource.
    #[serde(
        rename = "baselines",
        alias = "Baselines",
        skip_serializing_if = "Option::is_none"
    )]
    pub baselines: Option<Vec<Baseline>>,
    /// Resource extended attributes.
    #[serde(
        rename = "extendedAttributes",
        alias = "ExtendedAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    pub extended_attributes: Option<Vec<ExtendedAttribute>>,
    /// Resource outline codes.
    #[serde(
        rename = "outlineCodes",
        alias = "OutlineCodes",
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_codes: Option<Vec<OutlineCode>>,
}

/// Represents a resource assignment in a project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceAssignment {
    /// Returns or sets a task unique id to which a resource is assigned.
    #[serde(
        rename = "taskUid",
        alias = "TaskUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_uid: Option<i32>,
    /// Returns or sets a resource unique id assigned to a task.
    #[serde(
        rename = "resourceUid",
        alias = "ResourceUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_uid: Option<i32>,
    /// Returns or sets the global unique identifier of an assignment.
    #[serde(
        rename = "guid",
        alias = "Guid",
        skip_serializing_if = "Option::is_none"
    )]
    pub guid: Option<String>,
    /// Returns or sets the unique identifier of an assignment.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// Returns or sets the amount of a work completed on an assignment.
    #[serde(
        rename = "percentWorkComplete",
        alias = "PercentWorkComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub percent_work_complete: Option<i32>,
    /// Returns or sets the actual cost incurred on an assignment.
    #[serde(
        rename = "actualCost",
        alias = "ActualCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_cost: Option<f32>,
    /// Returns or sets the actual finish date of an assignment.
    #[serde(
        rename = "actualFinish",
        alias = "ActualFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub actual_finish: Option<chrono::NaiveDateTime>,
    /// Returns or sets the actual overtime cost incurred on an assignment.
    #[serde(
        rename = "actualOvertimeCost",
        alias = "ActualOvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_cost: Option<f32>,
    /// Returns or sets the actual amount of an overtime work incurred on an assignment.
    #[serde(
        rename = "actualOvertimeWork",
        alias = "ActualOvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_work: Option<String>,
    /// Returns or sets the actual start date of an assignment.
    #[serde(
        rename = "actualStart",
        alias = "ActualStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub actual_start: Option<chrono::NaiveDateTime>,
    /// Returns or sets the actual amount of a work incurred on an assignment.
    #[serde(
        rename = "actualWork",
        alias = "ActualWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_work: Option<String>,
    /// Returns or sets the actual cost of a work performed on an assignment to-date.
    #[serde(
        rename = "acwp",
        alias = "Acwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub acwp: Option<f64>,
    /// Determines whether a resource has accepted all of its assignments.
    #[serde(
        rename = "confirmed",
        alias = "Confirmed",
        skip_serializing_if = "Option::is_none"
    )]
    pub confirmed: Option<bool>,
    /// Returns or sets the projected or scheduled cost of an assignment.
    #[serde(
        rename = "cost",
        alias = "Cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<f32>,
    /// Returns or sets the cost rate table used for this assignment.
    #[serde(
        rename = "costRateTableType",
        alias = "CostRateTableType",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost_rate_table_type: Option<RateType>,
    /// Returns or sets the difference between the cost and baseline cost of a resource.
    #[serde(
        rename = "costVariance",
        alias = "CostVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost_variance: Option<f64>,
    /// Returns or sets the earned value cost variance.
    #[serde(rename = "cv", alias = "Cv", skip_serializing_if = "Option::is_none")]
    pub cv: Option<f64>,
    /// Returns or sets the delay of an assignment.
    #[serde(
        rename = "delay",
        alias = "Delay",
        skip_serializing_if = "Option::is_none"
    )]
    pub delay: Option<i32>,
    /// Returns or sets the scheduled finish date of an assignment.
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
    /// Returns or sets the variance of an assignment finish date from a baseline finish date.
    #[serde(
        rename = "finishVariance",
        alias = "FinishVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub finish_variance: Option<i32>,
    /// Returns or sets the title of the hyperlink associated with an assignment.
    #[serde(
        rename = "hyperlink",
        alias = "Hyperlink",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink: Option<String>,
    /// Returns or sets the hyperlink associated with an assignment.
    #[serde(
        rename = "hyperlinkAddress",
        alias = "HyperlinkAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink_address: Option<String>,
    /// Returns or sets the document bookmark of the hyperlink associated with an assignment.
    #[serde(
        rename = "hyperlinkSubAddress",
        alias = "HyperlinkSubAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink_sub_address: Option<String>,
    /// Returns or sets the variance of an assignment work from the baseline work as minutes.
    #[serde(
        rename = "workVariance",
        alias = "WorkVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub work_variance: Option<f64>,
    /// Determines whether the Units have Fixed Rate.
    #[serde(
        rename = "hasFixedRateUnits",
        alias = "HasFixedRateUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub has_fixed_rate_units: Option<bool>,
    /// Determines whether the consumption of an assigned material resource occurs in a single, fixed amount.
    #[serde(
        rename = "fixedMaterial",
        alias = "FixedMaterial",
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_material: Option<bool>,
    /// Returns or sets the delay caused by leveling.
    #[serde(
        rename = "levelingDelay",
        alias = "LevelingDelay",
        skip_serializing_if = "Option::is_none"
    )]
    pub leveling_delay: Option<i32>,
    /// Returns or sets the duration format of a delay.
    #[serde(
        rename = "levelingDelayFormat",
        alias = "LevelingDelayFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub leveling_delay_format: Option<TimeUnitType>,
    /// Determines whether the Project is linked to another OLE object.
    #[serde(
        rename = "linkedFields",
        alias = "LinkedFields",
        skip_serializing_if = "Option::is_none"
    )]
    pub linked_fields: Option<bool>,
    /// Determines whether the assignment is a milestone.
    #[serde(
        rename = "milestone",
        alias = "Milestone",
        skip_serializing_if = "Option::is_none"
    )]
    pub milestone: Option<bool>,
    /// Returns or sets the text notes associated with an assignment.
    #[serde(
        rename = "notes",
        alias = "Notes",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes: Option<String>,
    /// Determines whether the assignment is overallocated.
    #[serde(
        rename = "overallocated",
        alias = "Overallocated",
        skip_serializing_if = "Option::is_none"
    )]
    pub overallocated: Option<bool>,
    /// Returns or sets the sum of the actual and remaining overtime cost of an assignment.
    #[serde(
        rename = "overtimeCost",
        alias = "OvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_cost: Option<f32>,
    /// Returns or sets the scheduled overtime work of an assignment.
    #[serde(
        rename = "overtimeWork",
        alias = "OvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_work: Option<String>,
    /// Returns or sets the largest number of a resource's units assigned to a task.
    #[serde(
        rename = "peakUnits",
        alias = "PeakUnits",
        skip_serializing_if = "Option::is_none"
    )]
    pub peak_units: Option<f64>,
    /// Returns or sets the amount of a non-overtime work scheduled for an assignment.
    #[serde(
        rename = "regularWork",
        alias = "RegularWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub regular_work: Option<String>,
    /// Returns or sets the remaining projected cost of completing an assignment.
    #[serde(
        rename = "remainingCost",
        alias = "RemainingCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_cost: Option<f32>,
    /// Returns or sets the remaining projected overtime cost of completing an assignment.
    #[serde(
        rename = "remainingOvertimeCost",
        alias = "RemainingOvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_overtime_cost: Option<f32>,
    /// Returns or sets the remaining overtime work scheduled to complete an assignment.
    #[serde(
        rename = "remainingOvertimeWork",
        alias = "RemainingOvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_overtime_work: Option<String>,
    /// Returns or sets the remaining work scheduled to complete an assignment.
    #[serde(
        rename = "remainingWork",
        alias = "RemainingWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_work: Option<String>,
    /// Determines whether the response has been received for a TeamAssign message.
    #[serde(
        rename = "responsePending",
        alias = "ResponsePending",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_pending: Option<bool>,
    /// Returns or sets the scheduled start date of an assignment.
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    /// Returns or sets the date when assignment is stopped.
    #[serde(
        rename = "stop",
        alias = "Stop",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub stop: Option<chrono::NaiveDateTime>,
    /// Returns or sets the date when assignment is resumed.
    #[serde(
        rename = "resume",
        alias = "Resume",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub resume: Option<chrono::NaiveDateTime>,
    /// Returns or sets the variance of an assignment start date from a baseline start date.
    #[serde(
        rename = "startVariance",
        alias = "StartVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub start_variance: Option<i32>,
    /// Determines whether the task is a summary task.
    #[serde(
        rename = "summary",
        alias = "Summary",
        skip_serializing_if = "Option::is_none"
    )]
    pub summary: Option<bool>,
    /// Returns or sets the earned value schedule variance, through the project status date.
    #[serde(rename = "sv", alias = "Sv", skip_serializing_if = "Option::is_none")]
    pub sv: Option<f64>,
    /// Returns or sets the number of units for an assignment.
    #[serde(
        rename = "units",
        alias = "Units",
        skip_serializing_if = "Option::is_none"
    )]
    pub units: Option<f64>,
    /// Determines whether the resource assigned to a task needs to be updated as to the status of the task.
    #[serde(
        rename = "updateNeeded",
        alias = "UpdateNeeded",
        skip_serializing_if = "Option::is_none"
    )]
    pub update_needed: Option<bool>,
    /// Returns or sets the difference between basline cost and total cost. Read/write Double.
    #[serde(rename = "vac", alias = "Vac", skip_serializing_if = "Option::is_none")]
    pub vac: Option<f64>,
    /// Returns or sets the amount of scheduled work for an assignment. Read/write TimeSpan.
    #[serde(
        rename = "work",
        alias = "Work",
        skip_serializing_if = "Option::is_none"
    )]
    pub work: Option<String>,
    /// Returns or sets the work contour of an assignment.
    #[serde(
        rename = "workContour",
        alias = "WorkContour",
        skip_serializing_if = "Option::is_none"
    )]
    pub work_contour: Option<WorkContourType>,
    /// Returns or sets the budgeted cost of a work on assignment.
    #[serde(
        rename = "bcws",
        alias = "Bcws",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcws: Option<f64>,
    /// Returns or sets the budgeted cost of a work performed on assignment to-date.
    #[serde(
        rename = "bcwp",
        alias = "Bcwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcwp: Option<f64>,
    /// Returns or sets the booking type of an assignment.
    #[serde(
        rename = "bookingType",
        alias = "BookingType",
        skip_serializing_if = "Option::is_none"
    )]
    pub booking_type: Option<BookingType>,
    /// Returns or sets the duration through which actual work is protected.
    #[serde(
        rename = "actualWorkProtected",
        alias = "ActualWorkProtected",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_work_protected: Option<String>,
    /// Returns or sets the duration through which actual overtime work is protected.
    #[serde(
        rename = "actualOvertimeWorkProtected",
        alias = "ActualOvertimeWorkProtected",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_work_protected: Option<String>,
    /// Returns or sets the date that the assignment was created.
    #[serde(
        rename = "creationDate",
        alias = "CreationDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub creation_date: Option<chrono::NaiveDateTime>,
    /// Returns or sets the name of an assignment owner.
    #[serde(
        rename = "assnOwner",
        alias = "AssnOwner",
        skip_serializing_if = "Option::is_none"
    )]
    pub assn_owner: Option<String>,
    /// Returns or sets the Guid of an assignment owner.
    #[serde(
        rename = "assnOwnerGuid",
        alias = "AssnOwnerGuid",
        skip_serializing_if = "Option::is_none"
    )]
    pub assn_owner_guid: Option<String>,
    /// Returns or sets the budgeted cost of resources on an assignment.
    #[serde(
        rename = "budgetCost",
        alias = "BudgetCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_cost: Option<f32>,
    /// Returns or sets the budgeted work amount for a work or material resources on an assignment.
    #[serde(
        rename = "budgetWork",
        alias = "BudgetWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_work: Option<String>,
    /// Returns the time unit for the usage rate of the material resource assignment.
    #[serde(
        rename = "rateScale",
        alias = "RateScale",
        skip_serializing_if = "Option::is_none"
    )]
    pub rate_scale: Option<RateScaleType>,
    /// List of ResourceAssignment's Baseline values.
    #[serde(
        rename = "baselines",
        alias = "Baselines",
        skip_serializing_if = "Option::is_none"
    )]
    pub baselines: Option<Vec<AssignmentBaseline>>,
    /// ResourceAssignment extended attributes.
    #[serde(
        rename = "extendedAttributes",
        alias = "ExtendedAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    pub extended_attributes: Option<Vec<ExtendedAttribute>>,
    /// Represents a collection of TimephasedData objects.
    #[serde(
        rename = "timephasedData",
        alias = "TimephasedData",
        skip_serializing_if = "Option::is_none"
    )]
    pub timephased_data: Option<Vec<TimephasedData>>,
}

/// ResourceAssignments model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceAssignments {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "list",
        alias = "List",
        skip_serializing_if = "Option::is_none"
    )]
    pub list: Option<Vec<ResourceAssignment>>,
}

/// Represents a single bucket of a resource grouping result: the resources sharing the same group key.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceGroupBucket {
    /// The group key the bucketed resources share.
    #[serde(rename = "key", alias = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Resources falling into this bucket.
    #[serde(
        rename = "resources",
        alias = "Resources",
        skip_serializing_if = "Option::is_none"
    )]
    pub resources: Option<Vec<ResourceItem>>,
}

/// Resource's brief info
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    #[serde(rename = "id", alias = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}

/// ResourceItem response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceItemResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// ResourceItem DTO.
    #[serde(
        rename = "resourceItem",
        alias = "ResourceItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_item: Option<ResourceItem>,
}

/// ResourceItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "resourceItem",
        alias = "ResourceItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource_item: Option<Vec<ResourceItem>>,
}

/// ResourceItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "resources",
        alias = "Resources",
        skip_serializing_if = "Option::is_none"
    )]
    pub resources: Option<ResourceItems>,
}

/// Task response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ResourceResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Resource DTO.
    #[serde(
        rename = "resource",
        alias = "Resource",
        skip_serializing_if = "Option::is_none"
    )]
    pub resource: Option<Resource>,
}

/// Specifies the type of a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceType {
    Material,
    Work,
    Cost,
}

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ResourceType::Material => "Material",
            ResourceType::Work => "Work",
            ResourceType::Cost => "Cost",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the rollup type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RollupType {
    Null,
    Maximum,
    Minimum,
    Count,
    Sum,
    Average,
    AverageFirstSublevel,
    CountFirstSublevel,
    CountNonsummaries,
}

impl std::fmt::Display for RollupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            RollupType::Null => "Null",
            RollupType::Maximum => "Maximum",
            RollupType::Minimum => "Minimum",
            RollupType::Count => "Count",
            RollupType::Sum => "Sum",
            RollupType::Average => "Average",
            RollupType::AverageFirstSublevel => "AverageFirstSublevel",
            RollupType::CountFirstSublevel => "CountFirstSublevel",
            RollupType::CountNonsummaries => "CountNonsummaries",
        };
        write!(f, "{}", value)
    }
}

/// Storage exists
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StorageExist {
    /// Shows that the storage exists.             
    #[serde(
        rename = "exists",
        alias = "Exists",
        skip_serializing_if = "Option::is_none"
    )]
    pub exists: Option<bool>,
}

/// File or folder information
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StorageFile {
    /// File or folder name.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// True if it is a folder.
    #[serde(
        rename = "isFolder",
        alias = "IsFolder",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_folder: Option<bool>,
    /// File or folder last modified DateTime.
    #[serde(
        rename = "modifiedDate",
        alias = "ModifiedDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub modified_date: Option<chrono::NaiveDateTime>,
    /// File or folder size.
    #[serde(
        rename = "size",
        alias = "Size",
        skip_serializing_if = "Option::is_none"
    )]
    pub size: Option<i64>,
    /// File or folder path.
    #[serde(
        rename = "path",
        alias = "Path",
        skip_serializing_if = "Option::is_none"
    )]
    pub path: Option<String>,
}

/// Specifies the type of a calculation of the custom attribute's value for summary  rows.             
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SummaryRowsCalculationType {
    None,
    Rollup,
    UseFormula,
}

impl std::fmt::Display for SummaryRowsCalculationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            SummaryRowsCalculationType::None => "None",
            SummaryRowsCalculationType::Rollup => "Rollup",
            SummaryRowsCalculationType::UseFormula => "UseFormula",
        };
        write!(f, "{}", value)
    }
}

/// Represents a text style in a view table.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TableTextStyle {
    /// Gets a row unique id. Return -1 if the style is to be applied to all rows of a view.
    #[serde(
        rename = "rowUid",
        alias = "RowUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub row_uid: Option<i32>,
    /// Gets or sets a field the style is to be applied to.
    #[serde(
        rename = "field",
        alias = "Field",
        skip_serializing_if = "Option::is_none"
    )]
    pub field: Option<Field>,
    /// Returns a value of the TextItemType enum.
    #[serde(
        rename = "itemType",
        alias = "ItemType",
        skip_serializing_if = "Option::is_none"
    )]
    pub item_type: Option<TextItemType>,
    /// Gets or sets color of the text.
    #[serde(
        rename = "color",
        alias = "Color",
        skip_serializing_if = "Option::is_none"
    )]
    pub color: Option<Colors>,
    /// Gets or sets background pattern of the text style.
    #[serde(
        rename = "backgroundPattern",
        alias = "BackgroundPattern",
        skip_serializing_if = "Option::is_none"
    )]
    pub background_pattern: Option<BackgroundPattern>,
    /// Gets or sets background color of the text style.
    #[serde(
        rename = "backgroundColor",
        alias = "BackgroundColor",
        skip_serializing_if = "Option::is_none"
    )]
    pub background_color: Option<Colors>,
}

/// TableTextStyle Response
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TableTextStyleResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Table text style of specified view
    #[serde(
        rename = "tableTextStyle",
        alias = "TableTextStyle",
        skip_serializing_if = "Option::is_none"
    )]
    pub table_text_style: Option<TableTextStyle>,
}

/// TableTextStyles Response
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TableTextStylesResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Array of table text styles of specified view
    #[serde(
        rename = "items",
        alias = "Items",
        skip_serializing_if = "Option::is_none"
    )]
    pub items: Option<Vec<TableTextStyle>>,
}

/// Represents project task.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Task {
    /// The unique id of a task.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// The position of a task in collection.
    #[serde(rename = "id", alias = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// The name of a task.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// The duration of a task entered by the user as a text.
    #[serde(
        rename = "durationText",
        alias = "DurationText",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_text: Option<String>,
    /// The duration of a task.
    #[serde(
        rename = "duration",
        alias = "Duration",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration: Option<String>,
    /// The start date of a task.
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    /// The finish date of a task.
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
    /// Returns the task's start text.
    #[serde(
        rename = "startText",
        alias = "StartText",
        skip_serializing_if = "Option::is_none"
    )]
    pub start_text: Option<String>,
    /// Returns the task's finish text.
    #[serde(
        rename = "finishText",
        alias = "FinishText",
        skip_serializing_if = "Option::is_none"
    )]
    pub finish_text: Option<String>,
    /// The percent complete of a task.
    #[serde(
        rename = "percentComplete",
        alias = "PercentComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub percent_complete: Option<i32>,
    /// The percent work complete of a task.
    #[serde(
        rename = "percentWorkComplete",
        alias = "PercentWorkComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub percent_work_complete: Option<i32>,
    /// Determines if a task is active.
    #[serde(
        rename = "isActive",
        alias = "IsActive",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_active: Option<bool>,
    /// The actual cost of a task.
    #[serde(
        rename = "actualCost",
        alias = "ActualCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_cost: Option<f32>,
    /// The actual duration of a task.
    #[serde(
        rename = "actualDuration",
        alias = "ActualDuration",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_duration: Option<String>,
    /// The actual finish date of a task.
    #[serde(
        rename = "actualFinish",
        alias = "ActualFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub actual_finish: Option<chrono::NaiveDateTime>,
    /// The actual overtime cost of a task.
    #[serde(
        rename = "actualOvertimeCost",
        alias = "ActualOvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_cost: Option<f32>,
    /// The actual overtime work of a task.
    #[serde(
        rename = "actualOvertimeWork",
        alias = "ActualOvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_work: Option<String>,
    /// The duration through which actual work is protected. Reading supported for XML format only.
    #[serde(
        rename = "actualWorkProtected",
        alias = "ActualWorkProtected",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_work_protected: Option<String>,
    /// The duration through which actual overtime work is protected. Reading supported for XML format only.
    #[serde(
        rename = "actualOvertimeWorkProtected",
        alias = "ActualOvertimeWorkProtected",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_overtime_work_protected: Option<String>,
    /// The actual start date of a task.
    #[serde(
        rename = "actualStart",
        alias = "ActualStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub actual_start: Option<chrono::NaiveDateTime>,
    /// The amount of budgeted work for a project root task.
    #[serde(
        rename = "budgetWork",
        alias = "BudgetWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_work: Option<String>,
    /// The amount of budgeted cost for a project root task.
    #[serde(
        rename = "budgetCost",
        alias = "BudgetCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_cost: Option<f32>,
    /// Shows the specific date associated with certain constraint types,  such as Must Start On, Must Finish On, Start No Earlier Than, Start No Later Than, Finish No Earlier Than, and Finish No Later Than.
    #[serde(
        rename = "constraintDate",
        alias = "ConstraintDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub constraint_date: Option<chrono::NaiveDateTime>,
    /// Provides choices for the type of constraint that can be applied for scheduling a task.
    #[serde(
        rename = "constraintType",
        alias = "ConstraintType",
        skip_serializing_if = "Option::is_none"
    )]
    pub constraint_type: Option<ConstraintType>,
    /// The contact person for a task.
    #[serde(
        rename = "contact",
        alias = "Contact",
        skip_serializing_if = "Option::is_none"
    )]
    pub contact: Option<String>,
    /// The projected or scheduled cost of a task.
    #[serde(
        rename = "cost",
        alias = "Cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<f32>,
    /// Gets or sets a value of OutlineNumber.
    #[serde(
        rename = "outlineNumber",
        alias = "OutlineNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_number: Option<String>,
    /// The difference between the baseline cost and total cost for a task.
    #[serde(rename = "cv", alias = "Cv", skip_serializing_if = "Option::is_none")]
    pub cv: Option<f64>,
    /// The deadline for a task to be completed.
    #[serde(
        rename = "deadline",
        alias = "Deadline",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub deadline: Option<chrono::NaiveDateTime>,
    /// Contains the difference between the total duration of a task and the baseline duration of a task.
    #[serde(
        rename = "durationVariance",
        alias = "DurationVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_variance: Option<String>,
    /// The early finish date of a task.
    #[serde(
        rename = "earlyFinish",
        alias = "EarlyFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub early_finish: Option<chrono::NaiveDateTime>,
    /// The early start date of a task.
    #[serde(
        rename = "earlyStart",
        alias = "EarlyStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub early_start: Option<chrono::NaiveDateTime>,
    /// Determines whether a task is effort-driven.
    #[serde(
        rename = "isEffortDriven",
        alias = "IsEffortDriven",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_effort_driven: Option<bool>,
    /// Determines whether a task is external.
    #[serde(
        rename = "isExternalTask",
        alias = "IsExternalTask",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_external_task: Option<bool>,
    /// The source location and task identifier of an external task.
    #[serde(
        rename = "externalTaskProject",
        alias = "ExternalTaskProject",
        skip_serializing_if = "Option::is_none"
    )]
    pub external_task_project: Option<String>,
    /// If a task is an external task the property contains the task's external Id. Int32 type.
    #[serde(
        rename = "externalId",
        alias = "ExternalId",
        skip_serializing_if = "Option::is_none"
    )]
    pub external_id: Option<i32>,
    /// Contains the duration between the Early Finish and Late Finish dates.
    #[serde(
        rename = "finishSlack",
        alias = "FinishSlack",
        skip_serializing_if = "Option::is_none"
    )]
    pub finish_slack: Option<i32>,
    /// The variance of the task finish date from the baseline finish date as minutes.
    #[serde(
        rename = "finishVariance",
        alias = "FinishVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub finish_variance: Option<i32>,
    /// The fixed cost of a task.
    #[serde(
        rename = "fixedCost",
        alias = "FixedCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_cost: Option<f64>,
    /// Determines how the fixed cost is accrued against a task.
    #[serde(
        rename = "fixedCostAccrual",
        alias = "FixedCostAccrual",
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_cost_accrual: Option<CostAccrualType>,
    /// The amount of a free slack.
    #[serde(
        rename = "freeSlack",
        alias = "FreeSlack",
        skip_serializing_if = "Option::is_none"
    )]
    pub free_slack: Option<i32>,
    #[serde(
        rename = "guid",
        alias = "Guid",
        skip_serializing_if = "Option::is_none"
    )]
    pub guid: Option<String>,
    /// Indicates whether the task has an resource assigned which has more work on assigned tasks than can be completed within normal working capacity.
    #[serde(
        rename = "hasOverallocatedResource",
        alias = "HasOverallocatedResource",
        skip_serializing_if = "Option::is_none"
    )]
    pub has_overallocated_resource: Option<bool>,
    /// Determines whether the GANTT bar of a task is hidden when displayed in Microsoft Project.
    #[serde(
        rename = "hideBar",
        alias = "HideBar",
        skip_serializing_if = "Option::is_none"
    )]
    pub hide_bar: Option<bool>,
    /// Determines whether a task ignores the resource calendar.
    #[serde(
        rename = "ignoreResourceCalendar",
        alias = "IgnoreResourceCalendar",
        skip_serializing_if = "Option::is_none"
    )]
    pub ignore_resource_calendar: Option<bool>,
    /// The late finish date of a task.
    #[serde(
        rename = "lateFinish",
        alias = "LateFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub late_finish: Option<chrono::NaiveDateTime>,
    /// The late start date of a task.
    #[serde(
        rename = "lateStart",
        alias = "LateStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub late_start: Option<chrono::NaiveDateTime>,
    #[serde(
        rename = "isLevelAssignments",
        alias = "IsLevelAssignments",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_level_assignments: Option<bool>,
    #[serde(
        rename = "canLevelingSplit",
        alias = "CanLevelingSplit",
        skip_serializing_if = "Option::is_none"
    )]
    pub can_leveling_split: Option<bool>,
    /// The delay caused by leveling a task.
    #[serde(
        rename = "levelingDelay",
        alias = "LevelingDelay",
        skip_serializing_if = "Option::is_none"
    )]
    pub leveling_delay: Option<i32>,
    /// Shows whether a task is marked for further action or identification of some kind.             
    #[serde(
        rename = "isMarked",
        alias = "IsMarked",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_marked: Option<bool>,
    /// Determines whether a task is a milestone.
    #[serde(
        rename = "isMilestone",
        alias = "IsMilestone",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_milestone: Option<bool>,
    /// Determines whether a task is in the critical chain.
    #[serde(
        rename = "isCritical",
        alias = "IsCritical",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_critical: Option<bool>,
    /// Determines whether a task is an inserted project.
    #[serde(
        rename = "isSubproject",
        alias = "IsSubproject",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_subproject: Option<bool>,
    /// Determines whether a subproject is read-only.
    #[serde(
        rename = "isSubprojectReadOnly",
        alias = "IsSubprojectReadOnly",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_subproject_read_only: Option<bool>,
    /// The source location of a subproject. Read/write String.
    #[serde(
        rename = "subprojectName",
        alias = "SubprojectName",
        skip_serializing_if = "Option::is_none"
    )]
    pub subproject_name: Option<String>,
    /// Determines whether a task is a summary task.
    #[serde(
        rename = "isSummary",
        alias = "IsSummary",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_summary: Option<bool>,
    /// Unique ids of all subtasks.
    #[serde(
        rename = "subtasksUids",
        alias = "SubtasksUids",
        skip_serializing_if = "Option::is_none"
    )]
    pub subtasks_uids: Option<Vec<i32>>,
    /// The outline level of a task.
    #[serde(
        rename = "outlineLevel",
        alias = "OutlineLevel",
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_level: Option<i32>,
    #[serde(
        rename = "isOverAllocated",
        alias = "IsOverAllocated",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_over_allocated: Option<bool>,
    /// Determines whether a task is estimated.
    #[serde(
        rename = "isEstimated",
        alias = "IsEstimated",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_estimated: Option<bool>,
    /// The sum of an actual and remaining overtime cost of a task.
    #[serde(
        rename = "overtimeCost",
        alias = "OvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_cost: Option<f32>,
    /// The amount of an overtime work scheduled for a task.
    #[serde(
        rename = "overtimeWork",
        alias = "OvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub overtime_work: Option<String>,
    /// The percentage complete value entered by the Project Manager.
    #[serde(
        rename = "physicalPercentComplete",
        alias = "PhysicalPercentComplete",
        skip_serializing_if = "Option::is_none"
    )]
    pub physical_percent_complete: Option<i32>,
    #[serde(
        rename = "preLeveledFinish",
        alias = "PreLeveledFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub pre_leveled_finish: Option<chrono::NaiveDateTime>,
    #[serde(
        rename = "preLeveledStart",
        alias = "PreLeveledStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub pre_leveled_start: Option<chrono::NaiveDateTime>,
    /// Determines whether a task is a recurring task.
    #[serde(
        rename = "isRecurring",
        alias = "IsRecurring",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_recurring: Option<bool>,
    /// The amount of non-overtime work scheduled for a task.
    #[serde(
        rename = "regularWork",
        alias = "RegularWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub regular_work: Option<String>,
    /// The remaining projected cost of completing a task.
    #[serde(
        rename = "remainingCost",
        alias = "RemainingCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_cost: Option<f32>,
    /// The amount of time required to complete the unfinished portion of a task.
    #[serde(
        rename = "remainingDuration",
        alias = "RemainingDuration",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_duration: Option<String>,
    /// The remaining overtime cost projected to finish a task.
    #[serde(
        rename = "remainingOvertimeCost",
        alias = "RemainingOvertimeCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_overtime_cost: Option<f32>,
    /// The remaining overtime work scheduled to finish a task.
    #[serde(
        rename = "remainingOvertimeWork",
        alias = "RemainingOvertimeWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_overtime_work: Option<String>,
    /// The remaining work scheduled to complete a task.
    #[serde(
        rename = "remainingWork",
        alias = "RemainingWork",
        skip_serializing_if = "Option::is_none"
    )]
    pub remaining_work: Option<String>,
    /// The date when a task resumed.
    #[serde(
        rename = "resume",
        alias = "Resume",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub resume: Option<chrono::NaiveDateTime>,
    /// Determines whether a task can be resumed.
    #[serde(
        rename = "isResumeValid",
        alias = "IsResumeValid",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_resume_valid: Option<bool>,
    /// The date that represents the end of the actual portion of a task.
    #[serde(
        rename = "stop",
        alias = "Stop",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub stop: Option<chrono::NaiveDateTime>,
    /// Determines whether a task is rolled up.
    #[serde(
        rename = "isRollup",
        alias = "IsRollup",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_rollup: Option<bool>,
    /// Returns the task's start slack.
    #[serde(
        rename = "startSlack",
        alias = "StartSlack",
        skip_serializing_if = "Option::is_none"
    )]
    pub start_slack: Option<i32>,
    /// The variance of the task start date from the baseline start date as minutes.
    #[serde(
        rename = "startVariance",
        alias = "StartVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub start_variance: Option<i32>,
    /// The unique id of task calendar.
    #[serde(
        rename = "calendarUid",
        alias = "CalendarUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub calendar_uid: Option<i32>,
    /// Determines whether a task is manually scheduled.
    #[serde(
        rename = "isManual",
        alias = "IsManual",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_manual: Option<bool>,
    /// Defines manually scheduled start of a task.
    #[serde(
        rename = "manualStart",
        alias = "ManualStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub manual_start: Option<chrono::NaiveDateTime>,
    /// Defines manually scheduled finish of a task.
    #[serde(
        rename = "manualFinish",
        alias = "ManualFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub manual_finish: Option<chrono::NaiveDateTime>,
    /// Defines manually scheduled duration of a task.
    #[serde(
        rename = "manualDuration",
        alias = "ManualDuration",
        skip_serializing_if = "Option::is_none"
    )]
    pub manual_duration: Option<String>,
    /// The amount of a total slack.
    #[serde(
        rename = "totalSlack",
        alias = "TotalSlack",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_slack: Option<i32>,
    /// The type of a task.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<TaskType>,
    /// The work breakdown structure code of a task.
    #[serde(rename = "wbs", alias = "Wbs", skip_serializing_if = "Option::is_none")]
    pub wbs: Option<String>,
    /// The priority of a task from 0 to 1000.
    #[serde(
        rename = "priority",
        alias = "Priority",
        skip_serializing_if = "Option::is_none"
    )]
    pub priority: Option<i32>,
    /// The amount of the scheduled work for a task.
    #[serde(
        rename = "work",
        alias = "Work",
        skip_serializing_if = "Option::is_none"
    )]
    pub work: Option<String>,
    /// The variance of the task work from the baseline task work as minutes.
    #[serde(
        rename = "workVariance",
        alias = "WorkVariance",
        skip_serializing_if = "Option::is_none"
    )]
    pub work_variance: Option<f64>,
    /// Notes' plain text extracted from RTF data.
    #[serde(
        rename = "notesText",
        alias = "NotesText",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes_text: Option<String>,
    /// The text notes in RTF format.
    #[serde(
        rename = "notesRTF",
        alias = "NotesRTF",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes_rtf: Option<String>,
    #[serde(
        rename = "acwp",
        alias = "Acwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub acwp: Option<f64>,
    #[serde(
        rename = "bcws",
        alias = "Bcws",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcws: Option<f64>,
    #[serde(
        rename = "bcwp",
        alias = "Bcwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcwp: Option<f64>,
    /// LevelingDelayFormat
    #[serde(
        rename = "levelingDelayFormat",
        alias = "LevelingDelayFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub leveling_delay_format: Option<TimeUnitType>,
    /// The task Uid numbers for the predecessor tasks on which the task depends before it can be started or finished.
    #[serde(
        rename = "predecessors",
        alias = "Predecessors",
        skip_serializing_if = "Option::is_none"
    )]
    pub predecessors: Option<String>,
    /// The task Uid numbers for the successor tasks to a task.
    #[serde(
        rename = "successors",
        alias = "Successors",
        skip_serializing_if = "Option::is_none"
    )]
    pub successors: Option<String>,
    /// Indicates whether to hide the schedule conflict warning indicator in Microsoft Project.             
    #[serde(
        rename = "ignoreWarnings",
        alias = "IgnoreWarnings",
        skip_serializing_if = "Option::is_none"
    )]
    pub ignore_warnings: Option<bool>,
    /// Determines whether a summary task is expanded or not in GanttChart view.
    #[serde(
        rename = "isExpanded",
        alias = "IsExpanded",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_expanded: Option<bool>,
    /// Specifies whether a task should be displayed on a timeline view.
    #[serde(
        rename = "displayOnTimeline",
        alias = "DisplayOnTimeline",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_on_timeline: Option<bool>,
    /// Determines whether the task should be displayed as a summary task. Reading supported for XML format only.
    #[serde(
        rename = "displayAsSummary",
        alias = "DisplayAsSummary",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_as_summary: Option<bool>,
    /// The title or explanatory text for a hyperlink associated with a task.
    #[serde(
        rename = "hyperlink",
        alias = "Hyperlink",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink: Option<String>,
    /// The address for a hyperlink associated with a task.
    #[serde(
        rename = "hyperlinkAddress",
        alias = "HyperlinkAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink_address: Option<String>,
    /// The specific location in a document in a hyperlink associated with a task. String type.
    #[serde(
        rename = "hyperlinkSubAddress",
        alias = "HyperlinkSubAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub hyperlink_sub_address: Option<String>,
    /// Determines whether the % Complete or Physical % Complete field should be used to calculate budgeted cost of work performed (BCWP).
    #[serde(
        rename = "earnedValueMethod",
        alias = "EarnedValueMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub earned_value_method: Option<EarnedValueMethodType>,
    /// Determines whether the current task should be published to Project Server with the rest of the project.
    #[serde(
        rename = "isPublished",
        alias = "IsPublished",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_published: Option<bool>,
    /// The name of the enterprise resource who is to receive status updates for the current task from resources.
    #[serde(
        rename = "statusManager",
        alias = "StatusManager",
        skip_serializing_if = "Option::is_none"
    )]
    pub status_manager: Option<String>,
    /// The start date of a delivery. Reading supported for XML format only.
    #[serde(
        rename = "commitmentStart",
        alias = "CommitmentStart",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub commitment_start: Option<chrono::NaiveDateTime>,
    /// The finish date of a delivery. Reading supported for XML format only.
    #[serde(
        rename = "commitmentFinish",
        alias = "CommitmentFinish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub commitment_finish: Option<chrono::NaiveDateTime>,
    /// Determines whether a task has an associated delivery or a dependency on an associated delivery. Reading supported for XML format only.
    #[serde(
        rename = "commitmentType",
        alias = "CommitmentType",
        skip_serializing_if = "Option::is_none"
    )]
    pub commitment_type: Option<i32>,
    /// Gets or sets the collection of baseline values of the task.
    #[serde(
        rename = "baselines",
        alias = "Baselines",
        skip_serializing_if = "Option::is_none"
    )]
    pub baselines: Option<Vec<TaskBaseline>>,
    /// Task extended attributes.
    #[serde(
        rename = "extendedAttributes",
        alias = "ExtendedAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    pub extended_attributes: Option<Vec<ExtendedAttribute>>,
    /// Task outline codes.
    #[serde(
        rename = "outlineCodes",
        alias = "OutlineCodes",
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_codes: Option<Vec<OutlineCode>>,
    /// Represents the flag which indicates that task has schedule discrepancies.
    #[serde(
        rename = "warning",
        alias = "Warning",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<bool>,
    /// Represents activity id field - a task's unique identifier used by Primavera (only applicable to Primavera projects).
    #[serde(
        rename = "activityId",
        alias = "ActivityId",
        skip_serializing_if = "Option::is_none"
    )]
    pub activity_id: Option<String>,
    /// Contains the external task's Unique identifier when the task is external.
    #[serde(
        rename = "externalUid",
        alias = "ExternalUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub external_uid: Option<i32>,
}

/// Represents baseline values of a task.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskBaseline {
    /// The unique number of a baseline data record.
    #[serde(
        rename = "baselineNumber",
        alias = "BaselineNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub baseline_number: Option<BaselineType>,
    /// The work assigned to a resource when the baseline is saved.
    #[serde(
        rename = "work",
        alias = "Work",
        skip_serializing_if = "Option::is_none"
    )]
    pub work: Option<String>,
    /// The projected cost of a resource when the baseline is saved.
    #[serde(
        rename = "cost",
        alias = "Cost",
        skip_serializing_if = "Option::is_none"
    )]
    pub cost: Option<f32>,
    /// The budget cost of a work scheduled for a resource.
    #[serde(
        rename = "bcws",
        alias = "Bcws",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcws: Option<f64>,
    /// The budgeted cost of a work performed by a resource for a project to-date.
    #[serde(
        rename = "bcwp",
        alias = "Bcwp",
        skip_serializing_if = "Option::is_none"
    )]
    pub bcwp: Option<f64>,
    /// The scheduled start date of the task when the baseline was saved.
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    /// The scheduled finish date of the task when the baseline was saved.
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
    /// The scheduled duration of the task when the baseline was saved.
    #[serde(
        rename = "duration",
        alias = "Duration",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration: Option<String>,
    /// The fixed cost of the task when the baseline was saved.
    #[serde(
        rename = "fixedCost",
        alias = "FixedCost",
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_cost: Option<f64>,
    /// The format for expressing the duration of the task baseline.
    #[serde(
        rename = "durationFormat",
        alias = "DurationFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_format: Option<TimeUnitType>,
    /// Indicates whether the baseline duration of the task was estimated.
    #[serde(
        rename = "estimatedDuration",
        alias = "EstimatedDuration",
        skip_serializing_if = "Option::is_none"
    )]
    pub estimated_duration: Option<bool>,
}

/// TaskCreationRequest model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskCreationRequest {
    /// The name for the new task.
    #[serde(
        rename = "taskName",
        alias = "TaskName",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_name: Option<String>,
    /// Uid for parent task.
    #[serde(
        rename = "parentTaskUid",
        alias = "ParentTaskUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub parent_task_uid: Option<i32>,
    /// Id of task before which new task will be inserted.
    #[serde(
        rename = "beforeTaskId",
        alias = "BeforeTaskId",
        skip_serializing_if = "Option::is_none"
    )]
    pub before_task_id: Option<i32>,
}

/// Represents a single bucket of a task grouping result: the tasks sharing the same group key.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskGroupBucket {
    /// The group key the bucketed tasks share.
    #[serde(rename = "key", alias = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Tasks falling into this bucket.
    #[serde(
        rename = "tasks",
        alias = "Tasks",
        skip_serializing_if = "Option::is_none"
    )]
    pub tasks: Option<Vec<TaskItem>>,
}

/// A task's brief info
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskItem {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    #[serde(rename = "id", alias = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
    /// The duration of a task.
    #[serde(
        rename = "duration",
        alias = "Duration",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration: Option<String>,
    /// Represents activity id field - a task's unique identifier used by Primavera.     (only applicable to Primavera projects)
    #[serde(
        rename = "activityId",
        alias = "ActivityId",
        skip_serializing_if = "Option::is_none"
    )]
    pub activity_id: Option<String>,
}

/// TaskItem response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskItemResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// TaskItem DTO.
    #[serde(
        rename = "taskItem",
        alias = "TaskItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_item: Option<TaskItem>,
}

/// TaskItems model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskItems {
    /// Link to the document.
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "taskItem",
        alias = "TaskItem",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_item: Option<Vec<TaskItem>>,
}

/// TaskItemsResponse model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskItemsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "tasks",
        alias = "Tasks",
        skip_serializing_if = "Option::is_none"
    )]
    pub tasks: Option<TaskItems>,
}

/// TaskLink model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskLink {
    #[serde(
        rename = "link",
        alias = "Link",
        skip_serializing_if = "Option::is_none"
    )]
    pub link: Option<Link>,
    #[serde(
        rename = "index",
        alias = "Index",
        skip_serializing_if = "Option::is_none"
    )]
    pub index: Option<i32>,
    #[serde(
        rename = "predecessorUid",
        alias = "PredecessorUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub predecessor_uid: Option<i32>,
    #[serde(
        rename = "successorUid",
        alias = "SuccessorUid",
        skip_serializing_if = "Option::is_none"
    )]
    pub successor_uid: Option<i32>,
    #[serde(
        rename = "linkType",
        alias = "LinkType",
        skip_serializing_if = "Option::is_none"
    )]
    pub link_type: Option<TaskLinkType>,
    #[serde(rename = "lag", alias = "Lag", skip_serializing_if = "Option::is_none")]
    pub lag: Option<i32>,
    #[serde(
        rename = "lagFormat",
        alias = "LagFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub lag_format: Option<TimeUnitType>,
    /// Gets or sets lag duration, depending on LagFormat.
    #[serde(
        rename = "linkLagTimeSpan",
        alias = "LinkLagTimeSpan",
        skip_serializing_if = "Option::is_none"
    )]
    pub link_lag_time_span: Option<String>,
}

/// TaskItem response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskLinkResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// TaskLink DTO.
    #[serde(
        rename = "taskLink",
        alias = "TaskLink",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_link: Option<TaskLink>,
}

/// Specifies the type of tasks dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskLinkType {
    FinishToFinish,
    FinishToStart,
    StartToFinish,
    StartToStart,
}

impl std::fmt::Display for TaskLinkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            TaskLinkType::FinishToFinish => "FinishToFinish",
            TaskLinkType::FinishToStart => "FinishToStart",
            TaskLinkType::StartToFinish => "StartToFinish",
            TaskLinkType::StartToStart => "StartToStart",
        };
        write!(f, "{}", value)
    }
}

/// TaskLinks response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskLinksResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "taskLinks",
        alias = "TaskLinks",
        skip_serializing_if = "Option::is_none"
    )]
    pub task_links: Option<Vec<TaskLink>>,
}

/// Task response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TaskResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Task DTO.
    #[serde(
        rename = "task",
        alias = "Task",
        skip_serializing_if = "Option::is_none"
    )]
    pub task: Option<Task>,
}

/// Specifies the type of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskType {
    FixedUnits,
    FixedDuration,
    FixedWork,
    Undefined,
}

impl std::fmt::Display for TaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            TaskType::FixedUnits => "FixedUnits",
            TaskType::FixedDuration => "FixedDuration",
            TaskType::FixedWork => "FixedWork",
            TaskType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Item type to change a text style for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextItemType {
    RowColumnTitles,
    CriticalTasks,
    NoncriticalTasks,
    MilestoneTasks,
    InactiveTasks,
    SummaryTasks,
    AssignmentRow,
    TopTimescaleTier,
    BottomTimescaleTier,
    MiddleTimescaleTier,
    Resources,
    OverallocatedResources,
    TaskFilterHighlight,
    BarTextBottom,
    BarTextInside,
    BarTextLeft,
    BarTextRight,
    BarTextTop,
    MarkedTasks,
    ProjectSummary,
    ExternalTasks,
    Allocated,
    ChangedCells,
}

impl std::fmt::Display for TextItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            TextItemType::RowColumnTitles => "RowColumnTitles",
            TextItemType::CriticalTasks => "CriticalTasks",
            TextItemType::NoncriticalTasks => "NoncriticalTasks",
            TextItemType::MilestoneTasks => "MilestoneTasks",
            TextItemType::InactiveTasks => "InactiveTasks",
            TextItemType::SummaryTasks => "SummaryTasks",
            TextItemType::AssignmentRow => "AssignmentRow",
            TextItemType::TopTimescaleTier => "TopTimescaleTier",
            TextItemType::BottomTimescaleTier => "BottomTimescaleTier",
            TextItemType::MiddleTimescaleTier => "MiddleTimescaleTier",
            TextItemType::Resources => "Resources",
            TextItemType::OverallocatedResources => "OverallocatedResources",
            TextItemType::TaskFilterHighlight => "TaskFilterHighlight",
            TextItemType::BarTextBottom => "BarTextBottom",
            TextItemType::BarTextInside => "BarTextInside",
            TextItemType::BarTextLeft => "BarTextLeft",
            TextItemType::BarTextRight => "BarTextRight",
            TextItemType::BarTextTop => "BarTextTop",
            TextItemType::MarkedTasks => "MarkedTasks",
            TextItemType::ProjectSummary => "ProjectSummary",
            TextItemType::ExternalTasks => "ExternalTasks",
            TextItemType::Allocated => "Allocated",
            TextItemType::ChangedCells => "ChangedCells",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the type of a time unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TimeUnitType {
    Minute,
    ElapsedMinute,
    Hour,
    ElapsedHour,
    Day,
    ElapsedDay,
    Week,
    ElapsedWeek,
    Month,
    ElapsedMonth,
    Percent,
    ElapsedPercent,
    Null,
    MinuteEstimated,
    ElapsedMinuteEstimated,
    HourEstimated,
    ElapsedHourEstimated,
    DayEstimated,
    ElapsedDayEstimated,
    WeekEstimated,
    ElapsedWeekEstimated,
    MonthEstimated,
    ElapsedMonthEstimated,
    PercentEstimated,
    ElapsedPercentEstimated,
    Year,
    Undefined,
}

impl std::fmt::Display for TimeUnitType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            TimeUnitType::Minute => "Minute",
            TimeUnitType::ElapsedMinute => "ElapsedMinute",
            TimeUnitType::Hour => "Hour",
            TimeUnitType::ElapsedHour => "ElapsedHour",
            TimeUnitType::Day => "Day",
            TimeUnitType::ElapsedDay => "ElapsedDay",
            TimeUnitType::Week => "Week",
            TimeUnitType::ElapsedWeek => "ElapsedWeek",
            TimeUnitType::Month => "Month",
            TimeUnitType::ElapsedMonth => "ElapsedMonth",
            TimeUnitType::Percent => "Percent",
            TimeUnitType::ElapsedPercent => "ElapsedPercent",
            TimeUnitType::Null => "Null",
            TimeUnitType::MinuteEstimated => "MinuteEstimated",
            TimeUnitType::ElapsedMinuteEstimated => "ElapsedMinuteEstimated",
            TimeUnitType::HourEstimated => "HourEstimated",
            TimeUnitType::ElapsedHourEstimated => "ElapsedHourEstimated",
            TimeUnitType::DayEstimated => "DayEstimated",
            TimeUnitType::ElapsedDayEstimated => "ElapsedDayEstimated",
            TimeUnitType::WeekEstimated => "WeekEstimated",
            TimeUnitType::ElapsedWeekEstimated => "ElapsedWeekEstimated",
            TimeUnitType::MonthEstimated => "MonthEstimated",
            TimeUnitType::ElapsedMonthEstimated => "ElapsedMonthEstimated",
            TimeUnitType::PercentEstimated => "PercentEstimated",
            TimeUnitType::ElapsedPercentEstimated => "ElapsedPercentEstimated",
            TimeUnitType::Year => "Year",
            TimeUnitType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Represents a time phased data.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TimephasedData {
    /// The unique identifier of a timephased data
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
    /// The start date of a timephased data period.
    #[serde(
        rename = "start",
        alias = "Start",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub start: Option<chrono::NaiveDateTime>,
    /// The finish date of a timephased data period.
    #[serde(
        rename = "finish",
        alias = "Finish",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub finish: Option<chrono::NaiveDateTime>,
    /// The time unit of a timephased data period.
    #[serde(
        rename = "unit",
        alias = "Unit",
        skip_serializing_if = "Option::is_none"
    )]
    pub unit: Option<TimeUnitType>,
    /// The value per unit of time for a timephased data period.
    #[serde(
        rename = "value",
        alias = "Value",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<String>,
    /// The type of a timephased data.
    #[serde(
        rename = "timephasedDataType",
        alias = "TimephasedDataType",
        skip_serializing_if = "Option::is_none"
    )]
    pub timephased_data_type: Option<TimephasedDataType>,
}

/// TaskLinks response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TimephasedDataResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "items",
        alias = "Items",
        skip_serializing_if = "Option::is_none"
    )]
    pub items: Option<Vec<TimephasedData>>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TimephasedDataType {
    AssignmentRemainingWork,
    AssignmentActualWork,
    AssignmentActualOvertimeWork,
    AssignmentBaselineWork,
    AssignmentBaselineCost,
    AssignmentActualCost,
    ResourceBaselineWork,
    ResourceBaselineCost,
    TaskBaselineWork,
    TaskBaselineCost,
    TaskPercentComplete,
    AssignmentBaseline1Work,
    AssignmentBaseline1Cost,
    TaskBaseline1Work,
    TaskBaseline1Cost,
    ResourceBaseline1Work,
    ResourceBaseline1Cost,
    AssignmentBaseline2Work,
    AssignmentBaseline2Cost,
    TaskBaseline2Work,
    TaskBaseline2Cost,
    ResourceBaseline2Work,
    ResourceBaseline2Cost,
    AssignmentBaseline3Work,
    AssignmentBaseline3Cost,
    TaskBaseline3Work,
    TaskBaseline3Cost,
    ResourceBaseline3Work,
    ResourceBaseline3Cost,
    AssignmentBaseline4Work,
    AssignmentBaseline4Cost,
    TaskBaseline4Work,
    TaskBaseline4Cost,
    ResourceBaseline4Work,
    ResourceBaseline4Cost,
    AssignmentBaseline5Work,
    AssignmentBaseline5Cost,
    TaskBaseline5Work,
    TaskBaseline5Cost,
    ResourceBaseline5Work,
    ResourceBaseline5Cost,
    AssignmentBaseline6Work,
    AssignmentBaseline6Cost,
    TaskBaseline6Work,
    TaskBaseline6Cost,
    ResourceBaseline6Work,
    ResourceBaseline6Cost,
    AssignmentBaseline7Work,
    AssignmentBaseline7Cost,
    TaskBaseline7Work,
    TaskBaseline7Cost,
    ResourceBaseline7Work,
    ResourceBaseline7Cost,
    AssignmentBaseline8Work,
    AssignmentBaseline8Cost,
    TaskBaseline8Work,
    TaskBaseline8Cost,
    ResourceBaseline8Work,
    ResourceBaseline8Cost,
    AssignmentBaseline9Work,
    AssignmentBaseline9Cost,
    TaskBaseline9Work,
    TaskBaseline9Cost,
    ResourceBaseline9Work,
    ResourceBaseline9Cost,
    AssignmentBaseline10Work,
    AssignmentBaseline10Cost,
    TaskBaseline10Work,
    TaskBaseline10Cost,
    ResourceBaseline10Work,
    ResourceBaseline10Cost,
    PhysicalPercentComplete,
    TaskWork,
    TaskCost,
    ResourceWork,
    ResourceCost,
    AssignmentWork,
    AssignmentCost,
    Undefined,
}

impl std::fmt::Display for TimephasedDataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            TimephasedDataType::AssignmentRemainingWork => "AssignmentRemainingWork",
            TimephasedDataType::AssignmentActualWork => "AssignmentActualWork",
            TimephasedDataType::AssignmentActualOvertimeWork => "AssignmentActualOvertimeWork",
            TimephasedDataType::AssignmentBaselineWork => "AssignmentBaselineWork",
            TimephasedDataType::AssignmentBaselineCost => "AssignmentBaselineCost",
            TimephasedDataType::AssignmentActualCost => "AssignmentActualCost",
            TimephasedDataType::ResourceBaselineWork => "ResourceBaselineWork",
            TimephasedDataType::ResourceBaselineCost => "ResourceBaselineCost",
            TimephasedDataType::TaskBaselineWork => "TaskBaselineWork",
            TimephasedDataType::TaskBaselineCost => "TaskBaselineCost",
            TimephasedDataType::TaskPercentComplete => "TaskPercentComplete",
            TimephasedDataType::AssignmentBaseline1Work => "AssignmentBaseline1Work",
            TimephasedDataType::AssignmentBaseline1Cost => "AssignmentBaseline1Cost",
            TimephasedDataType::TaskBaseline1Work => "TaskBaseline1Work",
            TimephasedDataType::TaskBaseline1Cost => "TaskBaseline1Cost",
            TimephasedDataType::ResourceBaseline1Work => "ResourceBaseline1Work",
            TimephasedDataType::ResourceBaseline1Cost => "ResourceBaseline1Cost",
            TimephasedDataType::AssignmentBaseline2Work => "AssignmentBaseline2Work",
            TimephasedDataType::AssignmentBaseline2Cost => "AssignmentBaseline2Cost",
            TimephasedDataType::TaskBaseline2Work => "TaskBaseline2Work",
            TimephasedDataType::TaskBaseline2Cost => "TaskBaseline2Cost",
            TimephasedDataType::ResourceBaseline2Work => "ResourceBaseline2Work",
            TimephasedDataType::ResourceBaseline2Cost => "ResourceBaseline2Cost",
            TimephasedDataType::AssignmentBaseline3Work => "AssignmentBaseline3Work",
            TimephasedDataType::AssignmentBaseline3Cost => "AssignmentBaseline3Cost",
            TimephasedDataType::TaskBaseline3Work => "TaskBaseline3Work",
            TimephasedDataType::TaskBaseline3Cost => "TaskBaseline3Cost",
            TimephasedDataType::ResourceBaseline3Work => "ResourceBaseline3Work",
            TimephasedDataType::ResourceBaseline3Cost => "ResourceBaseline3Cost",
            TimephasedDataType::AssignmentBaseline4Work => "AssignmentBaseline4Work",
            TimephasedDataType::AssignmentBaseline4Cost => "AssignmentBaseline4Cost",
            TimephasedDataType::TaskBaseline4Work => "TaskBaseline4Work",
            TimephasedDataType::TaskBaseline4Cost => "TaskBaseline4Cost",
            TimephasedDataType::ResourceBaseline4Work => "ResourceBaseline4Work",
            TimephasedDataType::ResourceBaseline4Cost => "ResourceBaseline4Cost",
            TimephasedDataType::AssignmentBaseline5Work => "AssignmentBaseline5Work",
            TimephasedDataType::AssignmentBaseline5Cost => "AssignmentBaseline5Cost",
            TimephasedDataType::TaskBaseline5Work => "TaskBaseline5Work",
            TimephasedDataType::TaskBaseline5Cost => "TaskBaseline5Cost",
            TimephasedDataType::ResourceBaseline5Work => "ResourceBaseline5Work",
            TimephasedDataType::ResourceBaseline5Cost => "ResourceBaseline5Cost",
            TimephasedDataType::AssignmentBaseline6Work => "AssignmentBaseline6Work",
            TimephasedDataType::AssignmentBaseline6Cost => "AssignmentBaseline6Cost",
            TimephasedDataType::TaskBaseline6Work => "TaskBaseline6Work",
            TimephasedDataType::TaskBaseline6Cost => "TaskBaseline6Cost",
            TimephasedDataType::ResourceBaseline6Work => "ResourceBaseline6Work",
            TimephasedDataType::ResourceBaseline6Cost => "ResourceBaseline6Cost",
            TimephasedDataType::AssignmentBaseline7Work => "AssignmentBaseline7Work",
            TimephasedDataType::AssignmentBaseline7Cost => "AssignmentBaseline7Cost",
            TimephasedDataType::TaskBaseline7Work => "TaskBaseline7Work",
            TimephasedDataType::TaskBaseline7Cost => "TaskBaseline7Cost",
            TimephasedDataType::ResourceBaseline7Work => "ResourceBaseline7Work",
            TimephasedDataType::ResourceBaseline7Cost => "ResourceBaseline7Cost",
            TimephasedDataType::AssignmentBaseline8Work => "AssignmentBaseline8Work",
            TimephasedDataType::AssignmentBaseline8Cost => "AssignmentBaseline8Cost",
            TimephasedDataType::TaskBaseline8Work => "TaskBaseline8Work",
            TimephasedDataType::TaskBaseline8Cost => "TaskBaseline8Cost",
            TimephasedDataType::ResourceBaseline8Work => "ResourceBaseline8Work",
            TimephasedDataType::ResourceBaseline8Cost => "ResourceBaseline8Cost",
            TimephasedDataType::AssignmentBaseline9Work => "AssignmentBaseline9Work",
            TimephasedDataType::AssignmentBaseline9Cost => "AssignmentBaseline9Cost",
            TimephasedDataType::TaskBaseline9Work => "TaskBaseline9Work",
            TimephasedDataType::TaskBaseline9Cost => "TaskBaseline9Cost",
            TimephasedDataType::ResourceBaseline9Work => "ResourceBaseline9Work",
            TimephasedDataType::ResourceBaseline9Cost => "ResourceBaseline9Cost",
            TimephasedDataType::AssignmentBaseline10Work => "AssignmentBaseline10Work",
            TimephasedDataType::AssignmentBaseline10Cost => "AssignmentBaseline10Cost",
            TimephasedDataType::TaskBaseline10Work => "TaskBaseline10Work",
            TimephasedDataType::TaskBaseline10Cost => "TaskBaseline10Cost",
            TimephasedDataType::ResourceBaseline10Work => "ResourceBaseline10Work",
            TimephasedDataType::ResourceBaseline10Cost => "ResourceBaseline10Cost",
            TimephasedDataType::PhysicalPercentComplete => "PhysicalPercentComplete",
            TimephasedDataType::TaskWork => "TaskWork",
            TimephasedDataType::TaskCost => "TaskCost",
            TimephasedDataType::ResourceWork => "ResourceWork",
            TimephasedDataType::ResourceCost => "ResourceCost",
            TimephasedDataType::AssignmentWork => "AssignmentWork",
            TimephasedDataType::AssignmentCost => "AssignmentCost",
            TimephasedDataType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// The minimal time period to render when saving project view data to some of SaveFileFormat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Timescale {
    Days,
    ThirdsOfMonths,
    Months,
}

impl std::fmt::Display for Timescale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Timescale::Days => "Days",
            Timescale::ThirdsOfMonths => "ThirdsOfMonths",
            Timescale::Months => "Months",
        };
        write!(f, "{}", value)
    }
}

/// Represents the body of a request that updates a VBA module.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UpdateVbaModuleRequest {
    /// The new source code
    #[serde(
        rename = "sourceCode",
        alias = "SourceCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_code: Option<String>,
}

/// Represents a lookup value of an extended attribute.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Value {
    /// The unique Id of a value across a project.
    #[serde(rename = "id", alias = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// The actual value.
    #[serde(rename = "val", alias = "Val", skip_serializing_if = "Option::is_none")]
    pub val: Option<String>,
    /// The value in case of datetime type
    #[serde(
        rename = "dateTimeValue",
        alias = "DateTimeValue",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub date_time_value: Option<chrono::NaiveDateTime>,
    /// The value in case of duration type
    #[serde(
        rename = "durationValue",
        alias = "DurationValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_value: Option<i32>,
    /// The description of a value.
    #[serde(
        rename = "description",
        alias = "Description",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// The phonetic information about custom field name.
    #[serde(
        rename = "phonetic",
        alias = "Phonetic",
        skip_serializing_if = "Option::is_none"
    )]
    pub phonetic: Option<String>,
}

/// Represents a vba module
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VbaModule {
    /// Gets a collection of  VbaModuleAttributeCollection
    #[serde(
        rename = "attributes",
        alias = "Attributes",
        skip_serializing_if = "Option::is_none"
    )]
    pub attributes: Option<Vec<VbaModuleAttribute>>,
    /// Gets the name of the module.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Gets a source code of the module
    #[serde(
        rename = "sourceCode",
        alias = "SourceCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_code: Option<String>,
    /// Gets the type of the module.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<VbaModuleType>,
}

/// The attribute of the VbaModule object
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VbaModuleAttribute {
    /// Gets key of VBA module attribute.
    #[serde(rename = "key", alias = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Gets value of VBA module attribute.
    #[serde(
        rename = "value",
        alias = "Value",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<String>,
}

/// VbaModule response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VbaModuleResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// VbaModule DTO.
    #[serde(
        rename = "module",
        alias = "Module",
        skip_serializing_if = "Option::is_none"
    )]
    pub module: Option<VbaModule>,
}

/// Specifies the type of a module in a VBA project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VbaModuleType {
    DocumentModule,
    ProceduralModule,
    ClassModule,
    DesignerModule,
}

impl std::fmt::Display for VbaModuleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            VbaModuleType::DocumentModule => "DocumentModule",
            VbaModuleType::ProceduralModule => "ProceduralModule",
            VbaModuleType::ClassModule => "ClassModule",
            VbaModuleType::DesignerModule => "DesignerModule",
        };
        write!(f, "{}", value)
    }
}

/// Represents VbaProject
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VbaProject {
    /// Gets conditional Compilation Arguments
    #[serde(
        rename = "compilationArguments",
        alias = "CompilationArguments",
        skip_serializing_if = "Option::is_none"
    )]
    pub compilation_arguments: Option<String>,
    /// Gets a project Description
    #[serde(
        rename = "description",
        alias = "Description",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// Gets a project Help Context Id
    #[serde(
        rename = "helpContextId",
        alias = "HelpContextId",
        skip_serializing_if = "Option::is_none"
    )]
    pub help_context_id: Option<i32>,
    /// Gets a help file name
    #[serde(
        rename = "helpFile",
        alias = "HelpFile",
        skip_serializing_if = "Option::is_none"
    )]
    pub help_file: Option<String>,
    /// Gets a collection of VbaModuleCollection
    #[serde(
        rename = "modules",
        alias = "Modules",
        skip_serializing_if = "Option::is_none"
    )]
    pub modules: Option<Vec<VbaModule>>,
    /// Gets project name
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Gets a collection of VbaReferenceCollection
    #[serde(
        rename = "references",
        alias = "References",
        skip_serializing_if = "Option::is_none"
    )]
    pub references: Option<Vec<VbaReference>>,
}

/// VbaProject response
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VbaProjectResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        rename = "vbaProject",
        alias = "VbaProject",
        skip_serializing_if = "Option::is_none"
    )]
    pub vba_project: Option<VbaProject>,
}

/// Represents a reference of the VbaProject
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VbaReference {
    /// Gets identifier of the library.
    #[serde(
        rename = "libIdentifier",
        alias = "LibIdentifier",
        skip_serializing_if = "Option::is_none"
    )]
    pub lib_identifier: Option<String>,
    /// Gets name of Vba reference.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}

/// Represents a view in Project
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct View {
    /// Gets or sets a value indicating whether Microsoft Project shows the single view  name in the View or the Other Views drop-down lists in the Ribbon
    #[serde(
        rename = "showInMenu",
        alias = "ShowInMenu",
        skip_serializing_if = "Option::is_none"
    )]
    pub show_in_menu: Option<bool>,
    /// Gets the type of item in the single view, such as tasks or resources. Read-only.
    #[serde(
        rename = "type",
        alias = "Type",
        skip_serializing_if = "Option::is_none"
    )]
    pub type_: Option<ItemType>,
    /// Gets the screen type for the single view. Read-only.
    #[serde(
        rename = "screen",
        alias = "Screen",
        skip_serializing_if = "Option::is_none"
    )]
    pub screen: Option<ViewScreen>,
    /// Gets or sets the name of a view object.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Gets the unique identifier of a view.
    #[serde(rename = "uid", alias = "Uid", skip_serializing_if = "Option::is_none")]
    pub uid: Option<i32>,
}

/// Specifies the screen type for a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ViewScreen {
    Gantt,
    NetworkDiagram,
    RelationshipDiagram,
    TaskForm,
    TaskSheet,
    ResourceForm,
    ResourceSheet,
    ResourceGraph,
    TaskDetailsForm,
    TaskNameForm,
    ResourceNameForm,
    Calendar,
    TaskUsage,
    ResourceUsage,
}

impl std::fmt::Display for ViewScreen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            ViewScreen::Gantt => "Gantt",
            ViewScreen::NetworkDiagram => "NetworkDiagram",
            ViewScreen::RelationshipDiagram => "RelationshipDiagram",
            ViewScreen::TaskForm => "TaskForm",
            ViewScreen::TaskSheet => "TaskSheet",
            ViewScreen::ResourceForm => "ResourceForm",
            ViewScreen::ResourceSheet => "ResourceSheet",
            ViewScreen::ResourceGraph => "ResourceGraph",
            ViewScreen::TaskDetailsForm => "TaskDetailsForm",
            ViewScreen::TaskNameForm => "TaskNameForm",
            ViewScreen::ResourceNameForm => "ResourceNameForm",
            ViewScreen::Calendar => "Calendar",
            ViewScreen::TaskUsage => "TaskUsage",
            ViewScreen::ResourceUsage => "ResourceUsage",
        };
        write!(f, "{}", value)
    }
}

/// Views Response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ViewsResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// Views of the project
    #[serde(
        rename = "views",
        alias = "Views",
        skip_serializing_if = "Option::is_none"
    )]
    pub views: Option<Vec<View>>,
}

/// WbsCodeMask model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WbsCodeMask {
    /// Mask level.
    #[serde(
        rename = "level",
        alias = "Level",
        skip_serializing_if = "Option::is_none"
    )]
    pub level: Option<i32>,
    /// The number of characters of the code string.
    #[serde(
        rename = "length",
        alias = "Length",
        skip_serializing_if = "Option::is_none"
    )]
    pub length: Option<i32>,
    /// Specifies  the type of character of the code string.
    #[serde(
        rename = "sequence",
        alias = "Sequence",
        skip_serializing_if = "Option::is_none"
    )]
    pub sequence: Option<WbsSequence>,
    /// Specifies the separator of the code string. Default value is Period.
    #[serde(
        rename = "separator",
        alias = "Separator",
        skip_serializing_if = "Option::is_none"
    )]
    pub separator: Option<String>,
}

/// WbsDefinition model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WbsDefinition {
    /// Project Code Prefix.
    #[serde(
        rename = "codePrefix",
        alias = "CodePrefix",
        skip_serializing_if = "Option::is_none"
    )]
    pub code_prefix: Option<String>,
    /// Determines whether to generate WBS code for new task.
    #[serde(
        rename = "generateWBSCode",
        alias = "GenerateWBSCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub generate_wbs_code: Option<bool>,
    /// Determines whether to verify uniqueness of new WBS codes.
    #[serde(
        rename = "verifyUniqueness",
        alias = "VerifyUniqueness",
        skip_serializing_if = "Option::is_none"
    )]
    pub verify_uniqueness: Option<bool>,
    /// Collection of WBSCodeMask objects.
    #[serde(
        rename = "codeMaskCollection",
        alias = "CodeMaskCollection",
        skip_serializing_if = "Option::is_none"
    )]
    pub code_mask_collection: Option<Vec<WbsCodeMask>>,
}

/// WBSDefinition response
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WbsDefinitionResponse {
    /// Response status code
    #[serde(
        rename = "code",
        alias = "Code",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<i32>,
    /// Response status
    #[serde(
        rename = "status",
        alias = "Status",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    /// DTO WBSDefintion
    #[serde(
        rename = "wbsDefinition",
        alias = "WbsDefinition",
        skip_serializing_if = "Option::is_none"
    )]
    pub wbs_definition: Option<WbsDefinition>,
}

/// Specifies sequence for WBSCodeMask
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WbsSequence {
    OrderedNumbers,
    OrderedUppercaseLetters,
    OrderedLowercaseLetters,
    UnorderedCharacters,
}

impl std::fmt::Display for WbsSequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            WbsSequence::OrderedNumbers => "OrderedNumbers",
            WbsSequence::OrderedUppercaseLetters => "OrderedUppercaseLetters",
            WbsSequence::OrderedLowercaseLetters => "OrderedLowercaseLetters",
            WbsSequence::UnorderedCharacters => "UnorderedCharacters",
        };
        write!(f, "{}", value)
    }
}

/// WeekDay model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WeekDay {
    /// Returns or sets the type of a day.
    #[serde(
        rename = "dayType",
        alias = "DayType",
        skip_serializing_if = "Option::is_none"
    )]
    pub day_type: Option<DayType>,
    /// Determines whether the specified date or day type is working.
    #[serde(
        rename = "dayWorking",
        alias = "DayWorking",
        skip_serializing_if = "Option::is_none"
    )]
    pub day_working: Option<bool>,
    /// Returns or sets the beginning of an exception time.
    #[serde(
        rename = "fromDate",
        alias = "FromDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub from_date: Option<chrono::NaiveDateTime>,
    /// Returns or sets the end of an exception time.
    #[serde(
        rename = "toDate",
        alias = "ToDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub to_date: Option<chrono::NaiveDateTime>,
    /// The collection of working times that define the time worked on the weekday.
    #[serde(
        rename = "workingTimes",
        alias = "WorkingTimes",
        skip_serializing_if = "Option::is_none"
    )]
    pub working_times: Option<Vec<WorkingTime>>,
}

/// Represents a weekday of a project in the instance of RecurringInfo class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeekDayType {
    None,
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl std::fmt::Display for WeekDayType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            WeekDayType::None => "None",
            WeekDayType::Sunday => "Sunday",
            WeekDayType::Monday => "Monday",
            WeekDayType::Tuesday => "Tuesday",
            WeekDayType::Wednesday => "Wednesday",
            WeekDayType::Thursday => "Thursday",
            WeekDayType::Friday => "Friday",
            WeekDayType::Saturday => "Saturday",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the contour of a work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkContourType {
    Flat,
    BackLoaded,
    FrontLoaded,
    DoublePeak,
    EarlyPeak,
    LatePeak,
    Bell,
    Turtle,
    Contoured,
    Undefined,
}

impl std::fmt::Display for WorkContourType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            WorkContourType::Flat => "Flat",
            WorkContourType::BackLoaded => "BackLoaded",
            WorkContourType::FrontLoaded => "FrontLoaded",
            WorkContourType::DoublePeak => "DoublePeak",
            WorkContourType::EarlyPeak => "EarlyPeak",
            WorkContourType::LatePeak => "LatePeak",
            WorkContourType::Bell => "Bell",
            WorkContourType::Turtle => "Turtle",
            WorkContourType::Contoured => "Contoured",
            WorkContourType::Undefined => "Undefined",
        };
        write!(f, "{}", value)
    }
}

/// Specifies the type of a workgroup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkGroupType {
    Default,
    None,
    Email,
    Web,
}

impl std::fmt::Display for WorkGroupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            WorkGroupType::Default => "Default",
            WorkGroupType::None => "None",
            WorkGroupType::Email => "Email",
            WorkGroupType::Web => "Web",
        };
        write!(f, "{}", value)
    }
}

/// WorkWeek model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WorkWeek {
    /// Determines the name of a work week.
    #[serde(
        rename = "name",
        alias = "Name",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Returns or sets the beginning of a work week.
    #[serde(
        rename = "fromDate",
        alias = "FromDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub from_date: Option<chrono::NaiveDateTime>,
    /// Returns or sets the end of a work week.
    #[serde(
        rename = "toDate",
        alias = "ToDate",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub to_date: Option<chrono::NaiveDateTime>,
    /// The collection of week days that define the working time of current working week.
    #[serde(
        rename = "weekDays",
        alias = "WeekDays",
        skip_serializing_if = "Option::is_none"
    )]
    pub week_days: Option<Vec<WeekDay>>,
}

/// WorkingTime model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WorkingTime {
    /// Returns or sets the beginning of a working time. Read/write DateTime.
    #[serde(
        rename = "fromTime",
        alias = "FromTime",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub from_time: Option<chrono::NaiveDateTime>,
    /// Returns or sets the end of a working time. Read/write DateTime.
    #[serde(
        rename = "toTime",
        alias = "ToTime",
        skip_serializing_if = "Option::is_none",
        default,
        with = "dates::optional"
    )]
    pub to_time: Option<chrono::NaiveDateTime>,
}

/// Request model for the [`TasksApi::copy_file`](crate::TasksApi::copy_file) operation.
#[derive(Debug, Clone)]
pub struct CopyFileRequest {
    /// Source file path e.g. '/folder/file.ext'
    pub src_path: String,
    /// Destination file path
    pub dest_path: String,
    /// Source storage name
    pub src_storage_name: Option<String>,
    /// Destination storage name
    pub dest_storage_name: Option<String>,
    /// File version ID to copy
    pub version_id: Option<String>,
}

/// Request model for the [`TasksApi::delete_file`](crate::TasksApi::delete_file) operation.
#[derive(Debug, Clone)]
pub struct DeleteFileRequest {
    /// File path e.g. '/folder/file.ext'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
    /// File version ID to delete
    pub version_id: Option<String>,
}

/// Request model for the [`TasksApi::download_file`](crate::TasksApi::download_file) operation.
#[derive(Debug, Clone)]
pub struct DownloadFileRequest {
    /// File path e.g. '/folder/file.ext'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
    /// File version ID to download
    pub version_id: Option<String>,
}

/// Request model for the [`TasksApi::move_file`](crate::TasksApi::move_file) operation.
#[derive(Debug, Clone)]
pub struct MoveFileRequest {
    /// Source file path e.g. '/src.ext'
    pub src_path: String,
    /// Destination file path e.g. '/dest.ext'
    pub dest_path: String,
    /// Source storage name
    pub src_storage_name: Option<String>,
    /// Destination storage name
    pub dest_storage_name: Option<String>,
    /// File version ID to move
    pub version_id: Option<String>,
}

/// Request model for the [`TasksApi::upload_file`](crate::TasksApi::upload_file) operation.
#[derive(Debug, Clone)]
pub struct UploadFileRequest {
    /// Path where to upload including filename and extension e.g. /file.ext or /Folder 1/file.ext             If the content is multipart and path does not contains the file name it tries to get them from filename parameter             from Content-Disposition header.             
    pub path: String,
    /// File to upload
    pub file: Vec<u8>,
    /// Storage name
    pub storage_name: Option<String>,
}

/// Request model for the [`TasksApi::copy_folder`](crate::TasksApi::copy_folder) operation.
#[derive(Debug, Clone)]
pub struct CopyFolderRequest {
    /// Source folder path e.g. '/src'
    pub src_path: String,
    /// Destination folder path e.g. '/dst'
    pub dest_path: String,
    /// Source storage name
    pub src_storage_name: Option<String>,
    /// Destination storage name
    pub dest_storage_name: Option<String>,
}

/// Request model for the [`TasksApi::create_folder`](crate::TasksApi::create_folder) operation.
#[derive(Debug, Clone)]
pub struct CreateFolderRequest {
    /// Folder path to create e.g. 'folder_1/folder_2/'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
}

/// Request model for the [`TasksApi::delete_folder`](crate::TasksApi::delete_folder) operation.
#[derive(Debug, Clone)]
pub struct DeleteFolderRequest {
    /// Folder path e.g. '/folder'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
    /// Enable to delete folders, subfolders and files
    pub recursive: Option<bool>,
}

/// Request model for the [`TasksApi::get_files_list`](crate::TasksApi::get_files_list) operation.
#[derive(Debug, Clone)]
pub struct GetFilesListRequest {
    /// Folder path e.g. '/folder'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
}

/// Request model for the [`TasksApi::move_folder`](crate::TasksApi::move_folder) operation.
#[derive(Debug, Clone)]
pub struct MoveFolderRequest {
    /// Folder path to move e.g. '/folder'
    pub src_path: String,
    /// Destination folder path to move to e.g '/dst'
    pub dest_path: String,
    /// Source storage name
    pub src_storage_name: Option<String>,
    /// Destination storage name
    pub dest_storage_name: Option<String>,
}

/// Request model for the [`TasksApi::get_disc_usage`](crate::TasksApi::get_disc_usage) operation.
#[derive(Debug, Clone)]
pub struct GetDiscUsageRequest {
    /// Storage name
    pub storage_name: Option<String>,
}

/// Request model for the [`TasksApi::get_file_versions`](crate::TasksApi::get_file_versions) operation.
#[derive(Debug, Clone)]
pub struct GetFileVersionsRequest {
    /// File path e.g. '/file.ext'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
}

/// Request model for the [`TasksApi::object_exists`](crate::TasksApi::object_exists) operation.
#[derive(Debug, Clone)]
pub struct ObjectExistsRequest {
    /// File or folder path e.g. '/file.ext' or '/folder'
    pub path: String,
    /// Storage name
    pub storage_name: Option<String>,
    /// File version ID
    pub version_id: Option<String>,
}

/// Request model for the [`TasksApi::storage_exists`](crate::TasksApi::storage_exists) operation.
#[derive(Debug, Clone)]
pub struct StorageExistsRequest {
    /// Storage name
    pub storage_name: String,
}

/// Request model for the [`TasksApi::delete_assignment`](crate::TasksApi::delete_assignment) operation.
#[derive(Debug, Clone)]
pub struct DeleteAssignmentRequest {
    /// The name of the file.
    pub name: String,
    /// assignment Uid
    pub assignment_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to. If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::get_assignment`](crate::TasksApi::get_assignment) operation.
#[derive(Debug, Clone)]
pub struct GetAssignmentRequest {
    /// The name of the file.
    pub name: String,
    /// Assignment Uid
    pub assignment_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_assignment_timephased_data`](crate::TasksApi::get_assignment_timephased_data) operation.
#[derive(Debug, Clone)]
pub struct GetAssignmentTimephasedDataRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of assignment to get timephased data for.
    pub assignment_uid: i32,
    /// Type of timephased data to get.
    pub type_: Option<TimephasedDataType>,
    /// Start date.
    pub start_date: Option<chrono::NaiveDateTime>,
    /// End date.
    pub end_date: Option<chrono::NaiveDateTime>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_assignments`](crate::TasksApi::get_assignments) operation.
#[derive(Debug, Clone)]
pub struct GetAssignmentsRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_assignment`](crate::TasksApi::post_assignment) operation.
#[derive(Debug, Clone)]
pub struct PostAssignmentRequest {
    /// The name of the file.
    pub name: String,
    /// The unique id of the task to be assigned.
    pub task_uid: i32,
    /// The unique id of the resource to be assigned.
    pub resource_uid: i32,
    /// The units for the new assignment. If not specified, 'cost' value is used.
    pub units: Option<f64>,
    /// The cost for a new assignment. If not specified, default value is used.
    pub cost: Option<f32>,
    /// The name of the project document to save changes to. If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_assignment`](crate::TasksApi::put_assignment) operation.
#[derive(Debug, Clone)]
pub struct PutAssignmentRequest {
    /// The file name
    pub name: String,
    /// Assignment UID
    pub assignment_uid: i32,
    /// Assignment DTO
    pub assignment: ResourceAssignment,
    /// Project's calculation mode
    pub mode: Option<CalculationMode>,
    /// boolean value
    pub recalculate: Option<bool>,
    /// The document storage
    pub storage: Option<String>,
    /// The document storage
    pub folder: Option<String>,
    /// The filename to save Changes
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::delete_calendar`](crate::TasksApi::delete_calendar) operation.
#[derive(Debug, Clone)]
pub struct DeleteCalendarRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar's Uid
    pub calendar_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::delete_calendar_exception`](crate::TasksApi::delete_calendar_exception) operation.
#[derive(Debug, Clone)]
pub struct DeleteCalendarExceptionRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar Uid
    pub calendar_uid: i32,
    /// Index of the calendar exception. See CalendarException.Index property.
    pub index: i32,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_calendar`](crate::TasksApi::get_calendar) operation.
#[derive(Debug, Clone)]
pub struct GetCalendarRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar's Uid
    pub calendar_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_calendar_exceptions`](crate::TasksApi::get_calendar_exceptions) operation.
#[derive(Debug, Clone)]
pub struct GetCalendarExceptionsRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar's Uid
    pub calendar_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_calendar_work_weeks`](crate::TasksApi::get_calendar_work_weeks) operation.
#[derive(Debug, Clone)]
pub struct GetCalendarWorkWeeksRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar Uid
    pub calendar_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_calendars`](crate::TasksApi::get_calendars) operation.
#[derive(Debug, Clone)]
pub struct GetCalendarsRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_calendar`](crate::TasksApi::post_calendar) operation.
#[derive(Debug, Clone)]
pub struct PostCalendarRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar DTO
    pub calendar: Calendar,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_calendar_exception`](crate::TasksApi::post_calendar_exception) operation.
#[derive(Debug, Clone)]
pub struct PostCalendarExceptionRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar's Uid
    pub calendar_uid: i32,
    /// CalendarException DTO
    pub calendar_exception: CalendarException,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_calendar`](crate::TasksApi::put_calendar) operation.
#[derive(Debug, Clone)]
pub struct PutCalendarRequest {
    /// The name of the file.
    pub name: String,
    /// The Uid of an existing calendar to edit.
    pub calendar_uid: i32,
    /// Modified calendar DTO
    pub calendar: Calendar,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_calendar_exception`](crate::TasksApi::put_calendar_exception) operation.
#[derive(Debug, Clone)]
pub struct PutCalendarExceptionRequest {
    /// The name of the file.
    pub name: String,
    /// Calendar Uid
    pub calendar_uid: i32,
    /// Index of the calendar exception. See CalendarException.Index property.
    pub index: i32,
    /// CalendarException DTO
    pub calendar_exception: CalendarException,
    /// The name of the project document to save changes to. If this parameter              is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_critical_path`](crate::TasksApi::get_critical_path) operation.
#[derive(Debug, Clone)]
pub struct GetCriticalPathRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_page_count`](crate::TasksApi::get_page_count) operation.
#[derive(Debug, Clone)]
pub struct GetPageCountRequest {
    /// The name of the file.
    pub name: String,
    /// PageSize to get page count for.
    pub page_size: Option<PageSize>,
    /// PresentationFormat to get page count for.
    pub presentation_format: Option<PresentationFormat>,
    /// Timescale to get page count for.
    pub timescale: Option<Timescale>,
    /// Start date to get page count for.
    pub start_date: Option<chrono::NaiveDateTime>,
    /// End date to get page count for.
    pub end_date: Option<chrono::NaiveDateTime>,
    /// The document folder
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_project_ids`](crate::TasksApi::get_project_ids) operation.
#[derive(Debug, Clone)]
pub struct GetProjectIdsRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_document`](crate::TasksApi::get_task_document) operation.
#[derive(Debug, Clone)]
pub struct GetTaskDocumentRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_document_with_format`](crate::TasksApi::get_task_document_with_format) operation.
#[derive(Debug, Clone)]
pub struct GetTaskDocumentWithFormatRequest {
    /// The name of the file.
    pub name: String,
    /// The format of the resulting file.
    pub format: ProjectFileFormat,
    /// If parameter is true, HTML resources are included as separate files and returned along with the resulting html file as a zip package.
    pub return_as_zip_archive: Option<bool>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_import_project_from_db`](crate::TasksApi::put_import_project_from_db) operation.
#[derive(Debug, Clone)]
pub struct PutImportProjectFromDbRequest {
    /// The type of source database. The supported values are (Msp, Mpd, Primavera).
    pub database_type: ProjectDatabaseType,
    /// The connection string to the source database.
    pub connection_string: String,
    /// Uid of the project to import.
    pub project_uid: String,
    /// The name of the resulting file.
    pub filename: String,
    /// Format of the resulting file.
    pub format: Option<ProjectFileFormat>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// Schema of Microsoft project database (if applicable)
    pub database_schema: Option<String>,
}

/// Request model for the [`TasksApi::put_import_project_from_file`](crate::TasksApi::put_import_project_from_file) operation.
#[derive(Debug, Clone)]
pub struct PutImportProjectFromFileRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of the project to import.
    pub project_uid: String,
    /// The name of the resulting file.
    pub filename: String,
    /// The type of file to import. The supported values are (PrimaveraSqliteDb, PrimaveraXml).
    pub file_type: Option<ImportedProjectType>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The format of the resulting file.
    pub output_file_format: Option<ProjectFileFormat>,
}

/// Request model for the [`TasksApi::put_import_project_from_project_online`](crate::TasksApi::put_import_project_from_project_online) operation.
#[derive(Debug, Clone)]
pub struct PutImportProjectFromProjectOnlineRequest {
    /// The name of the resulting file.
    pub name: String,
    /// Guid of the project to import.
    pub guid: String,
    /// The URL of PWA (Project Web Access) API of Project Online
    pub site_url: String,
    /// The user name for the sharepoint site.
    pub user_name: Option<String>,
    /// Format of the resulting file.
    pub format: Option<ProjectFileFormat>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// Authorization token (SPOIDCRL) for SharePoint's PWA (Project Web Access). For example, in c# it can be retrieved using SharePointOnlineCredentials class from Microsoft.SharePoint.Client.Runtime assembly
    pub x_project_online_token: Option<String>,
    /// The password for the SharePoint site.
    pub x_sharepoint_password: Option<String>,
}

/// Request model for the [`TasksApi::get_document_properties`](crate::TasksApi::get_document_properties) operation.
#[derive(Debug, Clone)]
pub struct GetDocumentPropertiesRequest {
    /// The document name.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_document_property`](crate::TasksApi::get_document_property) operation.
#[derive(Debug, Clone)]
pub struct GetDocumentPropertyRequest {
    /// The document name.
    pub name: String,
    /// The property name.
    pub property_name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_document_property`](crate::TasksApi::post_document_property) operation.
#[derive(Debug, Clone)]
pub struct PostDocumentPropertyRequest {
    /// The document name.
    pub name: String,
    /// The property name.
    pub property_name: String,
    /// DocumentProperty with new property value.
    pub property: DocumentProperty,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// Name of the project document to save changes to. If this parameter is omitted then the changes will be saved to the source project document.
    pub filename: Option<String>,
}

/// Request model for the [`TasksApi::put_document_property`](crate::TasksApi::put_document_property) operation.
#[derive(Debug, Clone)]
pub struct PutDocumentPropertyRequest {
    /// The document name.
    pub name: String,
    /// The property name.
    pub property_name: String,
    /// DocumentProperty with new property value.
    pub property: DocumentProperty,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// Name of the project document to save changes to. If this parameter is omitted then the changes will be saved to the source project document.
    pub filename: Option<String>,
}

/// Request model for the [`TasksApi::delete_extended_attribute_by_index`](crate::TasksApi::delete_extended_attribute_by_index) operation.
#[derive(Debug, Clone)]
pub struct DeleteExtendedAttributeByIndexRequest {
    /// The name of the file.
    pub name: String,
    /// Index (See ExtendedAttributeItem.Index property) or FieldId of the extended attribute.
    pub index: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_extended_attribute_by_index`](crate::TasksApi::get_extended_attribute_by_index) operation.
#[derive(Debug, Clone)]
pub struct GetExtendedAttributeByIndexRequest {
    /// The name of the file.
    pub name: String,
    /// Index (See ExtendedAttributeItem.Index property) or FieldId of the extended attribute.
    pub index: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_extended_attributes`](crate::TasksApi::get_extended_attributes) operation.
#[derive(Debug, Clone)]
pub struct GetExtendedAttributesRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_extended_attribute`](crate::TasksApi::put_extended_attribute) operation.
#[derive(Debug, Clone)]
pub struct PutExtendedAttributeRequest {
    /// Definition of the extended attribute to add.
    pub extended_attribute: ExtendedAttributeDefinition,
    /// The name of the file.
    pub name: String,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_grouped_resources`](crate::TasksApi::get_grouped_resources) operation.
#[derive(Debug, Clone)]
pub struct GetGroupedResourcesRequest {
    /// The name of the file.
    pub name: String,
    /// Group's Uid
    pub group_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_grouped_tasks`](crate::TasksApi::get_grouped_tasks) operation.
#[derive(Debug, Clone)]
pub struct GetGroupedTasksRequest {
    /// The name of the file.
    pub name: String,
    /// Group's Uid
    pub group_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_resource_group`](crate::TasksApi::get_resource_group) operation.
#[derive(Debug, Clone)]
pub struct GetResourceGroupRequest {
    /// The name of the file.
    pub name: String,
    /// Group's Uid
    pub group_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_resource_groups`](crate::TasksApi::get_resource_groups) operation.
#[derive(Debug, Clone)]
pub struct GetResourceGroupsRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_group`](crate::TasksApi::get_task_group) operation.
#[derive(Debug, Clone)]
pub struct GetTaskGroupRequest {
    /// The name of the file.
    pub name: String,
    /// Group's Uid
    pub group_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_groups`](crate::TasksApi::get_task_groups) operation.
#[derive(Debug, Clone)]
pub struct GetTaskGroupsRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::delete_outline_code_by_index`](crate::TasksApi::delete_outline_code_by_index) operation.
#[derive(Debug, Clone)]
pub struct DeleteOutlineCodeByIndexRequest {
    /// The name of the file.
    pub name: String,
    /// Index of the outline code. See OutlineCodeItem.Index property.
    pub index: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_outline_code_by_index`](crate::TasksApi::get_outline_code_by_index) operation.
#[derive(Debug, Clone)]
pub struct GetOutlineCodeByIndexRequest {
    /// The name of the file.
    pub name: String,
    /// Index of the outline code. See OutlineCodeItem.Index property.
    pub index: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_outline_codes`](crate::TasksApi::get_outline_codes) operation.
#[derive(Debug, Clone)]
pub struct GetOutlineCodesRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::create_new_project`](crate::TasksApi::create_new_project) operation.
#[derive(Debug, Clone)]
pub struct CreateNewProjectRequest {
    /// The name of the file.
    pub name: String,
    /// The URL of PWA (Project Web Access) API of Project Online.
    pub site_url: String,
    /// The user name for the sharepoint site.
    pub user_name: Option<String>,
    /// Dispensable save options for Project Server\\Project Online.
    pub save_options: Option<ProjectServerSaveOptionsDto>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// Authorization token (SPOIDCRL) for SharePoint's PWA (Project Web Access). For example, in c# it can be retrieved using SharePointOnlineCredentials class from Microsoft.SharePoint.Client.Runtime assembly
    pub x_project_online_token: Option<String>,
    /// The password for the SharePoint site.
    pub x_sharepoint_password: Option<String>,
}

/// Request model for the [`TasksApi::get_project_list`](crate::TasksApi::get_project_list) operation.
#[derive(Debug, Clone)]
pub struct GetProjectListRequest {
    /// The URL of PWA (Project Web Access) API of Project Online.
    pub site_url: String,
    /// The user name for the sharepoint site.
    pub user_name: Option<String>,
    /// Authorization token (SPOIDCRL) for SharePoint's PWA (Project Web Access). For example, in c# it can be retrieved using SharePointOnlineCredentials class from Microsoft.SharePoint.Client.Runtime assembly
    pub x_project_online_token: Option<String>,
    /// The password for the SharePoint site.
    pub x_sharepoint_password: Option<String>,
}

/// Request model for the [`TasksApi::update_project`](crate::TasksApi::update_project) operation.
#[derive(Debug, Clone)]
pub struct UpdateProjectRequest {
    /// The name of the file.
    pub name: String,
    /// The URL of PWA (Project Web Access) API of Project Online.
    pub site_url: String,
    /// The user name for the sharepoint site.
    pub user_name: Option<String>,
    /// Dispensable save options for Project Server\\Project Online.
    pub save_options: Option<ProjectServerSaveOptionsDto>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// Authorization token (SPOIDCRL) for SharePoint's PWA (Project Web Access). For example, in c# it can be retrieved using SharePointOnlineCredentials class from Microsoft.SharePoint.Client.Runtime assembly
    pub x_project_online_token: Option<String>,
    /// The password for the SharePoint site.
    pub x_sharepoint_password: Option<String>,
}

/// Request model for the [`TasksApi::put_recalculate_project`](crate::TasksApi::put_recalculate_project) operation.
#[derive(Debug, Clone)]
pub struct PutRecalculateProjectRequest {
    /// The filename
    pub name: String,
    /// Project's calculation mode
    pub mode: Option<CalculationMode>,
    /// If true the validation of recalculation will be performed. What data is validated:     At the moment only basic validation of task and task link date ranges is implemented.     Task's date ranges (e.g. ActualStart - ActualFinish, EarlyStart - EarlyFinish, etc.) as well as Task Links dates will be checked against the date criteria that start date is less or equal than finish date.
    pub validate: Option<bool>,
    /// The filename to save the changes
    pub file_name: Option<String>,
    /// The document storage
    pub storage: Option<String>,
    /// The document folder
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_recalculate_project_resource_fields`](crate::TasksApi::put_recalculate_project_resource_fields) operation.
#[derive(Debug, Clone)]
pub struct PutRecalculateProjectResourceFieldsRequest {
    /// The name of the file
    pub name: String,
    /// The document storage
    pub storage: Option<String>,
    /// The document folder
    pub folder: Option<String>,
    /// The document fileName
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::put_recalculate_project_uncomplete_work_to_start_after`](crate::TasksApi::put_recalculate_project_uncomplete_work_to_start_after) operation.
#[derive(Debug, Clone)]
pub struct PutRecalculateProjectUncompleteWorkToStartAfterRequest {
    /// The file name
    pub name: String,
    /// DateTime (from System lib)
    pub after: chrono::NaiveDateTime,
    /// The document storage
    pub storage: Option<String>,
    /// The document folder
    pub folder: Option<String>,
    /// The filename to save the changes
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::put_recalculate_project_work_as_complete`](crate::TasksApi::put_recalculate_project_work_as_complete) operation.
#[derive(Debug, Clone)]
pub struct PutRecalculateProjectWorkAsCompleteRequest {
    /// The filename
    pub name: String,
    /// DateTime (type from System lib)
    pub complete_through: chrono::NaiveDateTime,
    /// boolean value
    pub set_zero_or_hundred_percent_complete_only: Option<bool>,
    /// The document storage
    pub storage: Option<String>,
    /// The document folder
    pub folder: Option<String>,
    /// The filename to save the changes
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::get_report_pdf`](crate::TasksApi::get_report_pdf) operation.
#[derive(Debug, Clone)]
pub struct GetReportPdfRequest {
    /// The name of the file.
    pub name: String,
    /// A type of the project's graphical report.
    pub type_: ReportType,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::clear_leveling`](crate::TasksApi::clear_leveling) operation.
#[derive(Debug, Clone)]
pub struct ClearLevelingRequest {
    /// The name of the file
    pub name: String,
    /// The array containing task uids              for which leveling delay should be cleared.              If not specified, all leveling delays will be cleared.
    pub task_uids: Option<Vec<i32>>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::level_tasks`](crate::TasksApi::level_tasks) operation.
#[derive(Debug, Clone)]
pub struct LevelTasksRequest {
    /// The name of the file
    pub name: String,
    /// Options which specifies how to level resources.              If not specified, default leveling options will be used.
    pub options: Option<LevelingOptions>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::delete_resource`](crate::TasksApi::delete_resource) operation.
#[derive(Debug, Clone)]
pub struct DeleteResourceRequest {
    /// The name of the file.
    pub name: String,
    /// Resource Uid
    pub resource_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::get_resource`](crate::TasksApi::get_resource) operation.
#[derive(Debug, Clone)]
pub struct GetResourceRequest {
    /// The name of the file.
    pub name: String,
    /// Resource Uid
    pub resource_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_resource_assignments`](crate::TasksApi::get_resource_assignments) operation.
#[derive(Debug, Clone)]
pub struct GetResourceAssignmentsRequest {
    /// The name of the file.
    pub name: String,
    /// Resource Uid
    pub resource_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_resource_timephased_data`](crate::TasksApi::get_resource_timephased_data) operation.
#[derive(Debug, Clone)]
pub struct GetResourceTimephasedDataRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of resource to get timephased data for.
    pub resource_uid: i32,
    /// Type of timephased data to get.
    pub type_: Option<TimephasedDataType>,
    /// Start date.
    pub start_date: Option<chrono::NaiveDateTime>,
    /// End date.
    pub end_date: Option<chrono::NaiveDateTime>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_resources`](crate::TasksApi::get_resources) operation.
#[derive(Debug, Clone)]
pub struct GetResourcesRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_resource`](crate::TasksApi::post_resource) operation.
#[derive(Debug, Clone)]
pub struct PostResourceRequest {
    /// The name of the file.
    pub name: String,
    /// The name of the new resource. The default value is an empty string
    pub resource_name: Option<String>,
    /// The id of the resource to insert the new resource before. The default value is the id of the last resource in a project file.
    pub before_resource_id: Option<i32>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_resource`](crate::TasksApi::put_resource) operation.
#[derive(Debug, Clone)]
pub struct PutResourceRequest {
    /// The file name
    pub name: String,
    /// The Uid of a resource
    pub resource_uid: i32,
    /// The representation of the modified resource
    pub resource: Resource,
    /// The calculation mode of a project
    pub mode: Option<CalculationMode>,
    /// Specifies whether the project's recalculation should be performed
    pub recalculate: Option<bool>,
    /// The document storage
    pub storage: Option<String>,
    /// The document storage
    pub folder: Option<String>,
    /// The filename to save Changes
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::get_risk_analysis_report`](crate::TasksApi::get_risk_analysis_report) operation.
#[derive(Debug, Clone)]
pub struct GetRiskAnalysisReportRequest {
    /// The name of the file.
    pub name: String,
    /// The uid of the task for which this risk will be applied in Monte Carlo simulation.
    pub task_uid: i32,
    /// Gets or sets the probability distribution used in Monte Carlo simulation. The default value is ProbabilityDistributionType.Normal.
    pub distribution_type: Option<ProbabilityDistributionType>,
    /// The percentage of the most likely task duration which can happen in the best possible project scenario. The default value is 75, which means that if the estimated specified task duration is 4 days then the optimistic duration will be 3 days.
    pub optimistic: Option<i32>,
    /// The percentage of the most likely task duration which can happen in the worst possible project scenario. The default value is 125, which means that if the estimated specified task duration is 4 days then the pessimistic duration will be 5 days.
    pub pessimistic: Option<i32>,
    /// Gets or sets the confidence level that correspond to the percentage of the time the actual generated values will be within optimistic and pessimistic estimates. The default value is CL99.
    pub confidence_level: Option<ConfidenceLevel>,
    /// The number of iterations to use in Monte Carlo simulation. The default value is 100.
    pub iterations: Option<i32>,
    /// The document storage.
    pub storage: Option<String>,
    /// The folder storage.
    pub folder: Option<String>,
    /// The resulting report fileName.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::delete_task`](crate::TasksApi::delete_task) operation.
#[derive(Debug, Clone)]
pub struct DeleteTaskRequest {
    /// The name of the file.
    pub name: String,
    /// Task Uid
    pub task_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to.  If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::get_primavera_task_properties`](crate::TasksApi::get_primavera_task_properties) operation.
#[derive(Debug, Clone)]
pub struct GetPrimaveraTaskPropertiesRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of task to get primavera properties for.
    pub task_uid: i32,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_task`](crate::TasksApi::get_task) operation.
#[derive(Debug, Clone)]
pub struct GetTaskRequest {
    /// The name of the file.
    pub name: String,
    /// Task Uid
    pub task_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_assignments`](crate::TasksApi::get_task_assignments) operation.
#[derive(Debug, Clone)]
pub struct GetTaskAssignmentsRequest {
    /// The name of the file.
    pub name: String,
    /// Task Uid
    pub task_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_recurring_info`](crate::TasksApi::get_task_recurring_info) operation.
#[derive(Debug, Clone)]
pub struct GetTaskRecurringInfoRequest {
    /// The name of the file.
    pub name: String,
    /// Task Uid
    pub task_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_task_timephased_data`](crate::TasksApi::get_task_timephased_data) operation.
#[derive(Debug, Clone)]
pub struct GetTaskTimephasedDataRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of task to get timephased data for.
    pub task_uid: i32,
    /// Type of timephased data to get.
    pub type_: Option<TimephasedDataType>,
    /// Start date.
    pub start_date: Option<chrono::NaiveDateTime>,
    /// End date.
    pub end_date: Option<chrono::NaiveDateTime>,
    /// The document folder.
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_tasks`](crate::TasksApi::get_tasks) operation.
#[derive(Debug, Clone)]
pub struct GetTasksRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_task`](crate::TasksApi::post_task) operation.
#[derive(Debug, Clone)]
pub struct PostTaskRequest {
    /// The name of the file.
    pub name: String,
    /// The name of the new task. The default value is an empty string
    pub task_name: Option<String>,
    /// The id of the task to insert the new task before.              The default value is the id of the last task in a project file.
    pub before_task_id: Option<i32>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_task_recurring_info`](crate::TasksApi::post_task_recurring_info) operation.
#[derive(Debug, Clone)]
pub struct PostTaskRecurringInfoRequest {
    /// The name of the file.
    pub name: String,
    /// The Uid of parent task for the created recurring task
    pub parent_task_uid: i32,
    /// Name of the task to create.
    pub task_name: String,
    /// DTO which defines task's recurring info.
    pub recurring_info: RecurringInfo,
    /// Name of the project's calendar to use for recurring task's scheduling.
    pub calendar_name: String,
    /// File name to save changes to.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_tasks`](crate::TasksApi::post_tasks) operation.
#[derive(Debug, Clone)]
pub struct PostTasksRequest {
    /// The name of the file.
    pub name: String,
    /// Requests to create tasks.
    pub requests: Vec<TaskCreationRequest>,
    /// The name of the project document to save changes to.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_move_task`](crate::TasksApi::put_move_task) operation.
#[derive(Debug, Clone)]
pub struct PutMoveTaskRequest {
    /// The name of the file.
    pub name: String,
    /// Unique id of the task to be moved.
    pub task_uid: i32,
    /// Unique id of the new parent task.
    pub parent_task_uid: i32,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_move_task_to_sibling`](crate::TasksApi::put_move_task_to_sibling) operation.
#[derive(Debug, Clone)]
pub struct PutMoveTaskToSiblingRequest {
    /// The name of the file.
    pub name: String,
    /// Task Unique Id.
    pub task_uid: i32,
    /// Unique Id of the task after which the current task will be placed.
    pub before_task_uid: i32,
    /// The name of the project document to save changes to.             If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_task`](crate::TasksApi::put_task) operation.
#[derive(Debug, Clone)]
pub struct PutTaskRequest {
    /// The name of the file.
    pub name: String,
    /// Task UID
    pub task_uid: i32,
    /// TaskDTO
    pub task: Task,
    /// CalculationModeDTO
    pub mode: Option<CalculationMode>,
    /// boolean value
    pub recalculate: Option<bool>,
    /// The document strorage
    pub storage: Option<String>,
    /// The document folder
    pub folder: Option<String>,
    /// The name of the file to save changes
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::put_task_recurring_info`](crate::TasksApi::put_task_recurring_info) operation.
#[derive(Debug, Clone)]
pub struct PutTaskRecurringInfoRequest {
    /// The name of the file.
    pub name: String,
    /// Task Uid.
    pub task_uid: i32,
    /// A modified DTO of task's recurring info.
    pub recurring_info: RecurringInfo,
    /// File name to save changes to.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::delete_task_link`](crate::TasksApi::delete_task_link) operation.
#[derive(Debug, Clone)]
pub struct DeleteTaskLinkRequest {
    /// The name of the file.
    pub name: String,
    /// Index of the task link object. See TaskLink.Index property.
    pub index: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to.  If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::get_task_links`](crate::TasksApi::get_task_links) operation.
#[derive(Debug, Clone)]
pub struct GetTaskLinksRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::post_task_link`](crate::TasksApi::post_task_link) operation.
#[derive(Debug, Clone)]
pub struct PostTaskLinkRequest {
    /// The name of the file.
    pub name: String,
    /// The TaskLink object representation that should be added.
    pub task_link: TaskLink,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to.  If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::put_task_link`](crate::TasksApi::put_task_link) operation.
#[derive(Debug, Clone)]
pub struct PutTaskLinkRequest {
    /// The name of the file.
    pub name: String,
    /// Index of the task link object. See TaskLink.Index property.
    pub index: i32,
    /// The representation of the modified TaskLink object.
    pub task_link: TaskLink,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
    /// The name of the project document to save changes to.  If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
}

/// Request model for the [`TasksApi::clear_vba`](crate::TasksApi::clear_vba) operation.
#[derive(Debug, Clone)]
pub struct ClearVbaRequest {
    /// The name of the file
    pub name: String,
    /// Optional output file name
    pub file_name: Option<String>,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::delete_vba_module`](crate::TasksApi::delete_vba_module) operation.
#[derive(Debug, Clone)]
pub struct DeleteVbaModuleRequest {
    /// The name of the file
    pub name: String,
    /// The module name or index
    pub module: String,
    /// Optional output file name
    pub file_name: Option<String>,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_vba_module`](crate::TasksApi::get_vba_module) operation.
#[derive(Debug, Clone)]
pub struct GetVbaModuleRequest {
    /// The name of the file
    pub name: String,
    /// The module name or index
    pub module: String,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::get_vba_project`](crate::TasksApi::get_vba_project) operation.
#[derive(Debug, Clone)]
pub struct GetVbaProjectRequest {
    /// The name of the file
    pub name: String,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::post_vba_module`](crate::TasksApi::post_vba_module) operation.
#[derive(Debug, Clone)]
pub struct PostVbaModuleRequest {
    /// The name of the file
    pub name: String,
    /// The module creation request
    pub module: CreateVbaModuleRequest,
    /// Optional output file name
    pub file_name: Option<String>,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::put_vba_module`](crate::TasksApi::put_vba_module) operation.
#[derive(Debug, Clone)]
pub struct PutVbaModuleRequest {
    /// The name of the file
    pub name: String,
    /// The module name or index
    pub module: String,
    /// The module update request
    pub update_request: UpdateVbaModuleRequest,
    /// Optional output file name
    pub file_name: Option<String>,
    /// The folder storage
    pub folder: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
}

/// Request model for the [`TasksApi::create_table_text_style`](crate::TasksApi::create_table_text_style) operation.
#[derive(Debug, Clone)]
pub struct CreateTableTextStyleRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of the view.
    pub view_uid: i32,
    /// A DTO of TableTextStyle to create
    pub table_text_style: TableTextStyle,
    /// File name to save changes to.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::delete_table_text_style`](crate::TasksApi::delete_table_text_style) operation.
#[derive(Debug, Clone)]
pub struct DeleteTableTextStyleRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of the view.
    pub view_uid: i32,
    /// Uid of the row.
    pub row_uid: i32,
    /// Specifies exact field of the row
    pub field: Option<Field>,
    /// File name to save changes to.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_all_table_text_styles`](crate::TasksApi::get_all_table_text_styles) operation.
#[derive(Debug, Clone)]
pub struct GetAllTableTextStylesRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of the view.
    pub view_uid: i32,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_table_text_style`](crate::TasksApi::get_table_text_style) operation.
#[derive(Debug, Clone)]
pub struct GetTableTextStyleRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of the view.
    pub view_uid: i32,
    /// Uid of the row.
    pub row_uid: i32,
    /// Specifies exact field of the row
    pub field: Option<Field>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_views`](crate::TasksApi::get_views) operation.
#[derive(Debug, Clone)]
pub struct GetViewsRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::update_table_text_style`](crate::TasksApi::update_table_text_style) operation.
#[derive(Debug, Clone)]
pub struct UpdateTableTextStyleRequest {
    /// The name of the file.
    pub name: String,
    /// Uid of the view.
    pub view_uid: i32,
    /// A DTO of TableTextStyle to update
    pub table_text_style: TableTextStyle,
    /// File name to save changes to.
    pub file_name: Option<String>,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::get_wbs_definition`](crate::TasksApi::get_wbs_definition) operation.
#[derive(Debug, Clone)]
pub struct GetWbsDefinitionRequest {
    /// The name of the file.
    pub name: String,
    /// The document storage.
    pub storage: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Request model for the [`TasksApi::put_renumber_wbs_code`](crate::TasksApi::put_renumber_wbs_code) operation.
#[derive(Debug, Clone)]
pub struct PutRenumberWbsCodeRequest {
    /// The name of the file.
    pub name: String,
    /// Uids of task for WBS codes renumbering. If not specified, WBS codes for all tasks will be renumbered.
    pub task_uids: Vec<i32>,
    /// The document storage.
    pub storage: Option<String>,
    /// The name of the project document to save changes to.              If this parameter is omitted then the changes will be saved to the source project document.
    pub file_name: Option<String>,
    /// The document folder.
    pub folder: Option<String>,
}

/// Lowercase -> canonical JSON field names of all models
/// (used by the request helper for case-insensitive deserialization).
pub(crate) static JSON_FIELD_NAMES: &[(&str, &str)] = &[
    ("accrueat", "accrueAt"),
    ("activedirectoryguid", "activeDirectoryGuid"),
    ("activityid", "activityId"),
    ("activitytype", "activityType"),
    ("actualcost", "actualCost"),
    ("actualduration", "actualDuration"),
    ("actualexpensecost", "actualExpenseCost"),
    ("actualfinish", "actualFinish"),
    ("actuallaborcost", "actualLaborCost"),
    ("actuallaborunits", "actualLaborUnits"),
    ("actualmaterialcost", "actualMaterialCost"),
    ("actualnonlaborcost", "actualNonlaborCost"),
    ("actualnonlaborunits", "actualNonLaborUnits"),
    ("actualovertimecost", "actualOvertimeCost"),
    ("actualovertimework", "actualOvertimeWork"),
    ("actualovertimeworkprotected", "actualOvertimeWorkProtected"),
    ("actualstart", "actualStart"),
    ("actualtotalcost", "actualTotalCost"),
    ("actualwork", "actualWork"),
    ("actualworkprotected", "actualWorkProtected"),
    ("acwp", "acwp"),
    ("affectedtaskuids", "affectedTaskUids"),
    ("alias", "alias"),
    ("alllevelsrequired", "allLevelsRequired"),
    ("appendnewvalues", "appendNewValues"),
    ("ascending", "ascending"),
    ("assignment", "assignment"),
    ("assignmentitem", "assignmentItem"),
    ("assignmentowner", "assignmentOwner"),
    ("assignmentownerguid", "assignmentOwnerGuid"),
    ("assignments", "assignments"),
    ("assnowner", "assnOwner"),
    ("assnownerguid", "assnOwnerGuid"),
    ("attributes", "attributes"),
    ("attributetype", "attributeType"),
    ("autorolldown", "autoRollDown"),
    ("availablefrom", "availableFrom"),
    ("availableto", "availableTo"),
    ("backgroundcolor", "backgroundColor"),
    ("backgroundpattern", "backgroundPattern"),
    ("basecalendar", "baseCalendar"),
    ("baselinenumber", "baselineNumber"),
    ("baselines", "baselines"),
    ("bcwp", "bcwp"),
    ("bcws", "bcws"),
    ("beforetaskid", "beforeTaskId"),
    ("bookingtype", "bookingType"),
    ("buckets", "buckets"),
    ("budgetcost", "budgetCost"),
    ("budgetedexpensecost", "budgetedExpenseCost"),
    ("budgetedlaborcost", "budgetedLaborCost"),
    ("budgetedmaterialcost", "budgetedMaterialCost"),
    ("budgetednonlaborcost", "budgetedNonlaborCost"),
    ("budgetedtotalcost", "budgetedTotalCost"),
    ("budgetwork", "budgetWork"),
    ("calculationtype", "calculationType"),
    ("calendar", "calendar"),
    ("calendarexceptions", "calendarExceptions"),
    ("calendaritem", "calendarItem"),
    ("calendars", "calendars"),
    ("calendaruid", "calendarUid"),
    ("calendarworkweeks", "calendarWorkWeeks"),
    ("canlevel", "canLevel"),
    ("canlevelingsplit", "canLevelingSplit"),
    ("cellcolor", "cellColor"),
    ("cftype", "cfType"),
    ("code", "code"),
    ("codemaskcollection", "codeMaskCollection"),
    ("codeprefix", "codePrefix"),
    ("color", "color"),
    ("commitmentfinish", "commitmentFinish"),
    ("commitmentstart", "commitmentStart"),
    ("commitmenttype", "commitmentType"),
    ("compilationarguments", "compilationArguments"),
    ("confirmed", "confirmed"),
    ("constraintdate", "constraintDate"),
    ("constrainttype", "constraintType"),
    ("contact", "contact"),
    ("cost", "cost"),
    ("costcenter", "costCenter"),
    ("costperuse", "costPerUse"),
    ("costratetabletype", "costRateTableType"),
    ("costvariance", "costVariance"),
    ("createddate", "createdDate"),
    ("creationdate", "creationDate"),
    ("cv", "cv"),
    ("dailyrepetitions", "dailyRepetitions"),
    ("dailyuseworkdays", "dailyUseWorkdays"),
    ("date", "date"),
    ("datetimevalue", "dateTimeValue"),
    ("datevalue", "dateValue"),
    ("days", "days"),
    ("daysofweek", "daysOfWeek"),
    ("daytype", "dayType"),
    ("dayworking", "dayWorking"),
    ("deadline", "deadline"),
    ("default", "default"),
    ("defaultguid", "defaultGuid"),
    ("delay", "delay"),
    ("description", "description"),
    ("displayassummary", "displayAsSummary"),
    ("displayontimeline", "displayOnTimeline"),
    ("duration", "duration"),
    ("durationformat", "durationFormat"),
    ("durationpercentcomplete", "durationPercentComplete"),
    ("durationtext", "durationText"),
    ("durationtype", "durationType"),
    ("durationvalue", "durationValue"),
    ("durationvariance", "durationVariance"),
    ("earlyfinish", "earlyFinish"),
    ("earlystart", "earlyStart"),
    ("earnedvaluemethod", "earnedValueMethod"),
    ("elementtype", "elementType"),
    ("emailaddress", "emailAddress"),
    ("enddate", "endDate"),
    ("enteredbyoccurrences", "enteredByOccurrences"),
    ("enterprise", "enterprise"),
    ("enterpriseoutlinecodealias", "enterpriseOutlineCodeAlias"),
    ("errors", "errors"),
    ("estimatedduration", "estimatedDuration"),
    ("exists", "exists"),
    ("extendedattribute", "extendedAttribute"),
    ("extendedattributes", "extendedAttributes"),
    ("externalid", "externalId"),
    ("externaltaskproject", "externalTaskProject"),
    ("externaluid", "externalUid"),
    ("failedtaskuid", "failedTaskUid"),
    ("field", "field"),
    ("fieldguid", "fieldGuid"),
    ("fieldid", "fieldId"),
    ("fieldname", "fieldName"),
    ("finish", "finish"),
    ("finishdate", "finishDate"),
    ("finishslack", "finishSlack"),
    ("finishtext", "finishText"),
    ("finishvariance", "finishVariance"),
    ("fixedcost", "fixedCost"),
    ("fixedcostaccrual", "fixedCostAccrual"),
    ("fixedmaterial", "fixedMaterial"),
    ("flagvalue", "flagValue"),
    ("font", "font"),
    ("fontcolor", "fontColor"),
    ("fontfamily", "fontFamily"),
    ("formula", "formula"),
    ("freeslack", "freeSlack"),
    ("fromdate", "fromDate"),
    ("fromtime", "fromTime"),
    ("generatewbscode", "generateWBSCode"),
    ("group", "group"),
    ("groupassignments", "groupAssignments"),
    ("groupcriteria", "groupCriteria"),
    ("groupinterval", "groupInterval"),
    ("groupon", "groupOn"),
    ("groups", "groups"),
    ("guid", "guid"),
    ("hasfixedrateunits", "hasFixedRateUnits"),
    ("hasoverallocatedresource", "hasOverallocatedResource"),
    ("helpcontextid", "helpContextId"),
    ("helpfile", "helpFile"),
    ("hidebar", "hideBar"),
    ("href", "href"),
    ("hyperlink", "hyperlink"),
    ("hyperlinkaddress", "hyperlinkAddress"),
    ("hyperlinksubaddress", "hyperlinkSubAddress"),
    ("id", "id"),
    ("ignoreresourcecalendar", "ignoreResourceCalendar"),
    ("ignorewarnings", "ignoreWarnings"),
    ("index", "index"),
    ("initials", "initials"),
    ("innererror", "innerError"),
    ("isactive", "isActive"),
    ("isbasecalendar", "isBaseCalendar"),
    ("isbaselinecalendar", "isBaselineCalendar"),
    ("isbudget", "isBudget"),
    ("ischeckedout", "isCheckedOut"),
    ("iscollapsed", "isCollapsed"),
    ("iscostresource", "isCostResource"),
    ("iscritical", "isCritical"),
    ("iseffortdriven", "isEffortDriven"),
    ("isenterprise", "isEnterprise"),
    ("iserrorvalue", "isErrorValue"),
    ("isestimated", "isEstimated"),
    ("isexpanded", "isExpanded"),
    ("isexternaltask", "isExternalTask"),
    ("isfolder", "isFolder"),
    ("isgeneric", "isGeneric"),
    ("isinactive", "isInactive"),
    ("islatest", "isLatest"),
    ("islevelassignments", "isLevelAssignments"),
    ("ismanual", "isManual"),
    ("ismarked", "isMarked"),
    ("ismilestone", "isMilestone"),
    ("isnull", "isNull"),
    ("isoverallocated", "isOverAllocated"),
    ("ispublished", "isPublished"),
    ("isrecurring", "isRecurring"),
    ("isresumevalid", "isResumeValid"),
    ("isrollup", "isRollup"),
    ("isroot", "isRoot"),
    ("issubproject", "isSubproject"),
    ("issubprojectreadonly", "isSubprojectReadOnly"),
    ("issummary", "isSummary"),
    ("items", "items"),
    ("itemtype", "itemType"),
    ("key", "key"),
    ("lag", "lag"),
    ("lagformat", "lagFormat"),
    ("lastpublisheddate", "lastPublishedDate"),
    ("lastsaveddate", "lastSavedDate"),
    ("latefinish", "lateFinish"),
    ("latestart", "lateStart"),
    ("leafonly", "leafOnly"),
    ("length", "length"),
    ("level", "level"),
    ("levelingdelay", "levelingDelay"),
    ("levelingdelayformat", "levelingDelayFormat"),
    ("levelingorder", "levelingOrder"),
    ("libidentifier", "libIdentifier"),
    ("link", "link"),
    ("linkedfields", "linkedFields"),
    ("linklagtimespan", "linkLagTimeSpan"),
    ("linktype", "linkType"),
    ("list", "list"),
    ("lookupuid", "lookupUid"),
    ("lookupvalueid", "lookupValueId"),
    ("maintainhierarchy", "maintainHierarchy"),
    ("manualduration", "manualDuration"),
    ("manualfinish", "manualFinish"),
    ("manualstart", "manualStart"),
    ("masks", "masks"),
    ("materiallabel", "materialLabel"),
    ("maxmultivalues", "maxMultiValues"),
    ("maxunits", "maxUnits"),
    ("message", "message"),
    ("milestone", "milestone"),
    ("modifieddate", "modifiedDate"),
    ("module", "module"),
    ("modules", "modules"),
    ("month", "month"),
    ("monthday", "monthDay"),
    ("monthitem", "monthItem"),
    ("monthlyday", "monthlyDay"),
    ("monthlyordinalday", "monthlyOrdinalDay"),
    ("monthlyordinalnumber", "monthlyOrdinalNumber"),
    ("monthlyordinalrepetitions", "monthlyOrdinalRepetitions"),
    ("monthlyrepetitions", "monthlyRepetitions"),
    ("monthlyuseordinalday", "monthlyUseOrdinalDay"),
    ("monthposition", "monthPosition"),
    ("name", "name"),
    ("notes", "notes"),
    ("notesrtf", "notesRTF"),
    ("notestext", "notesText"),
    ("ntaccount", "ntAccount"),
    ("numericvalue", "numericValue"),
    ("occurrences", "occurrences"),
    ("onlytablevaluesallowed", "onlyTableValuesAllowed"),
    ("outlinecode", "outlineCode"),
    ("outlinecodes", "outlineCodes"),
    ("outlinelevel", "outlineLevel"),
    ("outlinenumber", "outlineNumber"),
    ("overallocated", "overallocated"),
    ("overtimecost", "overtimeCost"),
    ("overtimerate", "overtimeRate"),
    ("overtimerateformat", "overtimeRateFormat"),
    ("overtimework", "overtimeWork"),
    ("pagecount", "pageCount"),
    ("parenttaskuid", "parentTaskUid"),
    ("parentvalueid", "parentValueId"),
    ("path", "path"),
    ("pattern", "pattern"),
    ("peakunits", "peakUnits"),
    ("percentcomplete", "percentComplete"),
    ("percentcompletetype", "percentCompleteType"),
    ("percentworkcomplete", "percentWorkComplete"),
    ("period", "period"),
    ("phonetic", "phonetic"),
    ("phoneticalias", "phoneticAlias"),
    ("phonetics", "phonetics"),
    ("phoneticsalias", "phoneticsAlias"),
    ("physicalpercentcomplete", "physicalPercentComplete"),
    ("plannedduration", "plannedDuration"),
    ("pollinginterval", "pollingInterval"),
    ("predecessors", "predecessors"),
    ("predecessoruid", "predecessorUid"),
    ("preleveledfinish", "preLeveledFinish"),
    ("preleveledstart", "preLeveledStart"),
    ("primaryconstraintdate", "primaryConstraintDate"),
    ("primaryconstrainttype", "primaryConstraintType"),
    ("primaveraproperties", "primaveraProperties"),
    ("priority", "priority"),
    ("projectguid", "projectGuid"),
    ("projectids", "projectIds"),
    ("projectinfo", "projectInfo"),
    ("projectname", "projectName"),
    ("projects", "projects"),
    ("properties", "properties"),
    ("property", "property"),
    ("ratescale", "rateScale"),
    ("rawactivitytype", "rawActivityType"),
    ("rawcompletepercenttype", "rawCompletePercentType"),
    ("rawdurationtype", "rawDurationType"),
    ("rawstatus", "rawStatus"),
    ("recurrencepattern", "recurrencePattern"),
    ("recurringinfo", "recurringInfo"),
    ("references", "references"),
    ("regularwork", "regularWork"),
    ("rel", "rel"),
    ("remainingcost", "remainingCost"),
    ("remainingduration", "remainingDuration"),
    ("remainingearlyfinish", "remainingEarlyFinish"),
    ("remainingearlystart", "remainingEarlyStart"),
    ("remainingexpensecost", "remainingExpenseCost"),
    ("remaininglaborunits", "remainingLaborUnits"),
    ("remaininglatefinish", "remainingLateFinish"),
    ("remaininglatestart", "remainingLateStart"),
    ("remainingnonlaborunits", "remainingNonLaborUnits"),
    ("remainingovertimecost", "remainingOvertimeCost"),
    ("remainingovertimework", "remainingOvertimeWork"),
    ("remainingwork", "remainingWork"),
    ("requestid", "requestId"),
    ("resource", "resource"),
    ("resourceitem", "resourceItem"),
    ("resources", "resources"),
    ("resourcesubstitutionenabled", "resourceSubstitutionEnabled"),
    ("resourceuid", "resourceUid"),
    ("resourceuids", "resourceUids"),
    ("responsepending", "responsePending"),
    ("restrictvalues", "restrictValues"),
    ("result", "result"),
    ("resume", "resume"),
    ("rolluptype", "rollupType"),
    ("rowuid", "rowUid"),
    ("screen", "screen"),
    ("secondaryconstraintdate", "secondaryConstraintDate"),
    ("secondaryconstrainttype", "secondaryConstraintType"),
    ("secondaryguid", "secondaryGuid"),
    ("secondarypid", "secondaryPid"),
    ("separator", "separator"),
    ("sequence", "sequence"),
    ("sequencenumber", "sequenceNumber"),
    ("showindent", "showIndent"),
    ("showinmenu", "showInMenu"),
    ("showsummary", "showSummary"),
    ("size", "size"),
    ("sourcecode", "sourceCode"),
    ("standardrate", "standardRate"),
    ("standardrateformat", "standardRateFormat"),
    ("start", "start"),
    ("startat", "startAt"),
    ("startdate", "startDate"),
    ("startslack", "startSlack"),
    ("starttext", "startText"),
    ("startvariance", "startVariance"),
    ("status", "status"),
    ("statusmanager", "statusManager"),
    ("stop", "stop"),
    ("style", "style"),
    ("subprojectname", "subprojectName"),
    ("subtasksuids", "subtasksUids"),
    ("successors", "successors"),
    ("successoruid", "successorUid"),
    ("summary", "summary"),
    ("summaryrowscalculationtype", "summaryRowsCalculationType"),
    ("sv", "sv"),
    ("tabletextstyle", "tableTextStyle"),
    ("task", "task"),
    ("taskitem", "taskItem"),
    ("tasklink", "taskLink"),
    ("tasklinks", "taskLinks"),
    ("taskname", "taskName"),
    ("tasks", "tasks"),
    ("taskuid", "taskUid"),
    ("teamassignmentpool", "teamAssignmentPool"),
    ("textvalue", "textValue"),
    ("timeout", "timeout"),
    ("timephaseddata", "timephasedData"),
    ("timephaseddatatype", "timephasedDataType"),
    ("timespan", "timeSpan"),
    ("timeunit", "timeUnit"),
    ("title", "title"),
    ("todate", "toDate"),
    ("totalsize", "totalSize"),
    ("totalslack", "totalSlack"),
    ("totime", "toTime"),
    ("type", "type"),
    ("uid", "uid"),
    ("unit", "unit"),
    ("units", "units"),
    ("unitspercentcomplete", "unitsPercentComplete"),
    ("updateneeded", "updateNeeded"),
    ("uploaded", "uploaded"),
    ("usedsize", "usedSize"),
    ("useenddate", "useEndDate"),
    ("userdef", "userDef"),
    ("vac", "vac"),
    ("val", "val"),
    ("validationerrormessage", "validationErrorMessage"),
    ("validationstate", "validationState"),
    ("value", "value"),
    ("valueguid", "valueGuid"),
    ("valueid", "valueId"),
    ("valuelist", "valueList"),
    ("valuelistsortorder", "valuelistSortOrder"),
    ("values", "values"),
    ("vbaproject", "vbaProject"),
    ("verifyuniqueness", "verifyUniqueness"),
    ("versionid", "versionId"),
    ("views", "views"),
    ("warning", "warning"),
    ("wbs", "wbs"),
    ("wbsdefinition", "wbsDefinition"),
    ("weekdays", "weekDays"),
    ("weeklydays", "weeklyDays"),
    ("weeklyrepetitions", "weeklyRepetitions"),
    ("windowsuseraccount", "windowsUserAccount"),
    ("work", "work"),
    ("workcontour", "workContour"),
    ("workgroup", "workgroup"),
    ("workingtimes", "workingTimes"),
    ("workvariance", "workVariance"),
    ("yearlydate", "yearlyDate"),
    ("yearlyordinalday", "yearlyOrdinalDay"),
    ("yearlyordinalmonth", "yearlyOrdinalMonth"),
    ("yearlyordinalnumber", "yearlyOrdinalNumber"),
    ("yearlyuseordinalday", "yearlyUseOrdinalDay"),
];
