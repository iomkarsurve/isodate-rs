use pyo3::exceptions::{PyAttributeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDelta, PyDeltaAccess, PyString};


struct DurationFields<'py> {
    days: i64,
    seconds: i64,
    microseconds: i64,

    years: Option<Bound<'py, PyAny>>,
    months: Option<Bound<'py, PyAny>>,
}


impl DurationFields<'_> {

    fn total_microseconds(&self) -> i128 {
        (
            self.days as i128 * 86_400
            + self.seconds as i128
        ) * 1_000_000
            + self.microseconds as i128
    }


    fn is_negative(&self) -> PyResult<bool> {
        if let Some(years) = &self.years {
            if years.lt(0)? {
                return Ok(true);
            }
        }

        if let Some(months) = &self.months {
            if months.lt(0)? {
                return Ok(true);
            }
        }

        Ok(self.total_microseconds() < 0)
    }


    fn default_components(&self) -> PyResult<String> {
        let mut result = String::with_capacity(48);

        // Retain Decimal precision for calendar components.
        if let Some(years) = &self.years {
            if years.is_truthy()? {
                result.push_str(
                    years.abs()?.str()?.to_str()?
                );

                result.push('Y');
            }
        }

        if let Some(months) = &self.months {
            if months.is_truthy()? {
                result.push_str(
                    months.abs()?.str()?.to_str()?
                );

                result.push('M');
            }
        }

        // i128 prevents overflow for large timedeltas.
        let total = self.total_microseconds().abs();

        let total_seconds = total / 1_000_000;

        let microseconds = total % 1_000_000;

        let days = total_seconds / 86_400;

        let hours = (total_seconds / 3_600) % 24;

        let minutes = (total_seconds / 60) % 60;

        let seconds = total_seconds % 60;

        if days != 0 {
            result.push_str(&format!("{days}D"));
        }

        if hours != 0
            || minutes != 0
            || seconds != 0
            || microseconds != 0
        {
            result.push('T');

            if hours != 0 {
                result.push_str(&format!("{hours}H"));
            }

            if minutes != 0 {
                result.push_str(&format!("{minutes}M"));
            }

            if seconds != 0 || microseconds != 0 {
                if microseconds == 0 {
                    result.push_str(&format!("{seconds}S"));
                } else {
                    let fraction =
                        format!("{microseconds:06}");

                    result.push_str(&format!(
                        "{seconds}.{}S",
                        fraction.trim_end_matches('0')
                    ));
                }
            }
        }

        if result.is_empty() {
            result.push_str("0D");
        }

        Ok(result)
    }
}


// Extract Python duration data.

fn extract_duration<'py>(
    value: &Bound<'py, PyAny>,
) -> PyResult<Option<DurationFields<'py>>> {

    // Native fast path for datetime.timedelta.
    if let Ok(delta) = value.cast::<PyDelta>() {
        return Ok(Some(DurationFields {
            days: delta.get_days() as i64,
            seconds: delta.get_seconds() as i64,
            microseconds: delta.get_microseconds() as i64,

            years: None,
            months: None,
        }));
    }

    // Compatibility path for calendar durations.
    let duration_class = value
        .py()
        .import("isodate_rs.duration")?
        .getattr("Duration")?;

    if !value.is_instance(&duration_class)? {
        return Ok(None);
    }

    let delta = value
        .getattr("tdelta")?
        .cast_into::<PyDelta>()?;

    Ok(Some(DurationFields {
        days: delta.get_days() as i64,
        seconds: delta.get_seconds() as i64,
        microseconds: delta.get_microseconds() as i64,

        years: Some(value.getattr("years")?),
        months: Some(value.getattr("months")?),
    }))
}


// Format an arbitrary Python numeric value using
// Python's integer-formatting semantics.

fn format_numeric(
    value: &Bound<'_, PyAny>,
    width: usize,
) -> PyResult<String> {

    let pattern = format!("%0{width}d");

    PyString::new(value.py(), &pattern)
        .call_method1("__mod__", (value,))?
        .extract::<String>()
}


// Shared duration formatting engine.

pub(crate) fn format_if_duration(
    value: &Bound<'_, PyAny>,
    format_string: &str,
    yeardigits: usize,
    with_sign: bool,
) -> PyResult<Option<String>> {

    let Some(fields) = extract_duration(value)? else {
        return Ok(None);
    };

    let mut result =
        String::with_capacity(format_string.len() + 48);

    if with_sign && fields.is_negative()? {
        result.push('-');
    }

    // Fast path for the standard duration format.
    if format_string == "P%P" {
        result.push('P');

        result.push_str(&fields.default_components()?);

        return Ok(Some(result));
    }

    let mut chars = format_string.chars();

    while let Some(character) = chars.next() {

        if character != '%' {
            result.push(character);
            continue;
        }

        match chars.next() {

            Some('P') => {
                result.push_str(
                    &fields.default_components()?
                );
            }

            Some('p') => {
                let weeks =
                    fields.days.div_euclid(7).abs();

                result.push_str(&format!("{weeks}W"));
            }

            Some('W') => {
                let weeks = (fields.days / 7).abs();

                result.push_str(&format!("{weeks:02}"));
            }

            Some('d') => {
                result.push_str(
                    &format!("{:02}", fields.days)
                );
            }

            Some('H') => {
                let hours = fields.seconds / 3_600;

                result.push_str(&format!("{hours:02}"));
            }

            Some('M') => {
                let minutes =
                    (fields.seconds / 60) % 60;

                result.push_str(&format!("{minutes:02}"));
            }

            Some('S') => {
                let seconds = fields.seconds % 60;

                result.push_str(&format!("{seconds:02}"));
            }

            Some('f') => {
                result.push_str(
                    &format!("{:06}", fields.microseconds)
                );
            }

            Some('m') => {
                let months = fields
                    .months
                    .as_ref()
                    .ok_or_else(|| {
                        PyAttributeError::new_err(
                            "Object has no months attribute"
                        )
                    })?;

                result.push_str(
                    &format_numeric(months, 2)?
                );
            }

            Some(code @ ('Y' | 'C')) => {

                let years = fields
                    .years
                    .as_ref()
                    .ok_or_else(|| {
                        PyAttributeError::new_err(
                            "Object has no years attribute"
                        )
                    })?;

                if yeardigits != 4 {
                    result.push('+');
                }

                if code == 'Y' {
                    result.push_str(
                        &format_numeric(years, yeardigits)?
                    );
                } else {
                    let width = yeardigits
                        .checked_sub(2)
                        .ok_or_else(|| {
                            PyValueError::new_err(
                                "Invalid century width"
                            )
                        })?;

                    let century = years.call_method1(
                        "__truediv__",
                        (100,)
                    )?;

                    result.push_str(
                        &format_numeric(&century, width)?
                    );
                }
            }

            Some('%') => result.push('%'),

            // Preserve unsupported directives.
            Some(other) => {
                result.push('%');
                result.push(other);
            }

            None => result.push('%'),
        }
    }

    Ok(Some(result))
}