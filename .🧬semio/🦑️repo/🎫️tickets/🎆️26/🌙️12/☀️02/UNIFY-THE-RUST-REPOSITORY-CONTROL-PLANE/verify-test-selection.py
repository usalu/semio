"""Refuse explicit unknown selectors before dispatching any runner in an isolated workspace."""
from pathlib import Path
import json
import os
from planner_workspace import run as run_planner
import sys
import tempfile

binary = Path(sys.argv[1]).resolve()
generated = Path(__file__).parent / "🗑️generated"
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
fixture = next(modules.glob("*cli/*tests/*fixtures/*test-verb*/*.json"))
vectors = json.loads(fixture.read_text())["vectors"]
with tempfile.TemporaryDirectory(dir=generated) as directory:
    root = Path(directory).resolve()
    for language in ("en", "de"):
        env = {**os.environ, "SEMIO_LANGUAGE": language, "SEMIO_SOURCE_SNAPSHOT_MODE": "off"}
        def response(args, cwd, prefix):
            result = run_planner([binary, *prefix, *args], cwd=cwd, env=env, capture_output=True, timeout=30)
            return result.returncode, result.stdout, result.stderr
        for cwd, prefix in [(root, ["--repo", root]), (Path.cwd(), [])]:
            canonical = response(["test-file", "--affected", "--"], cwd, prefix)
            assert canonical[0] == 2 and not canonical[1] and canonical[2]
            assert response(["test", "--"], cwd, prefix) == canonical
        print(language, "explicit empty operand list refused", flush=True)
    refused = [row for row in vectors if any(problem.startswith("unknown test selector: ") for problem in row["problems"])]
    assert len(refused) >= 3
    for row in refused:
        args = row["operands"]
        for language, message in row["errors"].items():
            run = run_planner([binary, "--repo", root, "test", "--lang="+language, "--", *args], cwd=root,
                env={**os.environ, "SEMIO_LANGUAGE": language}, text=True, capture_output=True, timeout=30)
            output = run.stdout + run.stderr
            assert run.returncode and message in output, (args, run.returncode, output)
            assert "Running: " not in output, (args, output)
            print("refused before dispatch", language, args)
