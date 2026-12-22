import runpy
from pathlib import Path

import pytest
import isodate
import isodate_rs


ROOT = Path(__file__).resolve().parents[2]

UPSTREAM_TEST_FILE = (
    ROOT / "upstream" / "isodate" / "tests" / "test_date.py"
)

UPSTREAM_DATA = runpy.run_path(str(UPSTREAM_TEST_FILE))

TEST_CASES = UPSTREAM_DATA["TEST_CASES"]


@pytest.mark.parametrize(
    "yeardigits,value,expected,date_format",
    TEST_CASES,
)
def test_upstream_date_cases(
    yeardigits,
    value,
    expected,
    date_format,
):
    if expected is None:
        with pytest.raises(isodate_rs.ISO8601Error):
            isodate_rs.parse_date(value, yeardigits)
    else:
        actual = isodate_rs.parse_date(value, yeardigits)

        assert actual == expected
        assert type(actual) is type(expected)


@pytest.mark.parametrize(
    "value,kwargs",
    [
        ("2026", {"defaultmonth": 6, "defaultday": 15}),
        ("2026-12", {"defaultday": 25}),
        ("202600", {"defaultmonth": 5}),
        ("20", {"defaultmonth": 2, "defaultday": 10}),
        ("+2026-12-22", {"expanded": True}),
        ("+0020261222", {"yeardigits": 6}),
        ("2024-366", {}),
        ("2023-366", {}),
        ("2026-000", {}),
        ("2026-W00-1", {}),
        ("2026-W52-0", {}),
        ("2026-W54-1", {}),
        ("2026-W12-9", {}),
        ("0001-01-01", {}),
        ("9999-12-31", {}),
    ],
)
def test_additional_date_cases(value, kwargs):
    expected = isodate.parse_date(value, **kwargs)
    actual = isodate_rs.parse_date(value, **kwargs)

    assert actual == expected
    assert type(actual) is type(expected)


@pytest.mark.parametrize(
    "value,kwargs",
    [
        ("", {}),
        ("hello", {}),
        ("2026-XX-22", {}),
        ("2026-13-01", {}),
        ("2026-02-30", {}),
        ("2025-02-29", {}),
        ("0000-01-01", {}),
        ("-2026-12-22", {"expanded": True}),
        ("2026", {"expanded": True}),
        ("9999-999", {}),
    ],
)
def test_invalid_date_cases(value, kwargs):
    with pytest.raises(Exception) as original:
        isodate.parse_date(value, **kwargs)

    with pytest.raises(Exception) as native:
        isodate_rs.parse_date(value, **kwargs)

    assert type(original.value).__name__ == (
        type(native.value).__name__
    )


def test_exception_inheritance():
    assert issubclass(
        isodate_rs.ISO8601Error,
        ValueError,
    )