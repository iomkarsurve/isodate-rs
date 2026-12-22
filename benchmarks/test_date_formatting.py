from datetime import date

import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(isodate.date_isoformat, id="Python"),
        pytest.param(isodate_rs.date_isoformat, id="Rust"),
    ],
)
@pytest.mark.parametrize(
    "date_format",
    [
        "%Y-%m-%d",
        "%Y%m%d",
        "%Y-%j",
        "%Y-W%W-%w",
    ],
)
def test_date_formatting(
    benchmark,
    implementation,
    date_format,
):
    value = date(2026, 12, 22)

    benchmark.group = date_format

    result = benchmark(
        implementation,
        value,
        date_format,
    )

    assert result == isodate.date_isoformat(
        value, date_format
    )