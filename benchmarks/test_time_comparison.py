import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(
            isodate.parse_time,
            id="Python",
        ),
        pytest.param(
            isodate_rs.parse_time,
            id="Rust",
        ),
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        "09:30:00",
        "09:30:00.123456",
        "09:30:00Z",
        "09:30:00+05:30",
        "09.5",
        "09:30.5",
    ],
)
def test_time_parsing(
    benchmark,
    implementation,
    value,
):
    benchmark.group = value

    result = benchmark(
        implementation,
        value,
    )

    assert result == isodate.parse_time(value)