"""Preserve local Draw inputs, staged sources, and both observed revisions without applying them."""

from pathlib import Path
from hashlib import sha256
from zipfile import ZIP_DEFLATED, ZipFile
import json
import os
import sys


root = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source_inputs = generated / "performance-dec10"
stage = root / ".cache/draw-nw"
held = Path(sys.argv[1])
name = sys.argv[2] if len(sys.argv) > 2 else "fleet-convergence-dec11.zip"
if Path(name).name != name or not name.endswith(".zip"):
    raise SystemExit("Recovery archive must be a ZIP name inside the ticket")
output = generated / name
if output.exists():
    raise SystemExit("Draw recovery archive already exists")
views = (
    "draw-source-overlay.json",
    "draw-native-raster.DRAFT.patch.overlay.json",
    "draw-native-raster-with-surface.DRAFT.patch.overlay.json",
)
state = root / ".cache/f"
draw = root / "✏️s/🔌️plugins/🖍️draw"
draw_hub = root / "🌎️hub/🧩️compositions/🖍️draw"
skipped = {"🗑️generated", ".cache", ".git", "node_modules", "target", "dist", "build"}


def regular_files(folder):
    for base, directories, files in os.walk(folder):
        current = Path(base)
        directories[:] = sorted(n for n in directories if n not in skipped and not (current / n).is_symlink())
        for name in sorted(files):
            path = current / name
            if path.is_file() and not path.is_symlink() and name != ".DS_Store":
                yield path


def stable_bytes(path):
    if path.is_symlink():
        raise ValueError(f"Unexpected symlink {path}")
    for _ in range(3):
        before = path.stat()
        data = path.read_bytes()
        after = path.stat()
        version = lambda value: (value.st_dev, value.st_ino, value.st_mtime_ns, value.st_size)
        if version(before) == version(after) and len(data) == after.st_size:
            return data
    raise OSError(f"Changing during recovery capture: {path}")


patch = {Path(key).relative_to(root) for name in views for key in json.loads(stable_bytes(source_inputs / name))}
draw_paths = {path.relative_to(root) for base in (draw, draw_hub) for path in regular_files(base)}
conflicts_raw = stable_bytes(state / "conflicts.json")
conflicts = json.loads(conflicts_raw)["conflicts"]
related = [row for row in conflicts if Path(row["path"]) in patch | draw_paths or (root / row["path"]).is_relative_to(ticket)]
base_meta = json.loads(stable_bytes(stage / "stage.json"))
paths = patch | draw_paths | {Path(row["path"]) for row in related}
if any(path.is_absolute() or ".." in path.parts for path in paths):
    raise SystemExit("Unexpected recovery path outside the workspace")
listed = {}
changed = []
missing = []
stage_stale = []
previous_conflicts = set()
with ZipFile(output, "x", ZIP_DEFLATED, compresslevel=3) as archive:
    def put(name, data):
        archive.writestr(name, data)
        listed[name] = sha256(data).hexdigest()

    for name in views:
        put(f"candidate/{name}", stable_bytes(source_inputs / name))
    inventory = source_inputs / "draw-inventory-source-versions-dec11.json"
    if inventory.is_file():
        put(f"candidate/{inventory.name}", stable_bytes(inventory))
    for file in regular_files(ticket):
        put(f"ticket/{file.relative_to(ticket).as_posix()}", stable_bytes(file))
    for file in regular_files(stage):
        put(f"stage/{file.relative_to(stage).as_posix()}", stable_bytes(file))
    for path in sorted(paths):
        file = root / path
        original = held / path
        live = stable_bytes(file) if file.is_file() and not file.is_symlink() else None
        before = stable_bytes(original) if original.is_file() and not original.is_symlink() else None
        if live is not None:
            put(f"live/{path.as_posix()}", live)
        else:
            missing.append(path.as_posix())
        if before is not None and before != live:
            put(f"held/{path.as_posix()}", before)
        if before != live:
            changed.append(path.as_posix())
        expected = base_meta["bases"].get(path.as_posix())
        if expected is not None and (live is None or sha256(live).hexdigest() != expected):
            stage_stale.append(path.as_posix())
    for name in ("daemon.lock", "replica-status.json", "converge.json"):
        put(f"replica/{name}", stable_bytes(state / name))
    put("replica/conflicts.json", conflicts_raw)
    for row in related:
        path = Path(row["path"])
        winner = row["winnerHlc"]
        if Path(winner).name != winner:
            raise SystemExit("Unexpected replica conflict event identity")
        file = state / "lost" / winner / path
        if not file.is_file() or file.is_symlink():
            continue
        data = stable_bytes(file)
        if sha256(data).hexdigest() == row["loserSha256"]:
            name = f"conflicting/{row['loserSha256']}/{path.as_posix()}"
            if name not in listed:
                put(name, data)
            previous_conflicts.add(row["loserSha256"])
    summary = {"version": 1, "heldRoot": held.name, "livePaths": len(paths), "heldDifferences": changed,
        "absentLive": missing, "stageStale": stage_stale, "drawConflicts": len(related),
        "recoveredConflictDigests": sorted(previous_conflicts), "entrySha256": listed}
    archive.writestr("manifest.json", json.dumps(summary, ensure_ascii=False))
with ZipFile(output) as recovered:
    manifest = json.loads(recovered.read("manifest.json"))
    assert len(recovered.namelist()) == len(set(recovered.namelist())) == len(listed) + 1
    for name, digest in manifest["entrySha256"].items():
        if sha256(recovered.read(name)).hexdigest() != digest:
            raise OSError(f"Corrupt recovery entry: {name}")
print(json.dumps({"archiveBytes": output.stat().st_size, "entries": len(listed), "livePaths": len(paths),
    "heldDifferences": len(changed), "stageStale": stage_stale, "drawConflicts": len(related),
    "recoveredConflictDigests": len(previous_conflicts)}, ensure_ascii=False))
