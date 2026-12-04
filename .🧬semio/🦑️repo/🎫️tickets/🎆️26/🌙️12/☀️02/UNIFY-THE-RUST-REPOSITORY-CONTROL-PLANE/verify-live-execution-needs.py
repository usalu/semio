"""🧪 Compare release and native dry-run routing when a checkout changes execution needs."""
import json
import os
from pathlib import Path
import subprocess
import sys
from planner_workspace import mutable_candidate, TEST_OWNER

baseline, candidate = [Path(arg).resolve(strict=True) for arg in sys.argv[1:]]
environment = {**os.environ, "SEMIO_REPO_PROFILE": "1", "SEMIO_SOURCE_SNAPSHOT_MODE": "off"}
fixture_path = TEST_OWNER / "🎯️affected/🧪️tests/direct-member.json"
with mutable_candidate([fixture_path]) as root:
    assert root is not None
    policy = root / TEST_OWNER / "🔣️.json"
    doc = json.loads(policy.read_bytes())
    probe = root / "probe.ts"
    probe.write_text('import { test } from "bun:test"; test("checkout probe",()=>{});')
    def call(binary, language):
        proc = subprocess.run([binary, "--repo", root, "test-file", "--dry-run", "--json",
                               "--lang=" + language, probe], cwd=root, env=environment,
                              capture_output=True, timeout=30)
        native = any(b"\tcli.native.served\t" in line and line.endswith(b"\ttest-file") for line in proc.stderr.splitlines())
        return proc, native
    expected = {}
    for language in ("en", "de"):
        proc, native = call(baseline, language)
        assert proc.returncode == 0 and native, proc.stderr[-1000:]
        assert json.loads(proc.stdout)["files"][0]["file"] == "probe.ts"
        expected[language] = proc.stdout
    fixture = json.loads((root / fixture_path).read_bytes())
    (root / fixture["empty"]).mkdir(parents=True, exist_ok=True)
    rows = doc["needs"]["files"]
    stale = [r for r in rows if "📸️snapshot/🧭️closure/🧪️tests/" in r["file"]]
    assert len(stale) <= 1
    if stale:
        rows.remove(stale[0])
    rows.append({"file":"probe.ts", "conditions":["tracked-checkout"]})
    policy.write_text(json.dumps(doc, ensure_ascii=False))
    for language in ("en", "de"):
        proc, native = call(candidate, language)
        assert proc.returncode == 0 and native, proc.stderr[-1000:]
        assert proc.stdout == expected[language]
        print(language, "edited execution requirements, unchanged verified plan, native")
        empty = subprocess.run([candidate, "--repo", root, "test-file", "--affected", "--json", "--bail",
                                "--lang=" + language, "--", fixture["empty"]], cwd=root, env=environment,
                               capture_output=True, timeout=30)
        assert any(b"\tcli.native.served\t" in line and line.endswith(b"\ttest-file")
                   for line in empty.stderr.splitlines()), empty.stderr[-1000:]
        assert empty.returncode == 0 and json.loads(empty.stdout) == fixture["emptyRun"]
        print(language, "edited execution requirements, verified empty execution, native")
    selected = root / "nonempty-test"
    selected.mkdir()
    (selected / "sample_test.go").write_text("package sample\n")
    proc = subprocess.run([candidate, "--repo", root, "test-file", "--affected", "--json", "--", selected],
                          cwd=root, env=environment, capture_output=True, timeout=30)
    assert proc.returncode != 0 and not proc.stdout, (proc.returncode, proc.stdout)
    assert b"door.runtime" in proc.stderr and b"script.ts" in proc.stderr, proc.stderr[-1000:]
    print("directory selecting a test delegated to execution")
