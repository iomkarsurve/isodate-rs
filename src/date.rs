use chrono::{Datelike, NaiveDate, Weekday};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDate;

/// Converts ASCII digits directly into an integer.
fn parse_number(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }

    let mut result = 0u32;

    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }

        result = result.checked_mul(10)?;
        result = result.checked_add((byte - b'0') as u32)?;
    }

    Some(result)
}

/// Parses the supported ISO date formats.
fn parse_date_internal(value: &str) -> Option<NaiveDate> {
    let bytes = value.as_bytes();

    if bytes.len() < 4 {
        return None;
    }

    let year = parse_number(&bytes[..4])? as i32;

    if !(1..=9999).contains(&year) {
        return None;
    }

    match &bytes[4..] {
        // YYYY-MM-DD
        [b'-', m1, m2, b'-', d1, d2] => {
            let month = parse_number(&[*m1, *m2])?;
            let day = parse_number(&[*d1, *d2])?;

            NaiveDate::from_ymd_opt(year, month, day)
        }

        // YYYY-DDD
        [b'-', d1, d2, d3] => {
            let ordinal = parse_number(&[*d1, *d2, *d3])?;

            NaiveDate::from_yo_opt(year, ordinal)
        }

        // YYYYMMDD
        [m1, m2, d1, d2] => {
            let month = parse_number(&[*m1, *m2])?;
            let day = parse_number(&[*d1, *d2])?;

            NaiveDate::from_ymd_opt(year, month, day)
        }

        // YYYY-Www-D
        [b'-', b'W', w1, w2, b'-', d] => {
            let week = parse_number(&[*w1, *w2])?;
            let day = parse_number(&[*d])?;

            let weekday = match day {
                1 => Weekday::Mon,
                2 => Weekday::Tue,
                3 => Weekday::Wed,
                4 => Weekday::Thu,
                5 => Weekday::Fri,
                6 => Weekday::Sat,
                7 => Weekday::Sun,
                _ => return None,
            };

            NaiveDate::from_isoywd_opt(year, week, weekday)
        }

        _ => None,
    }
}

/// Python-facing date parser.
#[pyfunction]
pub fn parse_date<'py>(py: Python<'py>, datestring: &str) -> PyResult<Bound<'py, PyDate>> {
    let date = parse_date_internal(datestring)
        .ok_or_else(|| PyValueError::new_err(format!("Invalid ISO 8601 date: {datestring}")))?;

    PyDate::new(py, date.year(), date.month() as u8, date.day() as u8)
}
