"""Compare affected test planning, including notice order and native dispatch, across processes."""
from pathlib import Path
import json
import os
from planner_workspace import run as run_planner
import sys

candidate, reference = sys.argv[1:]
domain = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file")
mixed = json.loads((domain / "🧪️tests/mixed-native.json").read_text())
for language in ("en", "de"):
    for flags in ([], ["--json"], ["--remote-only", "--json"]):
        args = ["test-file", "--lang="+language, "--affected", "--dry-run", *flags, "--", *reversed(mixed["inputs"]), mixed["inputs"][0]]
        outputs = []
        for position, executable in enumerate((candidate, reference)):
            run = run_planner([executable, *args], env={**os.environ, "SEMIO_REPO_PROFILE":"1"}, capture_output=True, timeout=60, check=True)
            lines = run.stderr.decode().splitlines()
            native = any("\tcli.native.served\t" in line and line.endswith("\ttest-file") for line in lines)
            assert native == (position == 0), (executable, native)
            notices = [line for line in lines if any(file in line for file in mixed["inputs"]) and "\t" not in line]
            assert len(notices) == len(mixed["inputs"]), notices
            outputs.append((run.stdout, notices))
        assert outputs[0] == outputs[1], outputs
        print(language, flags, "ok", flush=True)
