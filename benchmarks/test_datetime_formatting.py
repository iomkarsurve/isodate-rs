from datetime import datetime

import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(
            isodate.datetime_isoformat,
            id="Python",
        ),
        pytest.param(
            isodate_rs.datetime_isoformat,
            id="Rust",
        ),
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        datetime(2026, 12, 22, 9, 30),
        datetime(
            2026, 12, 22, 9, 30,
            tzinfo=isodate.UTC,
        ),
        datetime(
            2026, 12, 22, 9, 30,
            tzinfo=isodate.FixedOffset(5, 30, "IST"),
        ),
    ],
    ids=["Naive", "UTC", "Offset"],
)
@pytest.mark.parametrize(
    "date_format",
    [
        "%Y-%m-%dT%H:%M:%S%Z",
        "%Y%m%dT%H%M%S%z",
        "%Y-%jT%H:%M:%S",
    ],
)
def test_datetime_formatting(
    benchmark,
    implementation,
    value,
    date_format,
):
    result = benchmark(
        implementation,
        value,
        date_format,
    )

    assert result == isodate.datetime_isoformat(
        value,
        date_format,
    )