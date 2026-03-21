#!/usr/bin/env python3

import json
import subprocess
import sys
from pathlib import Path

from jsonschema import Draft202012Validator


def load_json(path: Path) -> object:
    return json.loads(path.read_text(encoding="utf-8"))


def validate_report(name: str, payload: object, validator: Draft202012Validator) -> None:
    errors = sorted(validator.iter_errors(payload), key=lambda error: list(error.absolute_path))
    if errors:
        formatted = "; ".join(error.message for error in errors)
        raise SystemExit(f"{name} is not valid against report.schema.json: {formatted}")


def main() -> int:
    repo_root = Path(__file__).resolve().parents[1]
    schema = load_json(repo_root / "tests/fixtures/report.schema.json")
    validator = Draft202012Validator(schema)

    snapshot = load_json(repo_root / "tests/fixtures/expected/sample_project_report.json")
    validate_report("snapshot report", snapshot, validator)

    command = [
        "cargo",
        "+stable",
        "run",
        "-p",
        "fp_checker_cli",
        "--",
        "check",
        "tests/fixtures/sample_project",
        "--format",
        "json",
    ]
    result = subprocess.run(
        command,
        cwd=repo_root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in {0, 1}:
        sys.stderr.write(result.stderr)
        raise SystemExit(f"schema validation command failed with exit code {result.returncode}")

    generated = json.loads(result.stdout)
    validate_report("generated report", generated, validator)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
