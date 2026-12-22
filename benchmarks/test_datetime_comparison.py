import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(
            isodate.parse_datetime,
            id="Python",
        ),
        pytest.param(
            isodate_rs.parse_datetime,
            id="Rust",
        ),
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22T09:30:00",
        "2026-12-22T09:30:00Z",
        "2026-12-22T09:30:00+05:30",
        "20261222T093000",
        "20261222T093000Z",
        "2026-356T09:30:00",
        "2026-W52-2T09:30:00",
    ],
)
def test_datetime_parsing(
    benchmark,
    implementation,
    value,
):
    benchmark.group = value

    result = benchmark(
        implementation,
        value,
    )

    assert result == isodate.parse_datetime(value)