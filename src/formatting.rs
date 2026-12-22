use chrono::{Datelike, NaiveDate};
use pyo3::exceptions::{PyAttributeError, PyNotImplementedError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDate, PyDateAccess};

/// Converts a Python date into an ISO 8601 string.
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
    let date = tdate
        .cast::<PyDate>()
        .map_err(|_| PyAttributeError::new_err("Expected an object with date attributes"))?;

    let year = date.get_year();
    let month = date.get_month();
    let day = date.get_day();

    // Fast path for standard ISO date formatting.
    if format == "%Y-%m-%d" && yeardigits == 4 {
        return Ok(format!("{year:04}-{month:02}-{day:02}"));
    }

    let calendar = NaiveDate::from_ymd_opt(year, month as u32, day as u32)
        .ok_or_else(|| PyValueError::new_err("Invalid date"))?;

    // Additional sign for expanded year formats.
    let sign = if yeardigits == 4 { "" } else { "+" };

    let mut result = String::with_capacity(format.len() + 16);

    let mut chars = format.chars();

    while let Some(character) = chars.next() {
        if character != '%' {
            result.push(character);
            continue;
        }

        match chars.next() {
            Some('Y') => {
                result.push_str(&format!("{sign}{year:0width$}", width = yeardigits));
            }

            Some('C') => {
                let width = yeardigits
                    .checked_sub(2)
                    .ok_or_else(|| PyValueError::new_err("Invalid century width"))?;

                let century = year / 100;

                result.push_str(&format!("{sign}{century:0width$}"));
            }

            Some('m') => {
                result.push_str(&format!("{month:02}"));
            }

            Some('d') => {
                result.push_str(&format!("{day:02}"));
            }

            Some('j') => {
                result.push_str(&format!("{:03}", calendar.ordinal()));
            }

            Some('W') => {
                result.push_str(&format!("{:02}", calendar.iso_week().week()));
            }

            Some('w') => {
                result.push_str(&format!("{}", calendar.weekday().number_from_monday()));
            }

            Some('%') => {
                result.push('%');
            }

            // Implemented later in the time/timezone modules.
            Some('H' | 'M' | 'S' | 'f' | 'h' | 'z' | 'Z') => {
                return Err(PyNotImplementedError::new_err(
                    "Time formatting is not implemented yet",
                ));
            }

            // Preserve unknown formatting directives.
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
/// Convert a Python time object into an ISO time string.
#[pyfunction]
#[pyo3(signature = (
    ttime,
    format="%H:%M:%S%Z"
))]
pub fn time_isoformat(ttime: &Bound<'_, PyAny>, format: &str) -> PyResult<String> {
    use pyo3::types::{PyTime, PyTimeAccess};

    let time = ttime
        .cast::<PyTime>()
        .map_err(|_| PyAttributeError::new_err("Expected an object with time attributes"))?;

    let hour = time.get_hour();
    let minute = time.get_minute();
    let second = time.get_second();
    let microsecond = time.get_microsecond();

    let mut result = String::with_capacity(format.len() + 16);

    let mut chars = format.chars();

    while let Some(character) = chars.next() {
        if character != '%' {
            result.push(character);
            continue;
        }

        match chars.next() {
            Some('H') => {
                result.push_str(&format!("{hour:02}"));
            }

            Some('M') => {
                result.push_str(&format!("{minute:02}"));
            }

            Some('S') => {
                result.push_str(&format!("{second:02}"));
            }

            Some('f') => {
                result.push_str(&format!("{microsecond:06}"));
            }

            Some('z') => {
                result.push_str(&crate::timezone::tz_isoformat(ttime, "%z")?);
            }

            Some('Z') => {
                result.push_str(&crate::timezone::tz_isoformat(ttime, "%Z")?);
            }

            Some('h') => {
                result.push_str(&crate::timezone::tz_isoformat(ttime, "%h")?);
            }

            Some('%') => {
                result.push('%');
            }

            Some('Y' | 'C' | 'm' | 'd' | 'j' | 'W' | 'w') => {
                return Err(PyAttributeError::new_err(
                    "Time object has no date attributes",
                ));
            }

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
