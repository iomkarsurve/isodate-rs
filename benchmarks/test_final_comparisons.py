from datetime import datetime, timedelta

import pytest
import isodate
import isodate_rs


IMPLEMENTATIONS = [
    pytest.param(isodate, id="Python"),
    pytest.param(isodate_rs, id="Rust"),
]


@pytest.mark.parametrize("implementation", IMPLEMENTATIONS)
@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22T09:30:00",
        "2026-12-22T09:30:00Z",
        "2026-12-22T09:30:00+05:30",
        "20261222T093000Z",
        "2026-W52-2T09:30:00",
    ],
)
def test_datetime_parsing(
    benchmark,
    implementation,
    value,
):
    benchmark.group = "datetime-" + value

    result = benchmark(
        implementation.parse_datetime,
        value,
    )

    assert result == isodate.parse_datetime(value)


@pytest.mark.parametrize("implementation", IMPLEMENTATIONS)
@pytest.mark.parametrize(
    "value",
    ["Z", "+05:30", "-08:00", "+0530", "+01"],
)
def test_timezone_parsing(
    benchmark,
    implementation,
    value,
):
    benchmark.group = "timezone-" + value

    result = benchmark(
        implementation.parse_tzinfo,
        value,
    )

    expected = isodate.parse_tzinfo(value)

    assert result.utcoffset(None) == expected.utcoffset(None)
    assert result.tzname(None) == expected.tzname(None)


@pytest.mark.parametrize("implementation", IMPLEMENTATIONS)
@pytest.mark.parametrize(
    "value",
    [
        timedelta(seconds=30),
        timedelta(hours=2, minutes=30),
        timedelta(days=1, hours=2),
        timedelta(microseconds=123456),
        timedelta(days=-14),
        timedelta(0),
    ],
)
def test_timedelta_formatting(
    benchmark,
    implementation,
    value,
):
    benchmark.group = "duration-" + str(value)

    result = benchmark(
        implementation.duration_isoformat,
        value,
    )

    assert result == isodate.duration_isoformat(value)


@pytest.mark.parametrize("implementation", IMPLEMENTATIONS)
@pytest.mark.parametrize(
    "value",
    [
        "P1Y2M",
        "P1Y2M3DT4H5M6S",
        "P0.5Y",
        "-P2Y",
    ],
)
def test_calendar_duration_formatting(
    benchmark,
    implementation,
    value,
):
    benchmark.group = "calendar-duration-" + value

    duration = implementation.parse_duration(value)

    result = benchmark(
        implementation.duration_isoformat,
        duration,
    )

    expected = isodate.duration_isoformat(
        isodate.parse_duration(value)
    )

    assert result == expected


@pytest.mark.parametrize("implementation", IMPLEMENTATIONS)
@pytest.mark.parametrize("format_string", ["%Z", "%z", "%h"])
def test_timezone_formatting(
    benchmark,
    implementation,
    format_string,
):
    benchmark.group = "timezone-format-" + format_string

    value = datetime(
        2026, 12, 22, 9, 30,
        tzinfo=isodate.FixedOffset(5, 30, "+05:30"),
    )

    result = benchmark(
        implementation.tz_isoformat,
        value,
        format_string,
    )

    assert result == isodate.tz_isoformat(
        value, format_string
    )