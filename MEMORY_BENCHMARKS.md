# Memory benchmarks

Objects retained per workload: 50,000
Independent runs per implementation: 3

| Workload | Python peak MiB | Rust peak MiB | Change |
|---|---:|---:|---:|
| 2026-12-22 | 16.25 | 21.71 | +33.63% |
| 09:30:00Z | 17.00 | 22.38 | +31.62% |
| 2026-12-22T09:30:00 | 17.12 | 22.34 | +30.47% |
| PT30S | 16.98 | 22.35 | +31.63% |
| P1Y2M3DT4H5M6S | 33.88 | 39.12 | +15.50% |

Measurements use peak process RSS.
Negative changes indicate lower peak memory.
Results include interpreter and library overhead.
