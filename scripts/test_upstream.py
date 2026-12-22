"""Run upstream isodate tests against isodate-rs."""

import re
import subprocess
import sys
import tempfile

from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]

UPSTREAM = ROOT / "upstream" / "isodate" / "tests"


def main():

    files = sorted(UPSTREAM.glob("test_*.py"))

    if not files:
        raise SystemExit(
            "Upstream tests missing. Run "
            "git submodule update --init --recursive"
        )

    with tempfile.TemporaryDirectory(
        prefix="isodate-rs-upstream-"
    ) as directory:

        target = Path(directory)

        for source in files:

            content = source.read_text(encoding="utf-8")

            # Only adapt the package namespace, including
            # imports and the expected Duration repr.
            content = re.sub(
                r"\bisodate\b",
                "isodate_rs",
                content,
            )

            destination = target / source.name

            destination.write_text(
                content,
                encoding="utf-8",
            )

            print("Adapted:", source.name)

        result = subprocess.run(
            [
                sys.executable,
                "-m",
                "pytest",
                str(target),
                "--import-mode=importlib",
                "-v",
                *sys.argv[1:],
            ],
            cwd=ROOT,
        )

        return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())