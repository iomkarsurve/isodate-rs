use pyo3::prelude::*;
use pyo3::types::PyDelta;

use crate::error::ISO8601Error;

// Read ISO duration components in their required order:
//
// Years, Months, Weeks, Days,
// Hours, Minutes, Seconds.

fn scan_duration(input: &str) -> Option<(bool, [&str; 7])> {
    let input = input.strip_suffix('\n').unwrap_or(input);

    let (negative, input) = if let Some(rest) = input.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = input.strip_prefix('+') {
        (false, rest)
    } else {
        (false, input)
    };

    let input = input.strip_prefix('P')?;

    if input.is_empty() {
        return None;
    }

    let bytes = input.as_bytes();

    let mut values = ["0"; 7];

    let mut position = 0;
    let mut next_component = 0;
    let mut in_time = false;

    while position < bytes.len() {
        // T separates date and time components.
        if bytes[position] == b'T' {
            if in_time {
                return None;
            }

            in_time = true;
            next_component = 4;
            position += 1;

            continue;
        }

        let start = position;

        // Read the integer portion.
        while position < bytes.len() && bytes[position].is_ascii_digit() {
            position += 1;
        }

        if position == start {
            return None;
        }

        // Read an optional decimal portion.
        if position < bytes.len() && matches!(bytes[position], b'.' | b',') {
            position += 1;

            let fraction_start = position;

            while position < bytes.len() && bytes[position].is_ascii_digit() {
                position += 1;
            }

            if position == fraction_start {
                return None;
            }
        }

        let end = position;

        // A component must end with a unit designator.
        let unit = *bytes.get(position)?;

        let component = match (in_time, unit) {
            (false, b'Y') => 0,
            (false, b'M') => 1,
            (false, b'W') => 2,
            (false, b'D') => 3,

            (true, b'H') => 4,
            (true, b'M') => 5,
            (true, b'S') => 6,

            _ => return None,
        };

        // Prevent duplicated or incorrectly ordered components.
        if component < next_component {
            return None;
        }

        values[component] = &input[start..end];

        next_component = component + 1;
        position += 1;
    }

    Some((negative, values))
}

// Check whether a calendar component represents zero.

fn is_zero(value: &str) -> bool {
    value.bytes().all(|byte| matches!(byte, b'0' | b'.' | b','))
}

// Convert a duration component into a floating-point value.

fn parse_number(value: &str) -> PyResult<f64> {
    let normalized = value.replace(',', ".");

    normalized
        .parse::<f64>()
        .map_err(|_| ISO8601Error::new_err("Invalid numeric duration component"))
}

// Fast path for ordinary whole-number durations.

fn integer_duration<'py>(
    py: Python<'py>,
    values: &[&str; 7],
    negative: bool,
) -> Option<PyResult<Bound<'py, PyAny>>> {
    let weeks = values[2].parse::<i64>().ok()?;
    let days = values[3].parse::<i64>().ok()?;
    let hours = values[4].parse::<i64>().ok()?;
    let minutes = values[5].parse::<i64>().ok()?;
    let seconds = values[6].parse::<i64>().ok()?;

    // Larger values use Python's normal timedelta constructor
    // to preserve its overflow behaviour.
    if [weeks, days, hours, minutes, seconds]
        .iter()
        .any(|&value| value > 1_000_000)
    {
        return None;
    }

    let mut total_seconds =
        weeks * 604_800 + days * 86_400 + hours * 3_600 + minutes * 60 + seconds;

    if negative {
        total_seconds = -total_seconds;
    }

    let normalized_days = total_seconds.div_euclid(86_400) as i32;

    let normalized_seconds = total_seconds.rem_euclid(86_400) as i32;

    Some(
        PyDelta::new(py, normalized_days, normalized_seconds, 0, false)
            .map(|value| value.into_any()),
    )
}

// Public Python-compatible duration parser.

#[pyfunction]
#[pyo3(signature = (
    datestring,
    as_timedelta_if_possible = true
))]
pub fn parse_duration<'py>(
    py: Python<'py>,
    datestring: &str,
    as_timedelta_if_possible: bool,
) -> PyResult<Bound<'py, PyAny>> {
    let Some((negative, values)) = scan_duration(datestring) else {
        // Support the upstream alternative datetime-based
        // duration formats.
        if let Some(alternative) = datestring.strip_prefix('P') {
            let package = py.import("isodate_rs")?;

            let parsed = package.getattr("parse_datetime")?.call1((alternative,))?;

            let duration_class = package.getattr("Duration")?;

            return duration_class.call1((
                parsed.getattr("day")?,
                parsed.getattr("second")?,
                parsed.getattr("microsecond")?,
                0,
                parsed.getattr("minute")?,
                parsed.getattr("hour")?,
                0,
                parsed.getattr("month")?,
                parsed.getattr("year")?,
            ));
        }

        return Err(ISO8601Error::new_err(format!(
            "Unable to parse duration string {:?}",
            datestring
        )));
    };

    let use_timedelta = as_timedelta_if_possible && is_zero(values[0]) && is_zero(values[1]);

    // Native fast path for integer-based timedelta values.
    if use_timedelta {
        if let Some(result) = integer_duration(py, &values, negative) {
            return result;
        }
    }

    let weeks = parse_number(values[2])?;
    let days = parse_number(values[3])?;
    let hours = parse_number(values[4])?;
    let minutes = parse_number(values[5])?;
    let seconds = parse_number(values[6])?;

    if use_timedelta {
        // Preserve Python timedelta rounding for fractions.
        let timedelta_class = py.get_type::<PyDelta>();

        let result = timedelta_class.call1((days, seconds, 0, 0, minutes, hours, weeks))?;

        if negative {
            return timedelta_class
                .call1((0,))?
                .call_method1("__sub__", (result,));
        }

        return Ok(result);
    }

    // Calendar years and months retain Decimal precision.
    let years = values[0].replace(',', ".");
    let months = values[1].replace(',', ".");

    let duration_class = py.import("isodate_rs")?.getattr("Duration")?;

    let result =
        duration_class.call1((days, seconds, 0, 0, minutes, hours, weeks, months, years))?;

    if negative {
        return duration_class
            .call1((0,))?
            .call_method1("__sub__", (result,));
    }

    Ok(result)
}
