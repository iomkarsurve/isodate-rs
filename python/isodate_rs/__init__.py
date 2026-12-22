from .isodate_rs import *


__doc__ = isodate_rs.__doc__
if hasattr(isodate_rs, "__all__"):
    __all__ = isodate_rs.__all__

# ISO 8601 date format constants

DATE_BAS_COMPLETE = "%Y%m%d"
DATE_EXT_COMPLETE = "%Y-%m-%d"

DATE_BAS_WEEK_COMPLETE = "%YW%W%w"
DATE_EXT_WEEK_COMPLETE = "%Y-W%W-%w"

DATE_BAS_ORD_COMPLETE = "%Y%j"
DATE_EXT_ORD_COMPLETE = "%Y-%j"

DATE_BAS_WEEK = "%YW%W"
DATE_EXT_WEEK = "%Y-W%W"

DATE_BAS_MONTH = "%Y%m"
DATE_EXT_MONTH = "%Y-%m"

DATE_YEAR = "%Y"
DATE_CENTURY = "%C"

__all__ = [
    "parse_date",
    "date_isoformat",
    "ISO8601Error",
    "DATE_BAS_COMPLETE",
    "DATE_EXT_COMPLETE",
    "DATE_BAS_WEEK_COMPLETE",
    "DATE_EXT_WEEK_COMPLETE",
    "DATE_BAS_ORD_COMPLETE",
    "DATE_EXT_ORD_COMPLETE",
    "DATE_BAS_WEEK",
    "DATE_EXT_WEEK",
    "DATE_BAS_MONTH",
    "DATE_EXT_MONTH",
    "DATE_YEAR",
    "DATE_CENTURY",
]

from .tzinfo import UTC, FixedOffset, LOCAL

TIME_BAS_COMPLETE = "%H%M%S"
TIME_EXT_COMPLETE = "%H:%M:%S"
TIME_BAS_MINUTE = "%H%M"
TIME_EXT_MINUTE = "%H:%M"
TIME_HOUR = "%H"

TZ_BAS = "%z"
TZ_EXT = "%Z"
TZ_HOUR = "%h"

__all__ += [
    "UTC",
    "FixedOffset",
    "LOCAL",
    "parse_time",
    "TIME_BAS_COMPLETE",
    "TIME_EXT_COMPLETE",
    "TIME_BAS_MINUTE",
    "TIME_EXT_MINUTE",
    "TIME_HOUR",
    "TZ_BAS",
    "TZ_EXT",
    "TZ_HOUR",
]

__all__ += [
    "time_isoformat",
    "tz_isoformat",
]

# ISO datetime format constants

DT_EXT_COMPLETE = (
    DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT
)

DT_BAS_COMPLETE = (
    DATE_BAS_COMPLETE + "T" + TIME_BAS_COMPLETE + TZ_BAS
)

DT_EXT_ORD_COMPLETE = (
    DATE_EXT_ORD_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT
)

DT_BAS_ORD_COMPLETE = (
    DATE_BAS_ORD_COMPLETE + "T" + TIME_BAS_COMPLETE + TZ_BAS
)

DT_EXT_WEEK_COMPLETE = (
    DATE_EXT_WEEK_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT
)

DT_BAS_WEEK_COMPLETE = (
    DATE_BAS_WEEK_COMPLETE + "T" + TIME_BAS_COMPLETE + TZ_BAS
)

__all__ += [
    "parse_tzinfo",
    "parse_datetime",
    "DT_EXT_COMPLETE",
    "DT_BAS_COMPLETE",
    "DT_EXT_ORD_COMPLETE",
    "DT_BAS_ORD_COMPLETE",
    "DT_EXT_WEEK_COMPLETE",
    "DT_BAS_WEEK_COMPLETE",
]

__all__ += [
    "datetime_isoformat",
    "strftime",
]

from .duration import Duration

__all__ += [
    "Duration",
    "parse_duration",
]

# ISO 8601 duration format constants

D_DEFAULT = "P%P"
D_WEEK = "P%p"

D_ALT_EXT = (
    "P" + DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE
)

D_ALT_BAS = (
    "P" + DATE_BAS_COMPLETE + "T" + TIME_BAS_COMPLETE
)

D_ALT_EXT_ORD = (
    "P" + DATE_EXT_ORD_COMPLETE + "T" + TIME_EXT_COMPLETE
)

D_ALT_BAS_ORD = (
    "P" + DATE_BAS_ORD_COMPLETE + "T" + TIME_BAS_COMPLETE
)

from importlib.metadata import version as _version

__version__ = _version("isodate-rs")

__all__ += [
    "duration_isoformat",
    "D_DEFAULT",
    "D_WEEK",
    "D_ALT_EXT",
    "D_ALT_BAS",
    "D_ALT_EXT_ORD",
    "D_ALT_BAS_ORD",
    "__version__",
]