# isodate-rs

A Rust-powered ISO 8601 parser and formatter designed
for compatibility with Python's isodate library.

## Why isodate-rs?

ISO 8601 date, time and duration processing is commonly
used in APIs, data engineering, XML, JSON and software
applications.

isodate-rs accelerates these operations using Rust while
retaining familiar Python interfaces and return types.

## Features

- Calendar, ordinal and week date parsing
- Time and timezone parsing
- Datetime parsing
- Duration parsing
- ISO 8601 formatting
- Compatible Duration calendar arithmetic
- Standard Python datetime return types
- No additional Python runtime dependencies

## Installation from source

```bash
git clone --recurse-submodules https://github.com/iomkarsurve/isodate-rs.git

cd isodate-rs

python -m venv .venv
source .venv/bin/activate

python -m pip install maturin

maturin develop --release
```

Rust must be installed when building from source.

## Usage

```python
import isodate_rs as isodate

date = isodate.parse_date("2026-12-22")

time = isodate.parse_time("09:30:00Z")

datetime = isodate.parse_datetime(
    "2026-12-22T09:30:00+05:30"
)

duration = isodate.parse_duration("P1DT2H")

print(isodate.duration_isoformat(duration))
```

Output:

```text
P1DT2H
```

## Migration from isodate

Existing applications can evaluate migration by changing:

```python
import isodate
```

to:

```python
import isodate_rs as isodate
```

Applications should execute their own compatibility tests
before migrating production workloads.

## Supported functions

| Function | Supported |
|---|---|
| parse_date | Yes |
| date_isoformat | Yes |
| parse_time | Yes |
| time_isoformat | Yes |
| parse_datetime | Yes |
| datetime_isoformat | Yes |
| parse_tzinfo | Yes |
| tz_isoformat | Yes |
| parse_duration | Yes |
| duration_isoformat | Yes |
| strftime | Yes |

## Performance

See:

- [Execution time benchmarks](BENCHMARKS.md)
- [Memory benchmarks](MEMORY_BENCHMARKS.md)

Benchmark results are environment-dependent.

## Architecture

The project uses Rust, PyO3 and Chrono to accelerate
ISO 8601 parsing and formatting.

The Duration and timezone compatibility classes currently
retain upstream Python implementations to preserve their
arithmetic and object behaviour.

## Testing

Development validation includes:

- Rust compilation checks
- Python compatibility tests
- Adapted upstream isodate tests
- Comparative performance benchmarks
- Memory benchmarks

Run the tests using:

```bash
python -m pip install pytest pytest-benchmark
python -m pip install ./upstream/isodate

cargo fmt
cargo check

maturin develop --release

python -m pytest python/tests

python scripts/test_upstream.py
```

## Project status

Version 0.1.0 is an early release candidate.

Compatibility and performance validation are ongoing.

## Acknowledgements

This project is inspired by and designed for compatibility
with the original Python isodate project:

https://github.com/gweis/isodate

This is an independent project and not an official release
of the original isodate library.

## License

BSD 3-Clause.

See LICENSE and LICENSE.upstream.


## Known limitations

- Custom Decimal contexts may affect compatibility with
  fractional time parsing.
- Custom datetime subclasses may behave differently from
  the original isodate implementation.
- Exception types and messages may differ for unusual inputs.
- Calendar arithmetic and timezone compatibility classes
  currently retain upstream Python implementations.
- Native extensions may increase baseline process memory.

The project prioritises compatibility with standard Python
datetime types and commonly used ISO 8601 representations.