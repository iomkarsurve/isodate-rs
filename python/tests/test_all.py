import pytest
import isodate_rs


def test_sum_as_string():
    assert isodate_rs.sum_as_string(1, 1) == "2"
