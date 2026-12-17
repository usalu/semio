"""🧾 Compare peer and native candidate lockfiles by exact package identity."""

from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import json
import sys
import tomllib


def packages(raw):
    data = tomllib.loads(raw.decode())
    assert data["version"] == 4
    rows = {}
    for value in data["package"]:
        key = (value["name"], value["version"], value.get("source", "workspace"))
        if key in rows:
            raise ValueError(f"Duplicate Cargo package identity: {key}")
        rows[key] = value
    return rows


def diff(before, after):
    return ({
        "added": sorted(after.keys() - before.keys()),
        "removed": sorted(before.keys() - after.keys()),
        "changed": [{"id": key, "before": before[key], "after": after[key]}
                    for key in sorted(before.keys() & after.keys()) if before[key] != after[key]],
    })


report, archive_path, stage, ancestry_path, output = map(Path, sys.argv[1:])
cut = json.loads(report.read_text())
ancestry = json.loads(ancestry_path.read_text())["rows"]
results = []
with ZipFile(archive_path) as archive:
    for row in cut["items"]:
        name = row["path"]
        if not name.endswith("Cargo.lock") or row["state"] != "compare-before-landing":
            continue
        remote = archive.read(row["snapshot"]["sha256"])
        live = Path(name).read_bytes()
        candidate = (stage / "tree" / name).read_bytes()
        for value, expected in ((remote, row["snapshot"]["sha256"]), (live, row["liveSha256"]),
                                (candidate, row["stageSha256"])):
            if sha256(value).hexdigest() != expected:
                raise ValueError(f"Lockfile changed after capture: {name}")
        ours, theirs, draft = map(packages, (live, remote, candidate))
        native_change, coordinator_change = diff(ours, draft), diff(ours, theirs)
        results.append({"path": name, "replicaRecord": ancestry.get(name), "nativeDelta": native_change,
                        "coordinatorDifference": coordinator_change, "packages": [len(ours), len(theirs), len(draft)]})
with output.open("x", encoding="utf-8") as file:
    json.dump(results, file, ensure_ascii=False, indent=2)
for row in results:
    print(row["path"])
    for key in ("nativeDelta", "coordinatorDifference"):
        print(key, {kind: len(values) for kind, values in row[key].items()})
    print(row["replicaRecord"])
