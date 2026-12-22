import runpy
from pathlib import Path
from datetime import date

import pytest
import isodate
import isodate_rs


ROOT = Path(__file__).resolve().parents[2]

UPSTREAM_TEST_FILE = (
    ROOT / "upstream" / "isodate" / "tests" / "test_date.py"
)

TEST_CASES = runpy.run_path(
    str(UPSTREAM_TEST_FILE)
)["TEST_CASES"]


@pytest.mark.parametrize(
    "yeardigits,value,expected,date_format",
    TEST_CASES,
)
def test_upstream_date_formatting(
    yeardigits,
    value,
    expected,
    date_format,
):
    if expected is None:
        with pytest.raises(AttributeError):
            isodate_rs.date_isoformat(
                expected, date_format, yeardigits
            )

    else:
        actual = isodate_rs.date_isoformat(
            expected, date_format, yeardigits
        )

        assert actual == value


@pytest.mark.parametrize(
    "value,date_format,yeardigits",
    [
        (date(2026, 12, 22), "%Y-%m-%d", 4),
        (date(2024, 2, 29), "%Y-%j", 4),
        (date(1901, 1, 1), "%C", 4),
        (date(2000, 1, 1), "%Y-W%W-%w", 4),
        (date(9999, 12, 31), "%Y-%m-%d", 6),
        (date(1, 1, 1), "%Y-%m-%d", 4),
        (date(2026, 12, 22), "%% %Y %q", 4),
        (date(2026, 12, 22), "Date: %Y/%m/%d", 4),
    ],
)
def test_additional_formatting_cases(
    value,
    date_format,
    yeardigits,
):
    expected = isodate.date_isoformat(
        value, date_format, yeardigits
    )

    actual = isodate_rs.date_isoformat(
        value, date_format, yeardigits
    )

    assert actual == expected