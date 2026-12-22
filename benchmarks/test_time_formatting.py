from datetime import time

import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "implementation",
    [
        pytest.param(
            isodate.time_isoformat,
            id="Python",
        ),
        pytest.param(
            isodate_rs.time_isoformat,
            id="Rust",
        ),
    ],
)
@pytest.mark.parametrize(
    "value",
    [
        time(9, 30, 45),
        time(9, 30, 45, 123456),
        time(9, 30, tzinfo=isodate.UTC),
        time(
            9, 30,
            tzinfo=isodate.FixedOffset(5, 30, "IST"),
        ),
    ],
    ids=[
        "Naive",
        "Microseconds",
        "UTC",
        "Offset",
    ],
)
def test_time_formatting(
    benchmark,
    implementation,
    value,
):
    result = benchmark(
        implementation,
        value,
        "%H:%M:%S.%f%Z",
    )

    assert result == isodate.time_isoformat(
        value,
        "%H:%M:%S.%f%Z",
    )