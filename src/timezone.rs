use pyo3::prelude::*;
use pyo3::types::PyTzInfo;

use crate::error::ISO8601Error;

/// Read two ASCII digits.
pub(crate) fn two_digits(first: u8, second: u8) -> Option<u8> {
    if !first.is_ascii_digit() || !second.is_ascii_digit() {
        return None;
    }

    Some((first - b'0') * 10 + (second - b'0'))
}

/// Parse an ISO timezone designator.
pub(crate) fn parse_timezone<'py>(
    py: Python<'py>,
    value: &str,
) -> PyResult<Option<Bound<'py, PyTzInfo>>> {
    if value.is_empty() {
        return Ok(None);
    }

    if value == "Z" {
        let module = py.import("isodate_rs.tzinfo")?;

        let utc = module.getattr("UTC")?.cast_into::<PyTzInfo>()?;

        return Ok(Some(utc));
    }

    let invalid = || ISO8601Error::new_err(format!("{value} not a valid time zone info"));

    let bytes = value.as_bytes();

    let (sign, remaining) = match bytes.split_first() {
        Some((&b'+', rest)) => (1i32, rest),
        Some((&b'-', rest)) => (-1i32, rest),
        _ => return Err(invalid()),
    };

    let (hours, minutes) = match remaining {
        // +HH
        [h1, h2] => (two_digits(*h1, *h2).ok_or_else(invalid)?, 0),

        // +HHMM
        [h1, h2, m1, m2] => (
            two_digits(*h1, *h2).ok_or_else(invalid)?,
            two_digits(*m1, *m2).ok_or_else(invalid)?,
        ),

        // +HH:MM
        [h1, h2, b':', m1, m2] => (
            two_digits(*h1, *h2).ok_or_else(invalid)?,
            two_digits(*m1, *m2).ok_or_else(invalid)?,
        ),

        _ => return Err(invalid()),
    };

    let module = py.import("isodate_rs.tzinfo")?;

    let timezone = module
        .getattr("FixedOffset")?
        .call1((sign * hours as i32, sign * minutes as i32, value))?
        .cast_into::<PyTzInfo>()?;

    Ok(Some(timezone))
}

/// Convert a Python timedelta into seconds and microseconds.
fn timedelta_parts(value: &Bound<'_, PyAny>) -> PyResult<(i64, i64)> {
    let days = value.getattr("days")?.extract::<i64>()?;

    let seconds = value.getattr("seconds")?.extract::<i64>()?;

    let microseconds = value.getattr("microseconds")?.extract::<i64>()?;

    Ok((days * 86_400 + seconds, microseconds))
}

/// Format the timezone offset of a time or datetime.
#[pyfunction]
#[pyo3(signature = (dt, format="%Z"))]
pub fn tz_isoformat(dt: &Bound<'_, PyAny>, format: &str) -> PyResult<String> {
    let tz = dt.getattr("tzinfo")?;

    if tz.is_none() {
        return Ok(String::new());
    }

    let offset = tz.call_method1("utcoffset", (dt,))?;

    if offset.is_none() {
        return Ok(String::new());
    }

    let (seconds, microseconds) = timedelta_parts(&offset)?;

    // Original isodate represents zero offset as Z
    // when both UTC offset and DST are zero.
    if seconds == 0 && microseconds == 0 {
        let dst = tz.call_method1("dst", (dt,))?;

        if !dst.is_none() && timedelta_parts(&dst)? == (0, 0) {
            return Ok("Z".to_string());
        }
    }

    let sign = if seconds < 0 { "-" } else { "+" };

    let seconds = seconds.abs();

    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;

    if hours > 99 {
        return Err(pyo3::exceptions::PyOverflowError::new_err(
            "can not handle differences > 99 hours",
        ));
    }

    match format {
        "%h" => Ok(format!("{sign}{hours:02}")),

        "%z" => Ok(format!("{sign}{hours:02}{minutes:02}")),

        "%Z" => Ok(format!("{sign}{hours:02}:{minutes:02}")),

        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unknown format string \"{format}\""
        ))),
    }
}
/// Public ISO 8601 timezone parser.
#[pyfunction]
pub fn parse_tzinfo<'py>(
    py: Python<'py>,
    tzstring: &str,
) -> PyResult<Option<Bound<'py, PyTzInfo>>> {
    let bytes = tzstring.as_bytes();

    // UTC designator.
    if bytes.first() == Some(&b'Z') {
        return parse_timezone(py, "Z");
    }

    // Match the upstream parser's optional timezone prefix.
    if !matches!(bytes.first(), Some(b'+') | Some(b'-')) {
        return Ok(None);
    }

    // A signed timezone requires two hour digits.
    if bytes.len() < 3 || two_digits(bytes[1], bytes[2]).is_none() {
        return Ok(None);
    }

    let length = if bytes.len() >= 6 && bytes[3] == b':' && two_digits(bytes[4], bytes[5]).is_some()
    {
        // +HH:MM
        6
    } else if bytes.len() >= 5 && two_digits(bytes[3], bytes[4]).is_some() {
        // +HHMM
        5
    } else {
        // +HH
        3
    };

    parse_timezone(py, &tzstring[..length])
}
