"""🌳️ Compare the real public fleet tree output before and after the canonical head worker."""
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tempfile
import time

before, after, scratch, workspace = map(Path, sys.argv[1:])
env = dict(os.environ, SEMIO_REPO_PROFILE="1")
for key in list(env):
    if key.startswith("SEMIO_FLEET_NATIVE_"):
        env.pop(key)
root = tempfile.TemporaryDirectory(prefix="heads-public-", dir=scratch)
store = Path(root.name)
env.update(SEMIO_FLEET_STORE_ROOT=str(store), SEMIO_FLEET_ORIGIN="a")
now = int(time.time() * 1000)
latency = {
    "publishMs": {"p50": None, "p95": None}, "applyMs": {"p50": 1, "p95": 1},
    "samples": {"publish": 0, "apply": 1},
    "tiers": {name: {"passes": 1, "lastMs": 1, "dutyPercent": 1}
              for name in ("hot", "sweep", "file", "walk", "view")},
}
for name, view in (("a", "m alpha"), ("b", "m beta"), ("c", "m alpha")):
    physical = store / "v1" / "origins" / name
    physical.mkdir(parents=True)
    hlc = f"{now}-000001-{name}"
    value = {"version": 1, "segment": 1, "bytes": 1, "events": 1, "hlc": hlc}
    (physical / "head.json").write_text(json.dumps(value))
    digest = hashlib.sha256(view.encode()).hexdigest()
    (physical / "view.txt").write_text(view)
    attestation = {
        "version": 1, "originId": name, "groupId": "g1", "platform": "macos",
        "wallMs": now, "hlc": hlc, "sync": True, "code": "0"*64,
        "cursors": {name: {"segment": 1, "bytes": 1}}, "files": 1,
        "manifest": "1"*64, "head": None, "indexTree": None,
        "view": {"staged": 0, "modified": 1, "deleted": 0, "untracked": 0, "digest": digest},
        "guards": None, "latency": latency, "queue": {"incoming": 0},
    }
    (physical / "attest.json").write_text(json.dumps(attestation))

marker = "tool.fleet.workers.trees.heads.native"
phase = re.compile(r"tool\.fleet\.workers\.trees\.plan\.heads\s+\d+(?:\.\d+)?\s+(\d+(?:\.\d+)?)")
rows = []
for language in ("en", "de"):
    for pair in range(3):
        observed = {}
        variants = [("before", before), ("after", after)]
        for label, executable in (variants if pair % 2 == 0 else variants[::-1]):
            start = time.monotonic()
            child = subprocess.run([executable, f"--lang={language}", "fleet", "status", "--section=workers", "--json"],
                                   cwd=workspace, env=env, text=True, capture_output=True, timeout=15)
            elapsed = 1000 * (time.monotonic() - start)
            assert child.returncode == 0, (label, child.stderr, child.stdout)
            assert (marker in child.stderr) == (label == "after"), (label, child.stderr)
            report = json.loads(child.stdout)
            workers = (report.get("workers") or report["sections"]["workers"])["rows"]
            trees = {row["origin"]: row["tree"] for row in workers if row.get("tree") is not None}
            assert trees["b"]["files"] == 2 and trees["c"]["files"] == 0, (trees, workers, child.stderr)
            sample = phase.search(child.stderr)
            rows.append({"variant": label, "language": language, "pair": pair, "wallMs": elapsed,
                         "native": marker in child.stderr, "headsMs": float(sample[1]) if sample else None, "trees": trees})
            observed[label] = trees
        assert observed["before"] == observed["after"]
for label in ("before", "after"):
    selected = [row for row in rows if row["variant"] == label]
    print(json.dumps({"variant": label, "medianWallMs": statistics.median(row["wallMs"] for row in selected),
                      "medianHeadsMs": statistics.median(row["headsMs"] for row in selected if row["headsMs"] is not None)}))
print(json.dumps(rows, ensure_ascii=False))
if os.environ.get("SEMIO_PROOF_BATCHED_FLEET_HEADS") == "1":
    bench = Path(__file__).with_name("measure-fleet-published-heads-same-subject.mjs")
    subprocess.run([os.environ["SEMIO_TOOL_BUN"], bench, after, store, "7"], cwd=workspace, env=env, check=True, timeout=100)
    physical_head = store / "v1" / "origins" / "b" / "head.json"
    previous = physical_head.read_bytes()
    physical_head.write_text('{"version":1,"invalid":true}')
    for language in ("en", "de"):
        results = []
        for executable in (before, after):
            command = [executable, f"--lang={language}", "fleet", "status", "--section=workers", "--json"]
            child = subprocess.run(command, cwd=workspace, env=env, capture_output=True, text=True, timeout=15)
            assert child.returncode == 0 and marker not in child.stderr, (language, child.returncode, child.stderr)
            report = json.loads(child.stdout)
            workers = (report.get("workers") or report["sections"]["workers"])["rows"]
            assert {row["origin"] for row in workers} >= {"a", "b", "c"}, workers
            assert not any(row.get("tree") is not None for row in workers), workers
            results.append([row["origin"] for row in workers])
        assert results[0] == results[1]
    physical_head.write_bytes(previous)
    no_reference = subprocess.run([after, "--lang=en", "fleet", "status", "--section=workers", "--json"],
                                  cwd=workspace, env={**env, "SEMIO_FLEET_ORIGIN":"outside"},
                                  capture_output=True, text=True, timeout=7)
    assert no_reference.returncode == 0 and marker not in no_reference.stderr, no_reference.stderr
    report = json.loads(no_reference.stdout)
    assert (report.get("workers") or report["sections"]["workers"])["rows"]
    print(json.dumps({"malformedHeadFallback":"both languages preserve readiness and the retained invalid-tree outcome",
                      "absentReference":"worker completes without a native head request"}))
