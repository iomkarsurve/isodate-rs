# Performance benchmarks

Execution times are median nanoseconds per operation.

| Benchmark | Python (ns) | Rust (ns) | Speedup |
|---|---:|---:|---:|
| test_calendar_duration_formatting[-P2Y] | 3,505.00 | 1,783.00 | 1.97x |
| test_calendar_duration_formatting[P0.5Y] | 4,056.00 | 2,864.00 | 1.42x |
| test_calendar_duration_formatting[P1Y2M3DT4H5M6S] | 5,248.00 | 2,324.00 | 2.26x |
| test_calendar_duration_formatting[P1Y2M] | 4,276.00 | 2,043.00 | 2.09x |
| test_date[2026-12-22] | 1,843.00 | 330.00 | 5.58x |
| test_date[2026-356] | 4,717.00 | 331.00 | 14.25x |
| test_date[2026-W52-2] | 5,878.00 | 401.00 | 14.66x |
| test_date[20261222] | 1,973.00 | 220.00 | 8.97x |
| test_date_formatting[%Y%m%d] | 3,766.00 | 411.00 | 9.16x |
| test_date_formatting[%Y-%j] | 3,395.00 | 390.00 | 8.71x |
| test_date_formatting[%Y-%m-%d] | 6,679.00 | 631.00 | 10.58x |
| test_date_formatting[%Y-W%W-%w] | 4,016.00 | 441.00 | 9.11x |
| test_datetime_formatting[%Y%m%dT%H%M%S%z-Naive] | 6,820.00 | 801.00 | 8.51x |
| test_datetime_formatting[%Y%m%dT%H%M%S%z-Offset] | 7,642.00 | 1,372.00 | 5.57x |
| test_datetime_formatting[%Y%m%dT%H%M%S%z-UTC] | 7,020.00 | 1,712.00 | 4.10x |
| test_datetime_formatting[%Y-%jT%H:%M:%S-Naive] | 5,719.00 | 541.00 | 10.57x |
| test_datetime_formatting[%Y-%jT%H:%M:%S-Offset] | 5,929.00 | 541.00 | 10.96x |
| test_datetime_formatting[%Y-%jT%H:%M:%S-UTC] | 5,769.00 | 541.00 | 10.66x |
| test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-Naive] | 6,790.00 | 641.00 | 10.59x |
| test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-Offset] | 8,252.00 | 1,272.00 | 6.49x |
| test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-UTC] | 7,160.00 | 2,604.00 | 2.75x |
| test_datetime_parsing[2026-12-22T09:30:00+05:30] | 8,332.00 | 2,684.00 | 3.10x |
| test_datetime_parsing[2026-12-22T09:30:00Z] | 6,289.00 | 1,282.00 | 4.91x |
| test_datetime_parsing[2026-12-22T09:30:00] | 6,350.00 | 491.00 | 12.93x |
| test_datetime_parsing[2026-356T09:30:00] | 7,531.00 | 500.00 | 15.06x |
| test_datetime_parsing[2026-W52-2T09:30:00] | 8,193.00 | 511.00 | 16.03x |
| test_datetime_parsing[20261222T093000Z] | 6,680.00 | 1,192.00 | 5.60x |
| test_datetime_parsing[20261222T093000] | 6,610.00 | 471.00 | 14.03x |
| test_duration_parsing[-P2W] | 6,229.00 | 230.00 | 27.08x |
| test_duration_parsing[P0018-09-04T11:09:08] | 10,405.00 | 3,996.00 | 2.60x |
| test_duration_parsing[P1DT2H] | 6,209.00 | 381.00 | 16.30x |
| test_duration_parsing[P1Y2M3DT4H5M6S] | 10,906.00 | 2,905.00 | 3.75x |
| test_duration_parsing[P1Y2M] | 5,689.00 | 2,644.00 | 2.15x |
| test_duration_parsing[P2W] | 5,818.00 | 240.00 | 24.24x |
| test_duration_parsing[PT0.123456S] | 6,690.00 | 1,112.00 | 6.02x |
| test_duration_parsing[PT1.5H] | 10,115.00 | 2,194.00 | 4.61x |
| test_duration_parsing[PT2H30M] | 6,149.00 | 260.00 | 23.65x |
| test_duration_parsing[PT30S] | 6,199.00 | 230.00 | 26.95x |
| test_time_formatting[Microseconds] | 4,968.00 | 691.00 | 7.19x |
| test_time_formatting[Naive] | 5,118.00 | 691.00 | 7.41x |
| test_time_formatting[Offset] | 6,299.00 | 1,352.00 | 4.66x |
| test_time_formatting[UTC] | 5,398.00 | 1,713.00 | 3.15x |
| test_time_parsing[09.5] | 4,807.00 | 200.00 | 24.04x |
| test_time_parsing[09:30.5] | 4,797.00 | 201.00 | 23.87x |
| test_time_parsing[09:30:00+05:30] | 5,919.00 | 2,334.00 | 2.54x |
| test_time_parsing[09:30:00.123456] | 6,861.00 | 250.00 | 27.44x |
| test_time_parsing[09:30:00Z] | 4,046.00 | 941.00 | 4.30x |
| test_time_parsing[09:30:00] | 3,925.00 | 210.00 | 18.69x |
| test_timedelta_formatting[value0] | 3,194.00 | 591.00 | 5.40x |
| test_timedelta_formatting[value1] | 3,425.00 | 570.00 | 6.01x |
| test_timedelta_formatting[value2] | 3,445.00 | 390.00 | 8.83x |
| test_timedelta_formatting[value3] | 3,456.00 | 420.00 | 8.23x |
| test_timedelta_formatting[value4] | 3,335.00 | 531.00 | 6.28x |
| test_timedelta_formatting[value5] | 2,734.00 | 291.00 | 9.40x |
| test_timezone_formatting[%Z] | 1,322.00 | 972.00 | 1.36x |
| test_timezone_formatting[%h] | 1,232.00 | 1,562.00 | 0.79x |
| test_timezone_formatting[%z] | 1,262.00 | 991.00 | 1.27x |
| test_timezone_parsing[+01] | 2,544.00 | 2,223.00 | 1.14x |
| test_timezone_parsing[+0530] | 2,664.00 | 3,335.00 | 0.80x |
| test_timezone_parsing[+05:30] | 2,644.00 | 2,253.00 | 1.17x |
| test_timezone_parsing[-08:00] | 2,624.00 | 2,253.00 | 1.16x |
| test_timezone_parsing[Z] | 901.00 | 871.00 | 1.03x |

## Summary

- Comparisons: 62
- Rust faster: 60
- Geometric mean speedup: 5.87x
- Maximum speedup: 27.44x
- Minimum speedup: 0.79x

## Environment

- system: Linux
- machine: x86_64
- python_implementation: CPython
- python_version: 3.14.2
- CPU: AMD EPYC 9V74 80-Core Processor

These results describe the recorded benchmark environment.
They are not guaranteed speedups for every workload.
