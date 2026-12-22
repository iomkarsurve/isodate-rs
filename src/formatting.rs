use chrono::{Datelike, NaiveDate};
use pyo3::exceptions::{PyAttributeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDate, PyDateAccess, PyDateTime, PyTime, PyTimeAccess};

type DateFields = (i32, u8, u8);
type TimeFields = (u8, u8, u8, u32);

/// Extract date and time components from Python objects.
fn extract_components(value: &Bound<'_, PyAny>) -> (Option<DateFields>, Option<TimeFields>) {
    // datetime must be checked before date.
    if let Ok(datetime) = value.cast::<PyDateTime>() {
        return (
            Some((
                datetime.get_year(),
                datetime.get_month(),
                datetime.get_day(),
            )),
            Some((
                datetime.get_hour(),
                datetime.get_minute(),
                datetime.get_second(),
                datetime.get_microsecond(),
            )),
        );
    }

    if let Ok(date) = value.cast::<PyDate>() {
        return (
            Some((date.get_year(), date.get_month(), date.get_day())),
            None,
        );
    }

    if let Ok(time) = value.cast::<PyTime>() {
        return (
            None,
            Some((
                time.get_hour(),
                time.get_minute(),
                time.get_second(),
                time.get_microsecond(),
            )),
        );
    }

    (None, None)
}

/// Error when a required date field is missing.
fn missing_date() -> PyErr {
    PyAttributeError::new_err("Object has no date attributes")
}

/// Error when a required time field is missing.
fn missing_time() -> PyErr {
    PyAttributeError::new_err("Object has no time attributes")
}

/// General formatting engine shared by date, time and datetime.
fn format_iso(
    value: &Bound<'_, PyAny>,
    format_string: &str,
    yeardigits: usize,
) -> PyResult<String> {
    let (date, time) = extract_components(value);

    // Dispatch duration objects to the duration formatter.
if date.is_none() && time.is_none() {
    if let Some(result) =
        crate::duration_format::format_if_duration(
            value,
            format_string,
            yeardigits,
            false,
        )?
    {
        return Ok(result);
    }
}

    // Preserve the existing optimized date path.
    if format_string == "%Y-%m-%d" && yeardigits == 4 {
        let (year, month, day) = date.ok_or_else(missing_date)?;

        return Ok(format!("{year:04}-{month:02}-{day:02}"));
    }

    // Optimized standard time path.
    if format_string == "%H:%M:%S" {
        let (hour, minute, second, _) = time.ok_or_else(missing_time)?;

        return Ok(format!("{hour:02}:{minute:02}:{second:02}"));
    }

    // Optimized default datetime path.
    if format_string == "%Y-%m-%dT%H:%M:%S%Z" && yeardigits == 4 {
        let (year, month, day) = date.ok_or_else(missing_date)?;

        let (hour, minute, second, _) = time.ok_or_else(missing_time)?;

        let timezone = crate::timezone::tz_isoformat(value, "%Z")?;

        return Ok(format!(
            "{year:04}-{month:02}-{day:02}T\
             {hour:02}:{minute:02}:{second:02}{timezone}"
        ));
    }

    let sign = if yeardigits == 4 { "" } else { "+" };

    let mut result = String::with_capacity(format_string.len() + 24);

    let mut chars = format_string.chars();

    while let Some(character) = chars.next() {
        if character != '%' {
            result.push(character);
            continue;
        }

        match chars.next() {
            Some('Y') => {
                let (year, _, _) = date.ok_or_else(missing_date)?;

                result.push_str(&format!("{sign}{year:0width$}", width = yeardigits));
            }

            Some('C') => {
                let (year, _, _) = date.ok_or_else(missing_date)?;

                let width = yeardigits
                    .checked_sub(2)
                    .ok_or_else(|| PyValueError::new_err("Invalid century width"))?;

                let century = year / 100;

                result.push_str(&format!("{sign}{century:0width$}"));
            }

            Some('m') => {
                let (_, month, _) = date.ok_or_else(missing_date)?;

                result.push_str(&format!("{month:02}"));
            }

            Some('d') => {
                let (_, _, day) = date.ok_or_else(missing_date)?;

                result.push_str(&format!("{day:02}"));
            }

            Some(code @ ('j' | 'W' | 'w')) => {
                let (year, month, day) = date.ok_or_else(missing_date)?;

                let calendar = NaiveDate::from_ymd_opt(year, month as u32, day as u32)
                    .ok_or_else(|| PyValueError::new_err("Invalid calendar date"))?;

                match code {
                    'j' => result.push_str(&format!("{:03}", calendar.ordinal())),

                    'W' => result.push_str(&format!("{:02}", calendar.iso_week().week())),

                    'w' => result.push_str(&format!("{}", calendar.weekday().number_from_monday())),

                    _ => {}
                }
            }

            Some('H') => {
                let (hour, _, _, _) = time.ok_or_else(missing_time)?;

                result.push_str(&format!("{hour:02}"));
            }

            Some('M') => {
                let (_, minute, _, _) = time.ok_or_else(missing_time)?;

                result.push_str(&format!("{minute:02}"));
            }

            Some('S') => {
                let (_, _, second, _) = time.ok_or_else(missing_time)?;

                result.push_str(&format!("{second:02}"));
            }

            Some('f') => {
                let (_, _, _, microsecond) = time.ok_or_else(missing_time)?;

                result.push_str(&format!("{microsecond:06}"));
            }

            Some('z') => {
                result.push_str(&crate::timezone::tz_isoformat(value, "%z")?);
            }

            Some('Z') => {
                result.push_str(&crate::timezone::tz_isoformat(value, "%Z")?);
            }

            Some('h') => {
                result.push_str(&crate::timezone::tz_isoformat(value, "%h")?);
            }

            Some('%') => {
                result.push('%');
            }

            // Preserve unknown directives.
            Some(other) => {
                result.push('%');
                result.push(other);
            }

            None => {
                result.push('%');
            }
        }
    }

    Ok(result)
}

/// Format a date.
#[pyfunction]
#[pyo3(signature = (
    tdate,
    format="%Y-%m-%d",
    yeardigits=4
))]
pub fn date_isoformat(
    tdate: &Bound<'_, PyAny>,
    format: &str,
    yeardigits: usize,
) -> PyResult<String> {
    format_iso(tdate, format, yeardigits)
}

/// Format a time.
#[pyfunction]
#[pyo3(signature = (
    ttime,
    format="%H:%M:%S%Z"
))]
pub fn time_isoformat(ttime: &Bound<'_, PyAny>, format: &str) -> PyResult<String> {
    format_iso(ttime, format, 4)
}

/// Format a datetime.
#[pyfunction]
#[pyo3(signature = (
    tdt,
    format="%Y-%m-%dT%H:%M:%S%Z"
))]
pub fn datetime_isoformat(tdt: &Bound<'_, PyAny>, format: &str) -> PyResult<String> {
    format_iso(tdt, format, 4)
}

/// General ISO formatting function.
///
/// Duration support will be added in a later phase.
#[pyfunction]
#[pyo3(signature = (
    tdt,
    format,
    yeardigits=4
))]
pub fn strftime(tdt: &Bound<'_, PyAny>, format: &str, yeardigits: usize) -> PyResult<String> {
    format_iso(tdt, format, yeardigits)
}


/// Format a duration as an ISO 8601 string.

#[pyfunction]
#[pyo3(signature = (
    tduration,
    format="P%P"
))]
pub fn duration_isoformat(
    tduration: &Bound<'_, PyAny>,
    format: &str,
) -> PyResult<String> {

    if let Some(result) =
        crate::duration_format::format_if_duration(
            tduration,
            format,
            4,
            true,
        )?
    {
        return Ok(result);
    }

    format_iso(tduration, format, 4)
}