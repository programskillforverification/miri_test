"""Run this repository's tests with an upstream Miri checkout."""

import argparse
from pathlib import Path
import shutil
import subprocess
import sys
from contextlib import ExitStack

TESTS = Path(__file__).resolve().parents[1] / "tests"
SUITES = (
    "pass", "pass-dep", "panic", "fail", "fail-dep",
    "native-lib/pass", "native-lib/fail", "genmc/pass", "genmc/fail",
)


def test_files(suite):
    return sorted(
        path.relative_to(TESTS).as_posix()
        for path in (TESTS / suite).rglob("*.rs")
        if "auxiliary" not in path.relative_to(TESTS / suite).parts
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="Miri checkout with its toolchain configured")
    parser.add_argument("--target", help="Miri target triple")
    parser.add_argument("--features", help="Comma-separated Miri features")
    parser.add_argument("--filter", default="", help="Substring of the relative test path")
    args = parser.parse_args()

    checkout = args.checkout.resolve()
    miri = checkout / "miri"
    if not miri.is_file() or not (checkout / "tests/ui.rs").is_file():
        parser.error(f"{checkout} is not a Miri checkout")
    suites = {
        suite: [path for path in test_files(suite) if args.filter in path]
        for suite in SUITES
    }
    if not any(suites.values()):
        if args.filter:
            parser.error(f"no tests match {args.filter!r}")
        print("No supplemental tests to run.")
        return 0

    files = [
        path for path in TESTS.rglob("*")
        if path.is_file() and path != TESTS / "README.md"
    ]
    for source in files:
        destination = checkout / "tests" / source.relative_to(TESTS)
        if destination.exists() or destination.is_symlink():
            parser.error(f"supplemental file conflicts with {destination}")

    command = ["bash", str(miri), "test"]
    if args.target:
        command.extend(["--target", args.target])
    if args.features:
        command.extend(["--features", args.features])

    failed = False
    # Stage sidecar files and helpers alongside tests so relative paths match upstream.
    with ExitStack() as cleanup:
        for source in files:
            destination = checkout / "tests" / source.relative_to(TESTS)
            destination.parent.mkdir(parents=True, exist_ok=True)
            with destination.open("xb") as output:
                cleanup.callback(destination.unlink)
                with source.open("rb") as input_file:
                    shutil.copyfileobj(input_file, output)

        for suite, paths in suites.items():
            if not paths:
                continue
            print(f"Running {suite} ({len(paths)} files)", flush=True)
            filters = [f"tests/{path}" for path in paths]
            result = subprocess.run([*command, "--exact", *filters], cwd=checkout)
            failed |= result.returncode != 0
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
