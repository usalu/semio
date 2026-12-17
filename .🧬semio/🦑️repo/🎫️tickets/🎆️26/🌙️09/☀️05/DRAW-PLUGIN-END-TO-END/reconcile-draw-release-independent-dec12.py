"""🧵 Reconcile the independent Draw release changes on exact coordinator bases."""

import difflib
import hashlib
import json
import sys
import zipfile
from pathlib import Path


NAMES = {
    "📤️export-document/🧵️export/🦀️.rs",
    "🛰️backbone/🧱️worker-wire/🟦️.ts",
    "📖️snapshot-read/🎭️actor/🟦️.ts",
    "⚛️reactor/🔌️app/🦀️.rs",
}


def digest(body):
    return hashlib.sha256(body).hexdigest()


def edits(original, updated):
    return [
        (start, end, updated[lo:hi])
        for operation, start, end, lo, hi in difflib.SequenceMatcher(a=original, b=updated, autojunk=False).get_opcodes()
        if operation != "equal"
    ]


def touches(left, right):
    start, end, _ = left
    other_start, other_end, _ = right
    if start == end or other_start == other_end:
        return max(start, other_start) <= min(end, other_end)
    return max(start, other_start) < min(end, other_end)


def apply(original, changes):
    cursor = 0
    result = []
    for start, end, replacement in sorted(changes):
        result.extend(original[cursor:start])
        result.extend(replacement)
        cursor = end
    return result + original[cursor:]


def independent(local, peer, candidate):
    original, coordinator, staged = [body.decode().splitlines(keepends=True) for body in (local, peer, candidate)]
    from_peer = edits(original, coordinator)
    from_stage = edits(original, staged)
    if not from_peer or not from_stage:
        raise ValueError("Both inputs must contain authored changes")
    if any(touches(left, right) for left in from_peer for right in from_stage):
        raise ValueError("Concurrent edits touch common lines")
    combined = apply(original, from_peer + from_stage)
    fragments = [change[2] for change in from_peer + from_stage if change[2]]
    for fragment in fragments:
        if not any(combined[offset:offset+len(fragment)] == fragment for offset in range(len(combined))):
            raise ValueError("A change fragment was lost")
    return "".join(combined).encode(), len(from_peer), len(from_stage)


root = Path(sys.argv[1]) / "🗑️generated"
source = root / "draw-release-vector-coordinator-dec12.zip"
report = json.loads((root / "draw-release-vector-reconciliation-dec12.json").read_text())
output = root / "draw-release-independent-peer-dec12.zip"
bases, modifications, results = {}, {}, {}
with zipfile.ZipFile(source) as coordinator, zipfile.ZipFile(root / "draw-release-verification-dec12.zip") as release:
    evidence = json.loads(coordinator.read("manifest.json"))
    indexes = {path: i for i, path in enumerate(evidence["live"])}
    for path, row in report["paths"].items():
        if not any(path.endswith(name) for name in NAMES):
            continue
        if row["state"] != "needs-reconciliation" or not row["base"] or not row["peer"]:
            raise ValueError(f"Unexpected source state for {path}")
        bodies = (
            coordinator.read(f"live/{indexes[path]}"),
            coordinator.read("peer/" + row["peer"]),
            release.read("tree/" + path),
        )
        if tuple(map(digest, bodies)) != (row["base"], row["peer"], row["proposed"]):
            raise ValueError(f"Unverified inputs for {path}")
        modifications[path], peer_edits, release_edits = independent(*bodies)
        bases[path] = row["peer"]
        results[path] = {"peerEdits": peer_edits, "stageEdits": release_edits, "sha256": digest(modifications[path])}
if len(bases) != len(NAMES):
    raise ValueError("Expected exactly four independently edited release files")
manifest = {"version": 1, "id": "draw-release-independent-peer-dec12", "lane": "agent",
            "title": "Reconcile Independent Draw Release Edits", "bases": bases, "deletes": []}
with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
    for name, body in {"stage.json": json.dumps(manifest, ensure_ascii=False).encode(),
                       **{"tree/" + name: body for name, body in modifications.items()}}.items():
        item = zipfile.ZipInfo(name)
        archive.writestr(item, body, compress_type=zipfile.ZIP_DEFLATED)
with zipfile.ZipFile(output) as archive:
    assert archive.testzip() is None
    assert {path: digest(archive.read("tree/" + path)) for path in bases} == {path: value["sha256"] for path, value in results.items()}
print(json.dumps({"sha256": digest(output.read_bytes()), "composition": results}, ensure_ascii=False))
