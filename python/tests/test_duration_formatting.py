import pytest
import isodate
import isodate_rs

from datetime import timedelta
from decimal import Decimal


DURATIONS = [
    "PT0S",
    "PT30S",
    "PT2H30M",
    "P1DT2H",
    "P2W",
    "P1Y2M",
    "P1Y2M3DT4H5M6S",
    "PT0.123456S",
    "PT1.5H",
    "PT0.000001S",
    "-P2W",
    "-PT0.1S",
    "-P1Y2M",
    "P0.5Y",
    "P1.25M",
    "P0018-09-04T11:09:08",
]


@pytest.mark.parametrize("value", DURATIONS)
@pytest.mark.parametrize("as_timedelta", [True, False])
def test_default_duration_format(value, as_timedelta):

    expected = isodate.duration_isoformat(
        isodate.parse_duration(value, as_timedelta)
    )

    actual = isodate_rs.duration_isoformat(
        isodate_rs.parse_duration(value, as_timedelta)
    )

    assert actual == expected


@pytest.mark.parametrize(
    "format_string",
    [
        "P%P",
        "P%p",
        "P%WT",
        "P%DT%HH%MM%SS",
        "PT%S.%fS",
        "%d-%H-%M-%S",
        "%%",
        "%Q",
        "%P/%P",
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        timedelta(0),
        timedelta(days=14),
        timedelta(days=-8),
        timedelta(hours=25, microseconds=123456),
        timedelta(microseconds=-1),
    ],
)
def test_custom_timedelta_format(value, format_string):

    assert (
        isodate_rs.duration_isoformat(value, format_string)
        == isodate.duration_isoformat(value, format_string)
    )

    assert (
        isodate_rs.strftime(value, format_string)
        == isodate.strftime(value, format_string)
    )


@pytest.mark.parametrize(
    "format_string",
    [
        isodate.D_DEFAULT,
        isodate.D_ALT_EXT,
        isodate.D_ALT_BAS,
        isodate.D_ALT_EXT_ORD,
        isodate.D_ALT_BAS_ORD,
        "%Y-%m-%d",
        "%C",
    ],
)
def test_calendar_formats(format_string):

    kwargs = dict(
        years=Decimal("18.5"),
        months=Decimal("9.25"),
        days=4,
        hours=11,
        minutes=9,
        seconds=8,
    )

    expected = isodate.Duration(**kwargs)
    actual = isodate_rs.Duration(**kwargs)

    assert (
        isodate_rs.duration_isoformat(actual, format_string)
        == isodate.duration_isoformat(expected, format_string)
    )


@pytest.mark.parametrize(
    "value",
    [
        timedelta.min,
        timedelta.max,
        timedelta(microseconds=-1),
    ],
)
def test_duration_boundaries(value):

    assert (
        isodate_rs.duration_isoformat(value)
        == isodate.duration_isoformat(value)
    )


def test_missing_calendar_attributes():

    with pytest.raises(AttributeError):
        isodate_rs.strftime(timedelta(days=1), "%Y")


def test_public_api():

    assert set(isodate.__all__) <= set(isodate_rs.__all__)

    for name in isodate.__all__:
        assert hasattr(isodate_rs, name)

        if name.isupper() and isinstance(
            getattr(isodate, name), str
        ):
            assert (
                getattr(isodate_rs, name)
                == getattr(isodate, name)
            )