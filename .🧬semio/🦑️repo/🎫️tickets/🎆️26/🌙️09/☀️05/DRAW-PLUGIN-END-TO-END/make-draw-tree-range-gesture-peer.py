"""🧩 Compose the Draw gesture with the coordinator's row reuse renderer."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile


def digest(body):
    return hashlib.sha256(body).hexdigest()


def replace_once(source, before, after):
    if source.count(before) != 1:
        raise ValueError(f"Expected one anchor {before[:120]}")
    return source.replace(before, after)


peer_file, *stage_args = sys.argv[1:]
local = Path(".cache/drgs")
stage = Path(stage_args[0] if stage_args else ".cache/drgq")
manifest = json.loads((local / "stage.json").read_bytes())
node = next(path for path in manifest["bases"] if path.endswith("node-tree/🟦️.tsx"))
reuse = node.replace("🧱️node-tree", "♻️tree-row-reuse").replace(".tsx", ".ts")
windows = node.replace("🧱️node-tree", "🪟️tree-windows").replace(".tsx", ".ts")
with zipfile.ZipFile(peer_file) as archive:
    peer = json.loads(archive.read("manifest.json"))
    entries = peer["entries"]
    for entry in sorted(peer["matches"], key=lambda row: row["hlc"]):
        if entry["path"] not in entries or entry["hlc"] > entries[entry["path"]]["hlc"]:
            entries[entry["path"]] = entry
    def read_peer(path):
        entry = entries.get(path, {})
        if entry.get("operation") != "put":
            return None, None
        sha = entry["sha256"]
        body = archive.read("peer/" + sha)
        if digest(body) != sha:
            raise ValueError(f"Wrong peer bytes for {path}")
        return sha, body.decode()
    manifest["bases"][node], source = read_peer(node)
    manifest["bases"][windows], windows_source = read_peer(windows)
    manifest["bases"][reuse], reuse_peer = read_peer(reuse)
    if not source or not windows_source:
        raise ValueError("The captured coordinator needs a fresh composition")
for before, after in (
    ("rowAdmission?: RowActionAdmissionControllerV1, blockContent = false): TreeDataItem", "rowAdmission?: RowActionAdmissionControllerV1, blockContent = false, rangeGesture?: (authoredPath: string, extend: boolean) => boolean, parentAuthoredPath?: string): TreeDataItem"),
    ("  const domId = uiNodeDomId(state.surface, windowPath ?? record.key, record.id);", "  const authoredPath = rangeGesture ? treeWindowPathOf(parentAuthoredPath, record.key) : undefined;\n  const domId = uiNodeDomId(state.surface, windowPath ?? record.key, record.id);"),
    ("walk, windowPath ?? parentWindowPath, rowAdmission, blockContent))", "walk, windowPath ?? parentWindowPath, rowAdmission, blockContent, rangeGesture, authoredPath))"),
    ("      onClick: record.disabled ? undefined : activateBinding", "      onSelectionIntent: !record.disabled && pickClick && rangeGesture && authoredPath ? (extend) => rangeGesture(authoredPath, extend) : undefined,\n      onClick: record.disabled ? undefined : activateBinding"),
    ("return reuseTreeRowV1(reuse, domId, [record, props, presenceEntry, selected, parentWindowPath,", "return reuseTreeRowV1(reuse, domId, [record, props, presenceEntry, selected, authoredPath, parentWindowPath,"),
    ("beginTreeWalkV1(reuse, [store, record, detached, context, rowAdmission, windows]);", "beginTreeWalkV1(reuse, [store, record, detached, context, rowAdmission, windows, state.surface]);"),
    ("    const sectionRecords = detached", "    const selectionIntent = context.onTreeSelectionIntent;\n    const location = windows && !detached && rootActivate ? { surface: state.surface, bodyKey: windows.bodyKey, treeKey: record.key } : undefined;\n    const rangeGesture = selectionIntent && location ? (path: string, extend: boolean) => selectionIntent(location, path, extend) : undefined;\n    const sectionRecords = detached"),
    ("walk, windowPath, rowAdmission, detached))", "walk, windowPath, rowAdmission, detached, rangeGesture, rangeGesture ? treeWindowPathOf(context.windowPath, sectionRecord.key) : undefined))"),
):
    source = replace_once(source, before, after)

windows_source = replace_once(windows_source, 'import { type UiInterpreterContext }', 'import type { TreeRowReuseV1 } from "../♻️tree-row-reuse/🟦️.ts";\r\nimport { type UiInterpreterContext }')
windows_source = replace_once(windows_source, "export type TreeWalkContextV1 = {\r\n", "export type TreeWalkContextV1 = {\r\n  readonly reuse?: TreeRowReuseV1;\r\n")
if reuse_peer is None:
    raise ValueError("Exact coordinator row reuse is missing from this capture")
reuse_source = reuse_peer

for path in manifest["bases"]:
    existing = {node: source, windows: windows_source, reuse: reuse_source}.get(path)
    body = existing.encode() if existing is not None else (local / "tree" / path).read_bytes()
    target = stage / "tree" / path
    target.parent.mkdir(parents=True, exist_ok=True)
    with target.open("xb") as file:
        file.write(body)
manifest["id"] = "draw-tree-range-gesture-coordinator-reuse"
manifest["title"] = "Draw Tree Range Gesture With Row Reuse"
with (stage / "stage.json").open("x") as file:
    json.dump(manifest, file, ensure_ascii=False, indent=2)
print(json.dumps({"stage": str(stage), "paths": len(manifest["bases"])}, ensure_ascii=False))
