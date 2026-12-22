"""Compare peak process memory on Linux."""

import importlib
import json
import resource
import statistics
import subprocess
import sys


CASES = [
    ("parse_date", "2026-12-22"),
    ("parse_time", "09:30:00Z"),
    ("parse_datetime", "2026-12-22T09:30:00"),
    ("parse_duration", "PT30S"),
    ("parse_duration", "P1Y2M3DT4H5M6S"),
]

COUNT = 50_000
REPEAT = 3


def worker(module, function, value):

    package = importlib.import_module(module)
    parser = getattr(package, function)

    baseline = resource.getrusage(
        resource.RUSAGE_SELF
    ).ru_maxrss

    results = [
        parser(value)
        for _ in range(COUNT)
    ]

    peak = resource.getrusage(
        resource.RUSAGE_SELF
    ).ru_maxrss

    assert len(results) == COUNT

    print(json.dumps({
        "peak_mib": peak / 1024,
        "additional_peak_mib": (peak - baseline) / 1024,
    }))


def main():

    lines = [
        "# Memory benchmarks",
        "",
        f"Objects retained per workload: {COUNT:,}",
        f"Independent runs per implementation: {REPEAT}",
        "",
        "| Workload | Python peak MiB | Rust peak MiB | Change |",
        "|---|---:|---:|---:|",
    ]

    for function, value in CASES:

        measurements = {}

        for module in ["isodate", "isodate_rs"]:

            samples = []

            for _ in range(REPEAT):

                output = subprocess.check_output(
                    [
                        sys.executable,
                        __file__,
                        "--worker",
                        module,
                        function,
                        value,
                    ],
                    text=True,
                )

                samples.append(json.loads(output))

            measurements[module] = statistics.median(
                sample["peak_mib"]
                for sample in samples
            )

        python_memory = measurements["isodate"]
        rust_memory = measurements["isodate_rs"]

        change = (
            (rust_memory - python_memory)
            / python_memory
        ) * 100

        lines.append(
            f"| {value} | "
            f"{python_memory:.2f} | "
            f"{rust_memory:.2f} | "
            f"{change:+.2f}% |"
        )

    lines.extend([
        "",
        "Measurements use peak process RSS.",
        "Negative changes indicate lower peak memory.",
        "Results include interpreter and library overhead.",
    ])

    print("\n".join(lines))


if __name__ == "__main__":

    if sys.platform != "linux":
        raise SystemExit("Run this benchmark on Linux.")

    if len(sys.argv) > 1 and sys.argv[1] == "--worker":
        worker(*sys.argv[2:])
    else:
        main()