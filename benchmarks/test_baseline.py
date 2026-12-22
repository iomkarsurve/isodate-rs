import pytest
import isodate


@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22",
        "20261222",
        "2026-W52-2",
        "2026-356",
    ],
)
def test_parse_date(benchmark, value):
    benchmark(isodate.parse_date, value)


@pytest.mark.parametrize(
    "value",
    [
        "09:30:00",
        "09:30:00.123456",
        "09:30:00Z",
        "09:30:00+05:30",
    ],
)
def test_parse_time(benchmark, value):
    benchmark(isodate.parse_time, value)


@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22T09:30:00",
        "2026-12-22T09:30:00Z",
        "2026-12-22T09:30:00+05:30",
    ],
)
def test_parse_datetime(benchmark, value):
    benchmark(isodate.parse_datetime, value)


@pytest.mark.parametrize(
    "value",
    [
        "PT30S",
        "PT2H30M",
        "P1DT2H",
        "P1Y2M3DT4H5M6S",
    ],
)
def test_parse_duration(benchmark, value):
    benchmark(isodate.parse_duration, value)