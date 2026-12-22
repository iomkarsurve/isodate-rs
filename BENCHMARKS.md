# Performance benchmarks

Execution times are median nanoseconds per operation.

| Benchmark | Python (ns) | Rust (ns) | Speedup |
|---|---:|---:|---:|
| benchmarks/test_date_comparison.py::test_date[2026-12-22] | 3,365.00 | 380.00 | 8.86x |
| benchmarks/test_date_comparison.py::test_date[2026-356] | 3,014.00 | 351.00 | 8.59x |
| benchmarks/test_date_comparison.py::test_date[2026-W52-2] | 3,745.00 | 211.00 | 17.75x |
| benchmarks/test_date_comparison.py::test_date[20261222] | 2,073.00 | 360.00 | 5.76x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y%m%d] | 3,695.00 | 450.00 | 8.21x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y-%j] | 3,325.00 | 390.00 | 8.53x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y-%m-%d] | 6,259.00 | 351.00 | 17.83x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y-W%W-%w] | 3,846.00 | 751.00 | 5.12x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-12-22T09:30:00+05:30] | 8,353.00 | 2,634.00 | 3.17x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-12-22T09:30:00Z] | 6,429.00 | 1,973.00 | 3.26x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-12-22T09:30:00] | 10,035.00 | 481.00 | 20.86x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-356T09:30:00] | 7,691.00 | 761.00 | 10.11x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-W52-2T09:30:00] | 8,202.00 | 511.00 | 16.05x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[20261222T093000Z] | 6,720.00 | 1,172.00 | 5.73x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[20261222T093000] | 6,670.00 | 470.00 | 14.19x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y%m%dT%H%M%S%z-Naive] | 6,700.00 | 741.00 | 9.04x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y%m%dT%H%M%S%z-Offset] | 7,711.00 | 1,342.00 | 5.75x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y%m%dT%H%M%S%z-UTC] | 6,901.00 | 1,682.00 | 4.10x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%jT%H:%M:%S-Naive] | 5,949.00 | 902.00 | 6.60x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%jT%H:%M:%S-Offset] | 5,768.00 | 531.00 | 10.86x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%jT%H:%M:%S-UTC] | 5,749.00 | 951.00 | 6.05x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-Naive] | 6,780.00 | 651.00 | 10.41x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-Offset] | 7,851.00 | 1,992.00 | 3.94x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-UTC] | 7,261.00 | 1,612.00 | 4.50x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[-P2W] | 6,200.00 | 211.00 | 29.38x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P0018-09-04T11:09:08] | 10,585.00 | 5,819.00 | 1.82x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P1DT2H] | 6,239.00 | 251.00 | 24.86x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P1Y2M3DT4H5M6S] | 11,056.00 | 2,874.00 | 3.85x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P1Y2M] | 9,244.00 | 2,594.00 | 3.56x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P2W] | 5,798.00 | 220.00 | 26.35x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT0.123456S] | 6,379.00 | 1,121.00 | 5.69x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT1.5H] | 6,189.00 | 1,262.00 | 4.90x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT2H30M] | 6,229.00 | 240.00 | 25.95x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT30S] | 6,209.00 | 220.00 | 28.22x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[-P2Y] | 5,348.00 | 1,823.00 | 2.93x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[P0.5Y] | 3,926.00 | 1,852.00 | 2.12x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[P1Y2M3DT4H5M6S] | 5,057.00 | 2,324.00 | 2.18x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[P1Y2M] | 4,217.00 | 2,043.00 | 2.06x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value0] | 3,185.00 | 330.00 | 9.65x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value1] | 3,365.00 | 380.00 | 8.86x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value2] | 3,405.00 | 391.00 | 8.71x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value3] | 3,385.00 | 411.00 | 8.24x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value4] | 3,345.00 | 350.00 | 9.56x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value5] | 2,764.00 | 431.00 | 6.41x |
| benchmarks/test_final_comparisons.py::test_timezone_formatting[%Z] | 1,272.00 | 972.00 | 1.31x |
| benchmarks/test_final_comparisons.py::test_timezone_formatting[%h] | 1,202.00 | 941.00 | 1.28x |
| benchmarks/test_final_comparisons.py::test_timezone_formatting[%z] | 1,282.00 | 981.00 | 1.31x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[+01] | 2,593.00 | 3,505.00 | 0.74x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[+0530] | 2,714.00 | 2,273.00 | 1.19x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[+05:30] | 2,704.00 | 2,273.00 | 1.19x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[-08:00] | 2,664.00 | 2,263.00 | 1.18x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[Z] | 921.00 | 851.00 | 1.08x |
| benchmarks/test_time_comparison.py::test_time_parsing[09.5] | 4,767.00 | 360.00 | 13.24x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30.5] | 4,777.00 | 220.00 | 21.71x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00+05:30] | 9,043.00 | 2,313.00 | 3.91x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00.123456] | 4,206.00 | 231.00 | 18.21x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00Z] | 4,066.00 | 962.00 | 4.23x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00] | 4,096.00 | 210.00 | 19.50x |
| benchmarks/test_time_formatting.py::test_time_formatting[Microseconds] | 4,898.00 | 661.00 | 7.41x |
| benchmarks/test_time_formatting.py::test_time_formatting[Naive] | 4,997.00 | 671.00 | 7.45x |
| benchmarks/test_time_formatting.py::test_time_formatting[Offset] | 6,069.00 | 1,302.00 | 4.66x |
| benchmarks/test_time_formatting.py::test_time_formatting[UTC] | 5,358.00 | 1,683.00 | 3.18x |

## Summary

- Comparisons: 62
- Rust faster: 61
- Geometric mean speedup: 5.95x
- Maximum speedup: 29.38x
- Minimum speedup: 0.74x

## Environment

- system: Linux
- machine: x86_64
- python_implementation: CPython
- python_version: 3.14.2
- CPU: AMD EPYC 9V74 80-Core Processor

These results describe the recorded benchmark environment.
They are not guaranteed speedups for every workload.
