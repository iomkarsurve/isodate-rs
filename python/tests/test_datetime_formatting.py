import runpy
from pathlib import Path
from datetime import date, time, datetime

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
def test_upstream_datetime_formatting(
    value,
    expected,
    date_format,
    output,
):
    if expected is None:
        with pytest.raises(AttributeError):
            isodate_rs.datetime_isoformat(
                expected,
                date_format,
            )

    else:
        actual = isodate_rs.datetime_isoformat(
            expected,
            date_format,
        )

        assert actual == output


@pytest.mark.parametrize(
    "date_format",
    [
        "%Y-%m-%dT%H:%M:%S%Z",
        "%Y%m%dT%H%M%S%z",
        "%Y-%jT%H:%M:%S",
        "%Y-W%W-%wT%H:%M",
        "%Y-%m-%dT%H:%M:%S.%f%Z",
        "Date: %Y-%m-%d Time: %H:%M",
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        datetime(2026, 12, 22, 9, 30),
        datetime(
            2026, 12, 22, 9, 30,
            45, 123456,
            tzinfo=isodate.UTC,
        ),
        datetime(
            2026, 12, 22, 9, 30,
            tzinfo=isodate.FixedOffset(5, 30, "IST"),
        ),
    ],
)
def test_additional_datetime_formatting(
    value,
    date_format,
):
    expected = isodate.datetime_isoformat(
        value,
        date_format,
    )

    actual = isodate_rs.datetime_isoformat(
        value,
        date_format,
    )

    assert actual == expected


@pytest.mark.parametrize(
    "value,format_string",
    [
        (date(2026, 12, 22), "%Y-%m-%d"),
        (time(9, 30), "%H:%M:%S"),
        (datetime(2026, 12, 22, 9, 30),
         "%Y-%m-%dT%H:%M:%S"),
        (datetime(2026, 12, 22, 9, 30),
         "%Y-%j %H:%M %%"),
    ],
)
def test_general_strftime(value, format_string):
    expected = isodate.strftime(
        value,
        format_string,
    )

    actual = isodate_rs.strftime(
        value,
        format_string,
    )

    assert actual == expected