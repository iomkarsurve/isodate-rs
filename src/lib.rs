use pyo3::prelude::*;

mod date;

#[pymodule]
fn isodate_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(date::parse_date, m)?)?;

    Ok(())
}
