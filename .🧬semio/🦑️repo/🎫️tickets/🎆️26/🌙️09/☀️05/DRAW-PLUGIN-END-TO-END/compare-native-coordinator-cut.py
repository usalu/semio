"""🔎 Compare staged Draw source with a coordinator snapshot without applying it."""

import hashlib
import json
import sys
from collections import Counter
from pathlib import Path


class SnapshotCursor:
    def __init__(self, stream):
        self.stream = stream
        self.buffer = ""
        self.position = 0
        self.decoder = json.JSONDecoder()

    def refill(self):
        incoming = self.stream.read(256 * 1024)
        self.buffer = self.buffer[self.position:] + incoming
        self.position = 0
        return bool(incoming)

    def require(self, value):
        while len(self.buffer) - self.position < len(value) and self.refill():
            pass
        if not self.buffer.startswith(value, self.position):
            raise ValueError(f"Unexpected snapshot framing around {self.buffer[self.position:self.position + 40]!r}")
        self.position += len(value)

    def read(self):
        while True:
            try:
                value, after = self.decoder.raw_decode(self.buffer, self.position)
            except json.JSONDecodeError:
                if not self.refill() or len(self.buffer) > 1024 * 1024:
                    raise
            else:
                self.position = after
                return value

    def next_character(self):
        if self.position == len(self.buffer):
            self.refill()
        return self.buffer[self.position:self.position + 1]


def snapshot_entries(snapshot, wanted):
    picked = {}
    count = 0
    with snapshot.open(encoding="utf-8") as stream:
        cursor = SnapshotCursor(stream)
        cursor.require('{"version":1,"hlc":')
        hlc = cursor.read()
        if hlc != snapshot.stem:
            raise ValueError("Snapshot filename and HLC disagree")
        cursor.require(',"manifest":{')
        while cursor.next_character() != "}":
            if count:
                cursor.require(",")
            path = cursor.read()
            cursor.require(":")
            entry = cursor.read()
            count += 1
            if path in wanted:
                if path in picked:
                    raise ValueError(f"Duplicate scoped snapshot path: {path}")
                if entry.get("operation") not in {"put", "delete"}:
                    raise ValueError(f"Unexpected scoped snapshot entry: {path}")
                picked[path] = entry
        cursor.require('},"cursors":')
        checkpoints = cursor.read()
        cursor.require("}")
        if cursor.next_character():
            raise ValueError("Trailing snapshot data")
    return hlc, count, checkpoints, picked


def digest(path):
    if path.is_file() and not path.is_symlink():
        return hashlib.sha256(path.read_bytes()).hexdigest()
    return None


snapshot, candidate, stage, output, held, *inventories = map(Path, sys.argv[1:])
root = Path.cwd().resolve()
raw = json.loads(candidate.read_text())
paths = {str(Path(path).relative_to(root)) for path in raw}
held_paths = {str(Path(path).relative_to(root)) for inventory in inventories for path in json.loads(inventory.read_text())}
base = json.loads((stage / "stage.json").read_text())["bases"]
hlc, count, checkpoints, entries = snapshot_entries(snapshot, paths | held_paths)
items = []
for path in sorted(paths):
    entry = entries.get(path, {})
    remote = entry.get("sha256") if entry.get("operation") == "put" else None
    local = digest(root / path)
    draft = digest(stage / "tree" / path)
    if draft is None or (entry.get("operation") == "put" and remote is None):
        raise ValueError(f"Missing staged source or snapshot digest: {path}")
    if remote == draft:
        status = "draft-matches"
    elif path in base and remote == local == base[path]:
        status = "guarded-base-matches"
    elif remote is None and local is None and path not in base:
        status = "absent-at-cut"
    else:
        status = "compare-before-landing"
    items.append({"path": path, "state": status, "snapshot": entry, "liveSha256": local,
                  "stageSha256": draft, "guardedBaseSha256": base.get(path)})
held_items = []
for path in sorted(held_paths):
    entry = entries.get(path, {})
    remote = entry.get("sha256") if entry.get("operation") == "put" else None
    local = digest(root / path)
    retained = digest(held / path)
    matches = retained is not None and remote == local == retained
    held_items.append({"path": path, "matchesBothSources": matches, "snapshot": entry,
                       "liveSha256": local, "retainedSha256": retained})
result = {"snapshotHlc": hlc, "snapshotEntries": count, "checkpoints": checkpoints,
          "heldScope": {"paths": len(held_items), "matches": sum(row["matchesBothSources"] for row in held_items),
                        "items": held_items},
          "counts": dict(Counter(item["state"] for item in items)), "items": items}
with output.open("x", encoding="utf-8") as report:
    json.dump(result, report, ensure_ascii=False, indent=2)
print(json.dumps({**{key: result[key] for key in ("snapshotHlc", "snapshotEntries", "counts")},
                  "heldScope": {"paths": len(held_items), "matches": result["heldScope"]["matches"]}}))
