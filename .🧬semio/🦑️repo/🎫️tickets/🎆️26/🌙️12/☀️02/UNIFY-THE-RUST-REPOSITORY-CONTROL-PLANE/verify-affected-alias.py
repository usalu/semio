"""Compare the public test alias to its declared canonical command and the preceding public binary."""
from pathlib import Path
import json
import os
from planner_workspace import run as run_planner
import sys

modules=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
rows=json.loads((modules/"⌨️cli/🧫️fixtures/🚪️entrypoint/affected-alias.json").read_text())
files=json.loads((modules/"📚️library/🏗️build/🔬️test-file/🧪️tests/mixed-native.json").read_text())["inputs"]
for row in rows:
    answers=[]
    for index,binary in enumerate(sys.argv[1:]):
        env={**os.environ,"SEMIO_REPO_PROFILE":"1","SEMIO_LANGUAGE":"en"}
        run=run_planner([binary,*row["args"],"--",*files],env=env,capture_output=True,timeout=60,check=True)
        lines=run.stderr.decode().splitlines()
        native=any("\tcli.native.served\t" in line and line.endswith("\t"+row["owner"]) for line in lines)
        assert native == (index==0), (binary,row)
        notices=[line for line in lines if line.startswith(("[affected]","[betroffen]"))]
        assert len(notices)==len(files), notices
        answers.append((run.stdout,notices))
    assert answers[0]==answers[1],row
    print(row["args"],"ok",flush=True)

fixture = next(modules.glob("*library/*build/*test-file/*affected/*tests/direct-member.json"))
directory = json.loads(fixture.read_text())["empty"]
for language in ("en", "de"):
    env = {**os.environ, "SEMIO_LANGUAGE": language, "SEMIO_SOURCE_SNAPSHOT_MODE": "off"}
    changed = Path(directory)
    cwd, operand = (Path.cwd() / changed.parent, changed.name) if language == "de" else (Path.cwd(), directory)
    capture = lambda args: run_planner([sys.argv[1], *args], cwd=cwd, env=env, text=True, capture_output=True, timeout=90)
    canonical = capture(["test-file", "--affected", "--json", "--", operand])
    assert canonical.returncode == 0, canonical.stderr
    alias = capture(["test", "--json", "--", operand])
    assert alias.returncode == 0, alias.stderr
    def stable_report(result):
        report = json.loads(result.stdout)
        assert report.pop("seconds") >= 0
        assert report["status"] == "passed" and report["files"] == []
        return report
    assert stable_report(alias) == stable_report(canonical)
    notices = lambda result: [line for line in result.stderr.splitlines() if line.startswith(("[affected]", "[betroffen]"))]
    assert notices(alias) and notices(alias) == notices(canonical)
    print(language, "file-only execution alias", flush=True)
