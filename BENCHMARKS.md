# Performance benchmarks

Execution times are median nanoseconds per operation.

| Benchmark | Python (ns) | Rust (ns) | Speedup |
|---|---:|---:|---:|
| benchmarks/test_date_comparison.py::test_date[2026-12-22] | 3,075.00 | 191.00 | 16.10x |
| benchmarks/test_date_comparison.py::test_date[2026-356] | 3,035.00 | 350.00 | 8.67x |
| benchmarks/test_date_comparison.py::test_date[2026-W52-2] | 3,595.00 | 220.00 | 16.34x |
| benchmarks/test_date_comparison.py::test_date[20261222] | 3,104.00 | 191.00 | 16.25x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y%m%d] | 3,755.00 | 461.00 | 8.15x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y-%j] | 3,335.00 | 391.00 | 8.53x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y-%m-%d] | 3,816.00 | 631.00 | 6.05x |
| benchmarks/test_date_formatting.py::test_date_formatting[%Y-W%W-%w] | 3,896.00 | 722.00 | 5.40x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-12-22T09:30:00+05:30] | 8,122.00 | 2,593.00 | 3.13x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-12-22T09:30:00Z] | 6,139.00 | 1,181.00 | 5.20x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-12-22T09:30:00] | 6,209.00 | 480.00 | 12.94x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-356T09:30:00] | 7,491.00 | 490.00 | 15.29x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[2026-W52-2T09:30:00] | 8,132.00 | 501.00 | 16.23x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[20261222T093000Z] | 6,590.00 | 1,171.00 | 5.63x |
| benchmarks/test_datetime_comparison.py::test_datetime_parsing[20261222T093000] | 6,450.00 | 461.00 | 13.99x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y%m%dT%H%M%S%z-Naive] | 6,669.00 | 741.00 | 9.00x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y%m%dT%H%M%S%z-Offset] | 7,861.00 | 1,372.00 | 5.73x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y%m%dT%H%M%S%z-UTC] | 7,030.00 | 1,783.00 | 3.94x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%jT%H:%M:%S-Naive] | 5,879.00 | 531.00 | 11.07x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%jT%H:%M:%S-Offset] | 5,929.00 | 951.00 | 6.23x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%jT%H:%M:%S-UTC] | 8,393.00 | 530.00 | 15.84x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-Naive] | 6,750.00 | 631.00 | 10.70x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-Offset] | 7,882.00 | 1,302.00 | 6.05x |
| benchmarks/test_datetime_formatting.py::test_datetime_formatting[%Y-%m-%dT%H:%M:%S%Z-UTC] | 7,191.00 | 1,662.00 | 4.33x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[-P2W] | 6,149.00 | 220.00 | 27.95x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P0018-09-04T11:09:08] | 10,265.00 | 3,946.00 | 2.60x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P1DT2H] | 6,349.00 | 240.00 | 26.45x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P1Y2M3DT4H5M6S] | 6,700.00 | 2,904.00 | 2.31x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P1Y2M] | 5,709.00 | 2,603.00 | 2.19x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[P2W] | 5,889.00 | 220.00 | 26.77x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT0.123456S] | 6,489.00 | 1,131.00 | 5.74x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT1.5H] | 6,209.00 | 1,932.00 | 3.21x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT2H30M] | 6,239.00 | 240.00 | 26.00x |
| benchmarks/test_duration_comparison.py::test_duration_parsing[PT30S] | 6,229.00 | 211.00 | 29.52x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[-P2Y] | 3,405.00 | 1,742.00 | 1.95x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[P0.5Y] | 6,279.00 | 1,903.00 | 3.30x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[P1Y2M3DT4H5M6S] | 5,188.00 | 3,586.00 | 1.45x |
| benchmarks/test_final_comparisons.py::test_calendar_duration_formatting[P1Y2M] | 4,246.00 | 2,073.00 | 2.05x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value0] | 3,115.00 | 330.00 | 9.44x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value1] | 3,345.00 | 390.00 | 8.58x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value2] | 3,355.00 | 391.00 | 8.58x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value3] | 5,258.00 | 411.00 | 12.79x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value4] | 3,205.00 | 341.00 | 9.40x |
| benchmarks/test_final_comparisons.py::test_timedelta_formatting[value5] | 2,734.00 | 280.00 | 9.76x |
| benchmarks/test_final_comparisons.py::test_timezone_formatting[%Z] | 1,302.00 | 971.00 | 1.34x |
| benchmarks/test_final_comparisons.py::test_timezone_formatting[%h] | 1,161.00 | 951.00 | 1.22x |
| benchmarks/test_final_comparisons.py::test_timezone_formatting[%z] | 1,302.00 | 1,552.00 | 0.84x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[+01] | 2,533.00 | 2,233.00 | 1.13x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[+0530] | 2,644.00 | 2,294.00 | 1.15x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[+05:30] | 2,684.00 | 2,213.00 | 1.21x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[-08:00] | 2,674.00 | 2,223.00 | 1.20x |
| benchmarks/test_final_comparisons.py::test_timezone_parsing[Z] | 952.00 | 851.00 | 1.12x |
| benchmarks/test_time_comparison.py::test_time_parsing[09.5] | 4,857.00 | 341.00 | 14.24x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30.5] | 4,787.00 | 220.00 | 21.76x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00+05:30] | 5,859.00 | 2,353.00 | 2.49x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00.123456] | 4,077.00 | 240.00 | 16.99x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00Z] | 4,016.00 | 932.00 | 4.31x |
| benchmarks/test_time_comparison.py::test_time_parsing[09:30:00] | 4,036.00 | 201.00 | 20.08x |
| benchmarks/test_time_formatting.py::test_time_formatting[Microseconds] | 4,957.00 | 671.00 | 7.39x |
| benchmarks/test_time_formatting.py::test_time_formatting[Naive] | 8,312.00 | 671.00 | 12.39x |
| benchmarks/test_time_formatting.py::test_time_formatting[Offset] | 6,450.00 | 1,292.00 | 4.99x |
| benchmarks/test_time_formatting.py::test_time_formatting[UTC] | 5,368.00 | 1,663.00 | 3.23x |

## Summary

- Comparisons: 62
- Rust faster: 61
- Geometric mean speedup: 6.12x
- Maximum speedup: 29.52x
- Minimum speedup: 0.84x

## Environment

- system: Linux
- machine: x86_64
- python_implementation: CPython
- python_version: 3.14.2
- CPU: AMD EPYC 9V74 80-Core Processor

These results describe the recorded benchmark environment.
They are not guaranteed speedups for every workload.
