from datetime import date, timedelta

import pytest
import isodate
import isodate_rs


DURATION_CASES = [
    "PT30S",
    "PT2H30M",
    "P1DT2H",
    "P1D",
    "P2W",
    "P1Y",
    "P1M",
    "PT1M",
    "P1Y2M",
    "P1Y2M3DT4H5M6S",
    "P18Y9M4DT11H9M8S",
    "P3Y6M4DT12H30M5S",
    "P23DT23H",
    "PT36H",
    "P0D",
    "PT0S",
    "PT",
    "P0Y0M",
    "+P11D",
    "-P2W",
    "-P2.2W",
    "-P2Y",
    "-P3Y6M4DT12H30M5S",
    "-P1DT2H3M4S",
    "P0.5Y",
    "P1.5M",
    "PT1.5H",
    "PT2.3H",
    "PT22.22S",
    "PT0.123456S",
    "PT0.0000005S",
    "PT0.0000015S",
    "PT1,5H",
    "P1.5DT2.5H",
    "P0018-09-04T11:09:08",
    "P00180904T110908",
    "P1DT25H",
    "PT100000000S",
]


@pytest.mark.parametrize("value", DURATION_CASES)
@pytest.mark.parametrize(
    "as_timedelta_if_possible",
    [True, False],
)
def test_parse_duration(
    value,
    as_timedelta_if_possible,
):
    expected = isodate.parse_duration(
        value,
        as_timedelta_if_possible,
    )

    result = isodate_rs.parse_duration(
        value,
        as_timedelta_if_possible,
    )

    if isinstance(expected, timedelta):
        assert isinstance(result, timedelta)
        assert result == expected

    else:
        assert isinstance(result, isodate_rs.Duration)

        assert result.years == expected.years
        assert result.months == expected.months
        assert result.tdelta == expected.tdelta


@pytest.mark.parametrize(
    "value",
    [
        "",
        "P",
        "invalid",
        "1D",
        "PT-1H",
        "PT1H2H",
        "P1D2Y",
        "P1Q",
        "PT1.5",
        "PT1.S",
        "PT.5S",
        "P1DT2DT3H",
    ],
)
def test_invalid_duration(value):

    with pytest.raises(isodate_rs.ISO8601Error):
        isodate_rs.parse_duration(value)


def test_duration_month_arithmetic():

    start = date(2024, 1, 31)

    expected = start + isodate.Duration(months=1)

    result = start + isodate_rs.Duration(months=1)

    assert result == expected
    assert result == date(2024, 2, 29)


def test_duration_year_arithmetic():

    start = date(2024, 2, 29)

    expected = start + isodate.Duration(years=1)

    result = start + isodate_rs.Duration(years=1)

    assert result == expected
    assert result == date(2025, 2, 28)


def test_duration_addition():

    first = isodate_rs.Duration(months=2, days=3)
    second = isodate_rs.Duration(months=1, days=2)

    result = first + second

    assert result.months == 3
    assert result.days == 5


def test_duration_subtraction():

    first = isodate_rs.Duration(months=3, days=5)
    second = isodate_rs.Duration(months=1, days=2)

    result = first - second

    assert result.months == 2
    assert result.days == 3


def test_duration_multiplication():

    result = isodate_rs.Duration(
        months=2,
        days=3,
    ) * 2

    assert result.months == 4
    assert result.days == 6


def test_invalid_input_type():

    with pytest.raises(TypeError):
        isodate_rs.parse_duration(None)