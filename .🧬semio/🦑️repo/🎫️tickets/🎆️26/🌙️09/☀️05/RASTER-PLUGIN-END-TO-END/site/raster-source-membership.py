"""🔎 Verify selected live Raster owners against one exact managed source snapshot."""
import hashlib
import json
import re
import sys
from pathlib import Path

workspace = Path.cwd().resolve()
snapshot = Path(sys.argv[1]).resolve()
expected_digest = sys.argv[2]
assert re.fullmatch(r"[a-f0-9]{64}", expected_digest)
receipt = json.loads((snapshot / ".snapshot.json").read_text(encoding="utf-8"))
assert receipt["digest"] == expected_digest and Path(receipt["origin"]).resolve() == workspace

raster = workspace / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
psd = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd"
owners = {workspace / "🌎️hub/Cargo.lock", *(workspace / path for path in sys.argv[3:])}
for root, pattern in [
    (raster, "**/🏭️format-bridges/🥞️psd/**/*.rs"),
    (raster, "**/📌️panels/🗿️artifact/🦀️.rs"),
    (raster, "**/🌳️layer-tree-helpers/🦀️.rs"),
    (raster, "**/🖼️asset-content-and-patch/🦀️.rs"),
    (raster, "**/✏️editor/🔌️app-assembly/🦀️.rs"),
    (raster, "**/🎮️commands/📥️import-png/🦀️.rs"),
    (psd, "**/🚪️io/🖼️pixels/🦀️.rs"),
    (psd, "**/🚪️io/📥️decode/🦀️.rs"),
    (psd, "**/🚪️io/📥️decode/🧾️resources/🦀️.rs"),
]:
    matches = {path for path in root.glob(pattern) if not any(part.startswith("🧪") for part in path.relative_to(root).parts)}
    assert matches, pattern
    owners.update(matches)
paths = {path.relative_to(workspace).as_posix() for path in owners}
rows = {}
with (snapshot / ".snapshot.rows").open(encoding="utf-8") as source:
    for row in source:
        kind, path, *columns = row.rstrip("\n").split("\t")
        if path in paths:
            assert kind == "f" and path not in rows
            rows[path] = columns[0]

def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()

verified = 0
for path in sorted(paths):
    held = snapshot / path
    if path not in rows or not held.is_file() or held.is_symlink():
        print(f"missing in captured rows or snapshot: {path}")
    elif digest(held) != rows[path]:
        print(f"captured bytes differ from receipt: {path}")
    elif digest(workspace / path) != rows[path]:
        print(f"live bytes differ from capture: {path}")
    else:
        verified += 1
print(f"{expected_digest}: {verified}/{len(paths)} exact selected sources and locks")
sys.exit(verified != len(paths))
