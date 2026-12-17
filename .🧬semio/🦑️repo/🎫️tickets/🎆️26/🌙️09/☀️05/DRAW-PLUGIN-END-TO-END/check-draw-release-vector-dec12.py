"""🧾 Compare the Draw candidate's guards and proposed bodies with captured coordinator content."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


def digest(body):
    return hashlib.sha256(body).hexdigest()


def source_rows(archive, manifest):
    rows = manifest["entries"].copy()
    for event in sorted(manifest["matches"], key=lambda row: row["hlc"]):
        rows[event["path"]] = event
    for path, row in rows.items():
        if row["operation"] == "put":
            body = archive.read("peer/" + row["sha256"])
            if len(body) != row["bytes"] or digest(body) != row["sha256"]:
                raise ValueError(f"Unverified coordinator bytes for {path}")
    return rows


def stage_rows(archive, peer):
    manifest = json.loads(archive.read("stage.json"))
    if manifest["deletes"]:
        raise ValueError("This candidate accepts only replacements and new files")
    if len(archive.namelist()) != len(set(archive.namelist())):
        raise ValueError("Duplicate archive entry")
    actual_paths = {name.removeprefix("tree/") for name in archive.namelist() if name.startswith("tree/")}
    if actual_paths != set(manifest["bases"]):
        raise ValueError("Manifest and archive paths differ")
    for path, base in manifest["bases"].items():
        proposed = digest(archive.read("tree/" + path))
        row = peer.get(path)
        authoritative = row["sha256"] if row and row["operation"] == "put" else None
        state = "already-present" if proposed == authoritative else "agrees" if base == authoritative else "needs-reconciliation"
        yield path, dict(stage=manifest["id"], base=base, proposed=proposed, peer=authoritative, state=state)


incoming, *stages, destination = map(Path, sys.argv[1:])
with zipfile.ZipFile(incoming) as coordinator:
    captured = json.loads(coordinator.read("manifest.json"))
    peer = source_rows(coordinator, captured)
report = {}
for stage in stages:
    with zipfile.ZipFile(stage) as archive:
        for path, change in stage_rows(archive, peer):
            if path in report or path not in captured["live"]:
                raise ValueError(f"Uncaptured or duplicate candidate path {path}")
            report[path] = change
if set(report) != set(captured["live"]):
    raise ValueError("Capture was incomplete for this set of stages")
with destination.open("x") as stream:
    json.dump(dict(snapshot=captured["snapshot"], eventCount=captured["eventCount"], paths=report), stream, ensure_ascii=False, indent=2)
counts = {state: sum(row["state"] == state for row in report.values()) for state in ("agrees", "already-present", "needs-reconciliation")}
print(json.dumps(counts))
for path, row in report.items():
    if row["state"] == "needs-reconciliation":
        print(path, row["base"], row["peer"])
