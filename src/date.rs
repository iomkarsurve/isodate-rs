use chrono::{Datelike, NaiveDate, TimeDelta};
use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDate, PyString};

use crate::error::ISO8601Error;

enum DateParts {
    Year,
    Calendar(i32, Option<i32>),
    Ordinal(i32),
    Week(i32, i32),
}

/// Read ASCII digits without allocating strings.
fn parse_number(bytes: &[u8]) -> Option<i32> {
    if bytes.is_empty() {
        return None;
    }

    let mut result = 0i32;

    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }

        result = result
            .saturating_mul(10)
            .saturating_add((byte - b'0') as i32);
    }

    Some(result)
}

/// Identify the date format from the portion after the year.
fn parse_date_parts(bytes: &[u8]) -> Option<DateParts> {
    match bytes {
        // YYYY-MM-DD
        [b'-', m1, m2, b'-', d1, d2] => Some(DateParts::Calendar(
            parse_number(&[*m1, *m2])?,
            Some(parse_number(&[*d1, *d2])?),
        )),

        // YYYY-Www-D
        [b'-', b'W', w1, w2, b'-', d] => Some(DateParts::Week(
            parse_number(&[*w1, *w2])?,
            parse_number(&[*d])?,
        )),

        // YYYY-DDD
        [b'-', d1, d2, d3] if *d1 != b'W' => {
            Some(DateParts::Ordinal(parse_number(&[*d1, *d2, *d3])?))
        }

        // YYYYWwwD
        [b'W', w1, w2, d] => Some(DateParts::Week(
            parse_number(&[*w1, *w2])?,
            parse_number(&[*d])?,
        )),

        // YYYY-Www
        [b'-', b'W', w1, w2] => Some(DateParts::Week(parse_number(&[*w1, *w2])?, 1)),

        // YYYYMMDD
        [m1, m2, d1, d2] => Some(DateParts::Calendar(
            parse_number(&[*m1, *m2])?,
            Some(parse_number(&[*d1, *d2])?),
        )),

        // YYYYWww
        [b'W', w1, w2] => Some(DateParts::Week(parse_number(&[*w1, *w2])?, 1)),

        // YYYY-MM
        [b'-', m1, m2] => Some(DateParts::Calendar(parse_number(&[*m1, *m2])?, None)),

        // YYYYDDD
        [d1, d2, d3] => Some(DateParts::Ordinal(parse_number(&[*d1, *d2, *d3])?)),

        // YYYYMM
        [m1, m2] => Some(DateParts::Calendar(parse_number(&[*m1, *m2])?, None)),

        // YYYY
        [] => Some(DateParts::Year),

        _ => None,
    }
}

/// Create a Python date object.
fn make_date(py: Python<'_>, year: i32, month: i32, day: i32) -> PyResult<Bound<'_, PyDate>> {
    let month = u8::try_from(month).map_err(|_| PyValueError::new_err("month must be in 1..12"))?;

    let day =
        u8::try_from(day).map_err(|_| PyValueError::new_err("day is out of range for month"))?;

    PyDate::new(py, year, month, day)
}

/// Add days using the same date rollover behavior as isodate.
fn add_days(start: NaiveDate, days: i64) -> PyResult<NaiveDate> {
    let result = start
        .checked_add_signed(TimeDelta::days(days))
        .ok_or_else(|| PyOverflowError::new_err("date value out of range"))?;

    if !(1..=9999).contains(&result.year()) {
        return Err(PyOverflowError::new_err("date value out of range"));
    }

    Ok(result)
}

/// Reproduce the original parser's format exception.
fn format_error(py: Python<'_>, input: &str) -> PyErr {
    let representation = PyString::new(py, input)
        .repr()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|_| format!("{input:?}"));

    ISO8601Error::new_err(format!(
        "Unrecognised ISO 8601 date format: {representation}"
    ))
}

/// Parse an ISO 8601 date into a Python datetime.date object.
#[pyfunction]
#[pyo3(signature = (
    datestring,
    yeardigits=4,
    expanded=false,
    defaultmonth=1,
    defaultday=1
))]
pub fn parse_date<'py>(
    py: Python<'py>,
    datestring: &str,
    yeardigits: usize,
    expanded: bool,
    defaultmonth: i32,
    defaultday: i32,
) -> PyResult<Bound<'py, PyDate>> {
    let bytes = datestring.as_bytes();

    let expanded = expanded || yeardigits != 4;

    // Expanded dates require a leading sign.
    let (sign, body) = if expanded {
        match bytes.split_first() {
            Some((&b'+', rest)) => (1i64, rest),
            Some((&b'-', rest)) => (-1i64, rest),
            _ => return Err(format_error(py, datestring)),
        }
    } else {
        (1i64, bytes)
    };

    if yeardigits < 2 {
        return Err(format_error(py, datestring));
    }

    // Century-only format.
    if body.len() == yeardigits - 2 {
        let century = parse_number(body).ok_or_else(|| format_error(py, datestring))?;

        let year = sign * (century as i64 * 100 + 1);

        let year = i32::try_from(year).map_err(|_| PyValueError::new_err("year out of range"))?;

        return make_date(py, year, defaultmonth, defaultday);
    }

    // Extract the year.
    let year_bytes = body
        .get(..yeardigits)
        .ok_or_else(|| format_error(py, datestring))?;

    let year = parse_number(year_bytes).ok_or_else(|| format_error(py, datestring))?;

    let year = (year as i64 * sign) as i32;

    let remaining = &body[yeardigits..];

    let parts = parse_date_parts(remaining).ok_or_else(|| format_error(py, datestring))?;

    // Construct the appropriate date.
    match parts {
        DateParts::Year => make_date(py, year, defaultmonth, defaultday),

        DateParts::Calendar(month, day) => {
            // Original isodate uses defaultmonth when month is 00.
            let month = if month == 0 { defaultmonth } else { month };

            make_date(py, year, month, day.unwrap_or(defaultday))
        }

        DateParts::Ordinal(ordinal) => {
            if !(1..=9999).contains(&year) {
                return Err(PyValueError::new_err("year out of range"));
            }

            let start = NaiveDate::from_ymd_opt(year, 1, 1)
                .ok_or_else(|| PyValueError::new_err("invalid year"))?;

            let result = add_days(start, ordinal as i64 - 1)?;

            PyDate::new(py, result.year(), result.month() as u8, result.day() as u8)
        }

        DateParts::Week(week, weekday) => {
            if !(1..=9999).contains(&year) {
                return Err(PyValueError::new_err("year out of range"));
            }

            let start = NaiveDate::from_ymd_opt(year, 1, 1)
                .ok_or_else(|| PyValueError::new_err("invalid year"))?;

            let adjustment = if start.iso_week().week() == 1 { 1 } else { 0 };

            let days = (week as i64 - adjustment) * 7 - start.weekday().number_from_monday() as i64
                + weekday as i64;

            let result = add_days(start, days)?;

            PyDate::new(py, result.year(), result.month() as u8, result.day() as u8)
        }
    }
}
