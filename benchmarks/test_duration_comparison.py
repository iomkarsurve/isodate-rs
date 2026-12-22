from datetime import timedelta

import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(
            isodate.parse_duration,
            id="Python",
        ),
        pytest.param(
            isodate_rs.parse_duration,
            id="Rust",
        ),
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        "PT30S",
        "PT2H30M",
        "P1DT2H",
        "P2W",
        "P1Y2M",
        "P1Y2M3DT4H5M6S",
        "-P2W",
        "PT1.5H",
        "PT0.123456S",
        "P0018-09-04T11:09:08",
    ],
)
def test_duration_parsing(
    benchmark,
    implementation,
    value,
):
    benchmark.group = value

    result = benchmark(
        implementation,
        value,
    )

    expected = isodate.parse_duration(value)

    if isinstance(expected, timedelta):

        assert result == expected

    else:

        assert result.years == expected.years
        assert result.months == expected.months
        assert result.tdelta == expected.tdelta