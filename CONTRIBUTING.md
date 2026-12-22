# Contributing to isodate-rs

Contributions, bug reports and performance improvements
are welcome.

## Development setup

```bash
git clone --recurse-submodules https://github.com/iomkarsurve/isodate-rs.git

cd isodate-rs

python -m venv .venv
source .venv/bin/activate

python -m pip install maturin pytest pytest-benchmark
python -m pip install ./upstream/isodate

maturin develop --release
```

## Before submitting changes

Run:

```bash
cargo fmt
cargo check

maturin develop --release

python -m pytest python/tests
python scripts/test_upstream.py
```

## Compatibility

Preserving the behaviour of the upstream isodate public
API is a primary project objective.

New parser or formatter changes should include
compatibility tests where relevant.

## Performance

Performance changes should include reproducible
benchmark measurements.

## Licensing

Contributions are made under the BSD 3-Clause license.