"""🪪 Build a guarded patch for the per-slot witness experiment."""
from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
import json
ticket = Path(__file__).resolve().parent
root = Path.cwd()
items = [["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🏟️arena/🦀️.rs","canvas-arena-stamp-stage.rs"],["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/🦀️.rs","canvas-tree-stamp-stage.rs"]]
parts = []
bases = {}
for source, staged in items:
    live = (root / source).read_bytes()
    candidate = (ticket / '🗑️generated' / staged).read_bytes()
    bases[source] = sha256(live).hexdigest()
    parts.extend(unified_diff(live.decode().splitlines(keepends=True), candidate.decode().splitlines(keepends=True), fromfile='a/' + source, tofile='b/' + source))
(ticket / 'canvas-arena-slot-stamp-dec13.guarded.patch').write_text(''.join(parts))
(ticket / 'canvas-arena-slot-stamp-dec13.guard.json').write_text(json.dumps({'parent_sha256':'32d377e74944b8c7753e8db0380dd8e4b0159f47907fd7ac32d0dc215938d717', 'bases':bases, 'status':'experimental, not for activation'}, ensure_ascii=False, indent=2) + '\n')
