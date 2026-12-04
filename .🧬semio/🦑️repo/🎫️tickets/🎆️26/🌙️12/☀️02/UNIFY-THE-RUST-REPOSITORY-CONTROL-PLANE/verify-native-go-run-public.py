"""🧪 Exercise native Go DAG cancellation and warm lookup under the real repository launcher."""
import json
import os
from pathlib import Path
import selectors
import subprocess
import sys
import time

root = Path.cwd()
frontend, store, work = map(Path, sys.argv[1:4])
mode = sys.argv[4]
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1")
if environment.get("SEMIO_NATIVE_GO_TEST_PATH"):
    environment["PATH"] = environment["SEMIO_NATIVE_GO_TEST_PATH"]

domain = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
work.mkdir(parents=True, exist_ok=True)
common = [frontend, "units", "run", "--for=go", "--receipts", store, "--json"]
if mode == "warm":
    scope = domain / "🧾️yaml/📦️packages/🐹️go"
    command = [*common, "--root", scope, "--only", "go:github.com/usalu/semio/repo/yaml"]
    samples = []
    for index in range(5):
        start = time.monotonic()
        result = subprocess.run(command, env=environment, capture_output=True, timeout=15, check=True)
        samples.append(round((time.monotonic() - start) * 1000))
        (work / f"warm-{index}.log").write_bytes(result.stderr)
        output = json.loads(result.stdout)
        assert output["hit"] == 1 and output["ran"] == 0 and output["units"][0]["milliseconds"] == 0, output
        assert b"units.native-go-run.served" in result.stderr, result.stderr
        assert b"registered-tool" not in result.stderr and b"door.load" not in result.stderr, result.stderr
    print(json.dumps({"warmMilliseconds": samples, "unit": output["units"][0]["id"], "key": output["units"][0]["key"]}))
elif mode == "cancel":
    fixture = json.loads((domain / "📚️library/🏗️build/🧩️units/🐹️go/🏃️execution/🧪️tests/🔁️run.json").read_text())
    scope = work / "s"
    for filename, body in fixture["files"].items():
        target = scope / filename
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(body)
    report = work / "report.json"
    report.write_text("previous report")
    receipts = {path.relative_to(store) for path in store.glob("receipts/*/*.json")}
    child = subprocess.Popen([*common, "--root", scope, "--file", report, "--concurrency", "2"],
                             env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    assert child.stderr is not None
    detector = selectors.DefaultSelector()
    detector.register(child.stderr, selectors.EVENT_READ)
    notes = b""
    until = time.monotonic() + 10
    marker = b"units.native-go-exec.registered-tool\tverb=tool"
    try:
        while notes.count(marker) < 2 and time.monotonic() < until:
            if detector.select(0.5):
                row = os.read(child.stderr.fileno(), 4096)
                if not row:
                    break
                notes += row
        child.terminate()
        _, tail = child.communicate(timeout=10)
        notes += tail
        (work / "cancel.log").write_bytes(notes)
        assert notes.count(marker) == 2, notes
        assert child.returncode == 130, (child.returncode, notes)
        assert report.read_text() == "previous report"
        assert {path.relative_to(store) for path in store.glob("receipts/*/*.json")} == receipts
        print(json.dumps({"started": 2, "exit": child.returncode, "priorReportAndReceiptsPreserved": True}))
    finally:
        detector.close()
        if child.poll() is None:
            child.kill()
            child.communicate(timeout=5)
else:
    raise ValueError(mode)
