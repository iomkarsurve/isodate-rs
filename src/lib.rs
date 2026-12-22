use pyo3::prelude::*;

mod date;
mod datetime;
mod duration;
mod error;
mod formatting;
mod time;
mod timezone;
mod duration_format;

#[pymodule]
fn isodate_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(date::parse_date, m)?)?;

    m.add_function(wrap_pyfunction!(formatting::date_isoformat, m)?)?;

    m.add_function(wrap_pyfunction!(time::parse_time, m)?)?;

    m.add_function(wrap_pyfunction!(formatting::time_isoformat, m)?)?;

    m.add_function(wrap_pyfunction!(timezone::parse_tzinfo, m)?)?;

    m.add_function(wrap_pyfunction!(timezone::tz_isoformat, m)?)?;

    m.add_function(wrap_pyfunction!(datetime::parse_datetime, m)?)?;

    m.add("ISO8601Error", m.py().get_type::<error::ISO8601Error>())?;

    m.add_function(wrap_pyfunction!(formatting::datetime_isoformat, m)?)?;

    m.add_function(wrap_pyfunction!(formatting::strftime, m)?)?;

    m.add_function(wrap_pyfunction!(duration::parse_duration, m)?)?;

    m.add_function(
    wrap_pyfunction!(
        formatting::duration_isoformat,
        m
    )?
)?;

    Ok(())
}
