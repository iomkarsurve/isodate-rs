import runpy
from pathlib import Path
from datetime import time

import pytest
import isodate
import isodate_rs


ROOT = Path(__file__).resolve().parents[2]

TEST_CASES = runpy.run_path(
    str(ROOT / "upstream/isodate/tests/test_time.py")
)["TEST_CASES"]


@pytest.mark.parametrize(
    "value,expected,time_format",
    TEST_CASES,
)
def test_upstream_time_formatting(
    value,
    expected,
    time_format,
):
    if expected is None:
        with pytest.raises(AttributeError):
            isodate_rs.time_isoformat(
                expected,
                time_format,
            )

    elif time_format is not None:
        actual = isodate_rs.time_isoformat(
            expected,
            time_format,
        )

        assert actual == value


@pytest.mark.parametrize(
    "time_format",
    [
        "%H:%M:%S",
        "%H%M%S",
        "%H:%M",
        "%H",
        "%H:%M:%S.%f",
        "%H:%M:%S%Z",
        "%H:%M:%S%z",
        "%H:%M:%S%h",
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        time(9, 30, 45, 123456),
        time(9, 30, tzinfo=isodate.UTC),
        time(
            9, 30,
            tzinfo=isodate.FixedOffset(5, 30, "IST"),
        ),
        time(
            9, 30,
            tzinfo=isodate.FixedOffset(-5, -30, "OFFSET"),
        ),
    ],
)
def test_additional_time_formatting(value, time_format):
    expected = isodate.time_isoformat(
        value,
        time_format,
    )

    actual = isodate_rs.time_isoformat(
        value,
        time_format,
    )

    assert actual == expected