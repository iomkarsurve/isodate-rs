use pyo3::prelude::*;
use pyo3::types::{PyDateAccess, PyDateTime, PyString, PyTimeAccess, PyTzInfo};

use crate::date::parse_date;
use crate::error::ISO8601Error;
use crate::time::parse_time;

/// Construct an exception for an invalid datetime separator.
fn datetime_format_error(py: Python<'_>, input: &str) -> PyErr {
    let representation = PyString::new(py, input)
        .repr()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|_| format!("{input:?}"));

    ISO8601Error::new_err(format!(
        "ISO 8601 time designator 'T' missing. \
        Unable to parse datetime string {representation}"
    ))
}

/// Parse an ISO 8601 datetime string.
#[pyfunction]
pub fn parse_datetime<'py>(
    py: Python<'py>,
    datetimestring: &str,
) -> PyResult<Bound<'py, PyDateTime>> {
    // Split the date and time components.
    let (date_part, time_part) = datetimestring
        .split_once('T')
        .ok_or_else(|| datetime_format_error(py, datetimestring))?;

    // The original parser requires exactly one T.
    if time_part.contains('T') {
        return Err(datetime_format_error(py, datetimestring));
    }

    // Reuse our existing Rust date parser.
    let date = parse_date(py, date_part, 4, false, 1, 1)?;

    // Reuse our existing Rust time parser.
    let time = parse_time(py, time_part)?;

    // Preserve the timezone object.
    let timezone = time.getattr("tzinfo")?;

    let timezone = if timezone.is_none() {
        None
    } else {
        Some(timezone.cast_into::<PyTzInfo>()?)
    };

    // Construct a native Python datetime object.
    PyDateTime::new(
        py,
        date.get_year(),
        date.get_month(),
        date.get_day(),
        time.get_hour(),
        time.get_minute(),
        time.get_second(),
        time.get_microsecond(),
        timezone.as_ref(),
    )
}
