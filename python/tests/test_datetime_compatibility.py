import runpy
from pathlib import Path

import pytest
import isodate
import isodate_rs


ROOT = Path(__file__).resolve().parents[2]

TEST_CASES = runpy.run_path(
    str(ROOT / "upstream/isodate/tests/test_datetime.py")
)["TEST_CASES"]


@pytest.mark.parametrize(
    "value,expected,date_format,output",
    TEST_CASES,
)
def test_upstream_datetime_cases(
    value,
    expected,
    date_format,
    output,
):
    if expected is None:
        with pytest.raises(isodate_rs.ISO8601Error):
            isodate_rs.parse_datetime(value)

    else:
        actual = isodate_rs.parse_datetime(value)

        assert actual == expected
        assert type(actual) is type(expected)


@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22T09:30:00",
        "2026-12-22T09:30:00Z",
        "2026-12-22T09:30:00+05:30",
        "20261222T093000",
        "2026-356T09:30",
        "2026-W52-2T09.5",
        "2024-02-29T00:00:00",
        "2026-12-22T09:30:00.123456789",
        "9999-12-31T23:59:59",
    ],
)
def test_additional_datetime_cases(value):
    expected = isodate.parse_datetime(value)
    actual = isodate_rs.parse_datetime(value)

    assert actual == expected
    assert actual.tzname() == expected.tzname()
    assert actual.utcoffset() == expected.utcoffset()


@pytest.mark.parametrize(
    "value",
    [
        "",
        "2026-12-22",
        "2026-12-22 09:30:00",
        "2026-12-22T09:30:00T",
        "2026-13-22T09:30:00",
        "2026-12-22T25:30:00",
        "2026-12-22T",
    ],
)
def test_invalid_datetime_cases(value):
    with pytest.raises(Exception) as original:
        isodate.parse_datetime(value)

    with pytest.raises(Exception) as native:
        isodate_rs.parse_datetime(value)

    assert type(original.value).__name__ == (
        type(native.value).__name__
    )