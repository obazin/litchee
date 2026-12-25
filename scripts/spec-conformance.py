#!/usr/bin/env python3
"""Decode every example of the vendored Lichess spec with the crate's types.

Converts reference/lichess-api/doc/specs/examples/*.json.yaml to JSON in a
temporary directory, then runs tests/spec_conformance.rs on them. The test
fails when an example does not decode, when a documented field is dropped, or
when an example is not mapped to a type. Needs PyYAML and the submodule; both
come with the dev shell and `git submodule update --init`.
"""

import json
import os
import pathlib
import subprocess
import sys
import tempfile

import yaml

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "reference/lichess-api/doc/specs/examples"
SUFFIX = ".json.yaml"


def main() -> int:
    sources = sorted(EXAMPLES.glob(f"*{SUFFIX}"))
    if not sources:
        print("no spec examples: run `git submodule update --init`", file=sys.stderr)
        return 2
    with tempfile.TemporaryDirectory() as directory:
        for source in sources:
            example = yaml.safe_load(source.read_text(encoding="utf-8")).get("value")
            target = pathlib.Path(directory) / f"{source.name.removesuffix(SUFFIX)}.json"
            target.write_text(json.dumps(example, default=str), encoding="utf-8")
        command = ["cargo", "test", "--all-features", "--test", "spec_conformance"]
        return subprocess.run(
            [*command, "--", "--ignored", "--nocapture"],
            cwd=ROOT,
            env={**os.environ, "SPEC_EXAMPLES": directory},
            check=False,
        ).returncode


if __name__ == "__main__":
    sys.exit(main())
