import pytest
from datetime import time

import isodate
import isodate_rs


@pytest.mark.parametrize(
    "value",
    [
        "",
        "Z",
        "+05",
        "-05",
        "+0530",
        "-0530",
        "+05:30",
        "-05:30",
        "+00:00",
        "+05:45",
        "-00:30",
        "invalid",
        "Zextra",
        "+0530extra",
    ],
)
def test_parse_tzinfo(value):
    expected = isodate.parse_tzinfo(value)
    actual = isodate_rs.parse_tzinfo(value)

    if expected is None:
        assert actual is None
    else:
        assert actual.utcoffset(None) == expected.utcoffset(None)
        assert actual.tzname(None) == expected.tzname(None)
        assert actual.dst(None) == expected.dst(None)


@pytest.mark.parametrize(
    "timezone",
    [
        None,
        isodate.UTC,
        isodate.FixedOffset(5, 30, "IST"),
        isodate.FixedOffset(-5, -30, "OFFSET"),
    ],
)
@pytest.mark.parametrize(
    "tz_format",
    ["%h", "%z", "%Z"],
)
def test_timezone_formatting(timezone, tz_format):
    value = time(9, 30, tzinfo=timezone)

    expected = isodate.tz_isoformat(value, tz_format)
    actual = isodate_rs.tz_isoformat(value, tz_format)

    assert actual == expected