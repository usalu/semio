import hashlib
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
workspace = Path.cwd()
build_stream, manifest, recorded_run = map(Path, sys.argv[1:])
manifest = manifest.resolve()
recorded_run = recorded_run.resolve()

def rows(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line]

def matches_hash(path, digest):
    return hashlib.sha256(path.read_bytes()).hexdigest().startswith(digest)

def equal_json(left, right):
    if type(left) is not type(right):
        return type(left) in (int, float) and type(right) in (int, float) and left == right
    if isinstance(left, dict):
        return left.keys() == right.keys() and all(equal_json(value, right[key]) for key, value in left.items())
    if isinstance(left, list):
        return len(left) == len(right) and all(equal_json(a, b) for a, b in zip(left, right))
    return left == right

plan_path, = (recorded_run / "work").glob("*subject-rust/📋️plan.json")
oracle_path, = (recorded_run / "results").glob("*oracle-python/📤️results.jsonl")
plan = json.loads(plan_path.read_bytes())
assert plan["implementation"] == "rust" and plan["role"] == "subject"
assert plan["comparison"] == "ordered-json-v1"
assert matches_hash(workspace / plan["featurePath"], plan["featureHash"])
for fixture in plan["inputs"]:
    assert matches_hash(workspace / fixture["path"], fixture["digest"]), fixture["uri"]

artifact = None
compiler_success = False
for line in build_stream.open():
    if not line.startswith("{"):
        continue
    entry = json.loads(line)
    if entry.get("reason") == "build-finished":
        compiler_success = entry.get("success") is True
    if entry.get("reason") == "compiler-artifact" and entry.get("executable"):
        if Path(entry["manifest_path"]).resolve() == manifest and entry["target"]["name"] == "host":
            artifact = entry["executable"]
assert compiler_success and artifact, "Rust subject host did not finish compiling"

work = ticket / "🗑️generated/direct-parity"
work.mkdir(parents=True, exist_ok=True)
plan_path = work / "plan.json"
results = work / "results.jsonl"
plan.update(workDir=str(work), outputDir=str(work), artifactDir=str(work), resultsPath=str(results))
plan_path.write_text(json.dumps(plan))
status = subprocess.run(["repo", "capacity", "run", "--memory=768", "--", artifact, "--plan", str(plan_path), "--out", str(results)])
if status.returncode != 0:
    raise SystemExit(status.returncode)

subject_rows, oracle_rows = rows(results), rows(oracle_path)
subject = {row["scenario"]: row for row in subject_rows}
oracle = {row["scenario"]: row for row in oracle_rows}
expected = {row["id"] for row in plan["scenarios"]}
assert len(subject_rows) == len(oracle_rows) == len(expected) == 47
assert set(subject) == set(oracle) == expected
assert all(row["featureHash"] == plan["featureHash"] for row in subject_rows + oracle_rows)
mismatches = [name for name in sorted(expected)
              if subject[name]["status"] != "passed" or oracle[name]["status"] != "passed"
              or not equal_json(subject[name]["output"]["projection"], oracle[name]["output"]["projection"])]
for name in mismatches:
    print(name, subject[name]["status"], oracle[name]["status"])
assert not mismatches, f"{len(mismatches)} Rust/Python projection mismatches"
print(f"{len(expected)} Raster Rust projections exactly match the independent Python oracle.")
