import pytest
import isodate
import isodate_rs


@pytest.mark.parametrize(
    "value",
    [
        "2026-12-22",
        "20261222",
        "2026-356",
        "2026-W52-2",
        "2024-02-29",
        "2024-366",
    ],
)
def test_parse_date(value):
    expected = isodate.parse_date(value)
    actual = isodate_rs.parse_date(value)

    assert actual == expected
    assert type(actual) is type(expected)