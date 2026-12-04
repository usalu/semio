from pathlib import Path
import json
import os
from planner_workspace import run as run_planner
import sys

fixture = next(Path("🧰️framework").glob("🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🎯️affected/🧪️tests/direct-member.json"))
case = json.loads(fixture.read_text())
for lang in ("en", "de"):
    for changed, expected, empty in [(case["changed"], case["routes"], False), ([case["empty"]], [], True), ([case["insideScanRoot"]], case["insideScanRoutes"], False), ([case["scriptDirectory"]], case["scriptRoutes"], False), (case["scriptRoutes"], case["scriptRoutes"], False)]:
        for flags in ([], ["--json"]):
            args = ["test-file", "--lang=" + lang, "--affected", "--dry-run", *flags, "--", *changed]
            observations = []
            for index, executable in enumerate(sys.argv[1:]):
                run = run_planner([executable, *args], env={**os.environ, "SEMIO_REPO_PROFILE":"1"}, capture_output=True, check=True, timeout=60)
                rows = [line for line in run.stderr.decode().splitlines() if line.startswith(("[affected]", "[betroffen]"))]
                assert len(rows) == (2 if empty else len(set(changed))) and (empty or changed == case["scriptRoutes"] or str(case["memberTests"]) in rows[0]), rows
                if flags:
                    assert [row["file"] for row in json.loads(run.stdout)["files"]] == expected
                elif empty:
                    assert run.stdout == b"\n"
                observations.append((run.stdout, rows))
                assert (b"\tcli.native.served\t" in run.stderr) == (index == 0), run.stderr[-1200:]
            assert observations[0] == observations[1]
            print(lang, flags, "empty" if empty else "member", "ok", flush=True)
