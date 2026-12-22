import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(isodate.parse_date, id="Python"),
        pytest.param(isodate_rs.parse_date, id="Rust"),
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22",
        "20261222",
        "2026-356",
        "2026-W52-2",
    ],
)
def test_date(benchmark, implementation, value):git status
    benchmark.group = value
    result = benchmark(implementation, value)

    assert result == isodate.parse_date(value)