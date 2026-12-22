import runpy
from pathlib import Path

import pytest
import isodate
import isodate_rs


ROOT = Path(__file__).resolve().parents[2]

UPSTREAM_TEST_FILE = (
    ROOT
    / "upstream"
    / "isodate"
    / "tests"
    / "test_time.py"
)

TEST_CASES = runpy.run_path(
    str(UPSTREAM_TEST_FILE)
)["TEST_CASES"]


@pytest.mark.parametrize(
    "value,expected,time_format",
    TEST_CASES,
)
def test_upstream_time_cases(
    value,
    expected,
    time_format,
):
    if expected is None:
        with pytest.raises(isodate_rs.ISO8601Error):
            isodate_rs.parse_time(value)

    else:
        actual = isodate_rs.parse_time(value)

        assert actual == expected
        assert type(actual) is type(expected)


@pytest.mark.parametrize(
    "value",
    [
        "09:30:00",
        "09:30:00.123456",
        "09:30:00Z",
        "09:30:00+05:30",
        "T09:30:00",
        "09.5",
        "09:30.5",
        "09:30:00,123",
        "09:30:00.123456789",
        "00:00:00",
        "23:59:59.999999",
        "09:30:00-00:00",
    ],
)
def test_additional_time_cases(value):
    expected = isodate.parse_time(value)
    actual = isodate_rs.parse_time(value)

    assert actual == expected
    assert type(actual) is type(expected)
    assert actual.tzname() == expected.tzname()
    assert actual.utcoffset() == expected.utcoffset()


@pytest.mark.parametrize(
    "value",
    [
        "",
        "abc",
        "25:00:00",
        "09:61:00",
        "09:30:60",
        "09:30:00.",
        "09:30:00+5:30",
    ],
)
def test_invalid_time_cases(value):
    with pytest.raises(Exception) as original:
        isodate.parse_time(value)

    with pytest.raises(Exception) as native:
        isodate_rs.parse_time(value)

    assert type(original.value).__name__ == (
        type(native.value).__name__
    )