import json
import math
import re
import sys

from collections import defaultdict
from pathlib import Path


source = Path(sys.argv[1])
destination = Path(sys.argv[2])

data = json.loads(source.read_text())

groups = defaultdict(dict)


for benchmark in data["benchmarks"]:

    name = benchmark.get("fullname", benchmark["name"])

    if not re.search(r"-(Python|Rust)\]$", name):
        continue

    implementation = (
        "Rust" if name.endswith("-Rust]") else "Python"
    )

    case = re.sub(
        r"-(Python|Rust)\]$",
        "]",
        name,
    )

    if implementation in groups[case]:
        raise ValueError(f"Duplicate benchmark: {name}")

    groups[case][implementation] = (
        benchmark["stats"]["median"] * 1_000_000_000
    )


lines = [
    "# Performance benchmarks",
    "",
    "Execution times are median nanoseconds per operation.",
    "",
    "| Benchmark | Python (ns) | Rust (ns) | Speedup |",
    "|---|---:|---:|---:|",
]

speedups = []


for name, values in sorted(groups.items()):

    if "Python" not in values or "Rust" not in values:
        raise ValueError(f"Incomplete benchmark pair: {name}")

    python_ns = values["Python"]
    rust_ns = values["Rust"]

    if rust_ns <= 0 or python_ns <= 0:
        continue

    speedup = python_ns / rust_ns

    speedups.append(speedup)

    name = name.replace("|", "\\|")

    lines.append(
        f"| {name} | {python_ns:,.2f} | "
        f"{rust_ns:,.2f} | {speedup:.2f}x |"
    )


if not speedups:
    raise SystemExit("No matching benchmark pairs found.")


geometric_mean = math.exp(
    sum(math.log(value) for value in speedups)
    / len(speedups)
)

lines += [
    "",
    "## Summary",
    "",
    f"- Comparisons: {len(speedups)}",
    f"- Rust faster: {sum(x > 1 for x in speedups)}",
    f"- Geometric mean speedup: {geometric_mean:.2f}x",
    f"- Maximum speedup: {max(speedups):.2f}x",
    f"- Minimum speedup: {min(speedups):.2f}x",
    "",
    "## Environment",
    "",
]

machine = data.get("machine_info", {})

for key in [
    "system",
    "machine",
    "python_implementation",
    "python_version",
]:
    if key in machine:
        lines.append(f"- {key}: {machine[key]}")

cpu = machine.get("cpu", {})

if isinstance(cpu, dict) and cpu.get("brand_raw"):
    lines.append(f"- CPU: {cpu['brand_raw']}")

lines.extend([
    "",
    "These results describe the recorded benchmark environment.",
    "They are not guaranteed speedups for every workload.",
])

destination.write_text(
    "\n".join(lines) + "\n",
    encoding="utf-8",
)

print("Report generated:", destination)