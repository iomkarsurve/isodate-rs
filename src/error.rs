use pyo3::create_exception;
use pyo3::exceptions::PyValueError;

create_exception!(
    isodate_rs,
    ISO8601Error,
    PyValueError,
    "Raised when an ISO 8601 string cannot be parsed."
);
