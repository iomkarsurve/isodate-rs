use pyo3::prelude::*;
use pyo3::types::{PyString, PyTime};

use crate::error::ISO8601Error;
use crate::timezone::{parse_timezone, two_digits};

/// Scale a decimal fraction using integer arithmetic.
///
/// Returns the integer result and whether half-even
/// rounding would increase it by one.
fn scale_fraction(digits: &[u8], scale: u64) -> Option<(u64, bool)> {
    if digits.is_empty() {
        return None;
    }

    let mut result = 0u64;
    let mut remainder = 0u64;
    let mut sticky = false;

    for &digit in digits.iter().rev() {
        if !digit.is_ascii_digit() {
            return None;
        }

        sticky |= remainder != 0;

        let value = (digit - b'0') as u64 * scale + result;

        result = value / 10;
        remainder = value % 10;
    }

    let round_up = remainder > 5 || (remainder == 5 && (sticky || result % 2 == 1));

    Some((result, round_up))
}

/// Construct the original-style time format exception.
fn time_format_error(py: Python<'_>, input: &str) -> PyErr {
    let representation = PyString::new(py, input)
        .repr()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|_| format!("{input:?}"));

    ISO8601Error::new_err(format!(
        "Unrecognised ISO 8601 time format: \
        {representation}"
    ))
}

/// Parse an ISO 8601 time string.
#[pyfunction]
pub fn parse_time<'py>(py: Python<'py>, timestring: &str) -> PyResult<Bound<'py, PyTime>> {
    let invalid = || time_format_error(py, timestring);

    // Remove the optional T designator.
    let input = timestring.strip_prefix('T').unwrap_or(timestring);

    // Separate the time and timezone portions.
    let (time_part, timezone_part) = match input.find(['Z', '+', '-']) {
        Some(index) => input.split_at(index),
        None => (input, ""),
    };

    // Separate fractional digits.
    let (main, fraction) = match time_part.find(['.', ',']) {
        Some(index) => (
            &time_part[..index],
            Some(&time_part.as_bytes()[index + 1..]),
        ),

        None => (time_part, None),
    };

    // Precision:
    // 1 = hours
    // 2 = minutes
    // 3 = seconds
    let (hour, mut minute, mut second, precision) = match main.as_bytes() {
        // HH:MM:SS
        [h1, h2, b':', m1, m2, b':', s1, s2] => (
            two_digits(*h1, *h2).ok_or_else(invalid)?,
            two_digits(*m1, *m2).ok_or_else(invalid)?,
            two_digits(*s1, *s2).ok_or_else(invalid)?,
            3,
        ),

        // HHMMSS
        [h1, h2, m1, m2, s1, s2] => (
            two_digits(*h1, *h2).ok_or_else(invalid)?,
            two_digits(*m1, *m2).ok_or_else(invalid)?,
            two_digits(*s1, *s2).ok_or_else(invalid)?,
            3,
        ),

        // HH:MM
        [h1, h2, b':', m1, m2] => (
            two_digits(*h1, *h2).ok_or_else(invalid)?,
            two_digits(*m1, *m2).ok_or_else(invalid)?,
            0,
            2,
        ),

        // HHMM
        [h1, h2, m1, m2] => (
            two_digits(*h1, *h2).ok_or_else(invalid)?,
            two_digits(*m1, *m2).ok_or_else(invalid)?,
            0,
            2,
        ),

        // HH
        [h1, h2] => (two_digits(*h1, *h2).ok_or_else(invalid)?, 0, 0, 1),

        _ => return Err(invalid()),
    };

    let mut microsecond = 0u32;

    if let Some(fraction) = fraction {
        let scale = match precision {
            1 => 3_600_000_000u64,
            2 => 60_000_000u64,
            _ => 1_000_000u64,
        };

        let (total, round_up) = scale_fraction(fraction, scale).ok_or_else(invalid)?;

        match precision {
            1 => {
                minute = (total / 60_000_000) as u8;

                second = ((total / 1_000_000) % 60) as u8;

                microsecond = (total % 1_000_000) as u32;

                if round_up {
                    microsecond += 1;
                }
            }

            2 => {
                second = (total / 1_000_000) as u8;

                microsecond = (total % 1_000_000) as u32;
            }

            _ => {
                microsecond = total as u32;
            }
        }
    }

    let timezone = parse_timezone(py, timezone_part).map_err(|error| {
        if error.is_instance_of::<ISO8601Error>(py) {
            invalid()
        } else {
            error
        }
    })?;

    PyTime::new(py, hour, minute, second, microsecond, timezone.as_ref())
}
