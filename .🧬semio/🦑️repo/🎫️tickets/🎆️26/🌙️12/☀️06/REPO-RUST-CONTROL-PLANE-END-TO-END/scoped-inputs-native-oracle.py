"""📐 Compare old native task-input bytes for a physically pinned owner with and without graph context."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

library = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build")
fixture = json.loads((library / "🕸️graph/🔍️projection/🧪️tests/scoped-task-inputs.json").read_text())["live"]
directory = Path(".cache/b/g/m/generations")
sha = lambda bytes: hashlib.sha256(bytes).hexdigest()
before = (directory / "current.json").read_bytes()
assert sha(before) == fixture["head"]
manifest = (directory / "m" / (fixture["manifest"] + ".json")).read_bytes()
assert sha(manifest) == fixture["manifest"]
manifest = json.loads(manifest)
assembly = manifest["assembly"]
assert assembly["sha256"] == fixture["assembly"]
name = fixture["owner"]
target = fixture["target"]
record = assembly["projectFrames"][name]
assert record["sha256"] == fixture["frame"]

def read(file, row):
    file.seek(row["offset"])
    raw = file.read(row["length"])
    assert len(raw) == row["length"] and sha(raw) == row["sha256"]
    return json.loads(raw)

with (directory / "o" / (fixture["assembly"] + ".graph")).open("rb") as file:
    member, tail = read(file, record), read(file, assembly["end"])
assert member["name"] == name and member["fragment"] == manifest["owners"][name]["fragment"]
owner = member["project"]
task = owner["targets"][target]
assert all(isinstance(value, str) and value.startswith("{projectRoot}/") for value in task["inputs"])
selected = {key: task[key] for key in ["configurations","continuous","defaultConfiguration","dependsOn","inputs"] if key in task}
selected["execution"] = {"command": None} if task["execution"].get("command") else {}
project = {key: owner[key] for key in ["root","tags","namedInputs"] if key in owner}
project["targets"] = {target: selected}
other_owners = {name: {"root": row["root"], "targets": {}} for name, row in manifest["owners"].items()
    if row["kind"] == "project"}
identity = ":".join((name, target, fixture["configuration"]))
held = str(Path(sys.argv[1]).resolve(strict=True))
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_ADMITTED_GRAPH_WORKER="1", SEMIO_ADMITTED_TASK_INPUTS="1")
for key in ["SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_RUNTIME", "SEMIO_REPO_SEAL"]:
    environment.pop(key, None)

def project_inputs(projects, dependencies, groups):
    graph = {"version":1,"projects":projects,"dependencies":dependencies,"namedInputs":groups}
    wire = {"version":1,"operation":"task-inputs","graph":graph,
        "request":{"target":identity,"projectOrder":list(projects),"targetOrder":[target]}}
    result = subprocess.run([held, "--project-build-graph-v1"], input=json.dumps(wire, ensure_ascii=False),
        capture_output=True, text=True, env=environment, timeout=30)
    assert result.returncode == 0, (len(json.dumps(wire)), result.returncode, result.stderr)
    return json.loads(result.stdout)["document"]

narrow = project_inputs({name: project}, [], {})
wider = project_inputs({**other_owners, name: project}, [
    {"source": row["source"], "target": row["target"]} for row in tail["dependencies"]
    if name in (row["source"], row["target"])
], tail["namedInputs"])
assert narrow == wider
assert json.loads(narrow) == fixture["expected"]
assert (directory / "current.json").read_bytes() == before
print(narrow)
