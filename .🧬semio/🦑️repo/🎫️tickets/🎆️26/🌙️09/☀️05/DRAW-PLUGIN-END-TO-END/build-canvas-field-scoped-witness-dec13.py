"""🧩 Build the experimental field-scoped arena patch."""
from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
import json
ticket = Path(__file__).resolve().parent
root = Path.cwd()
items = [["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🏟️arena/🦀️.rs","canvas-field-arena.rs"],["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/🦀️.rs","canvas-field-tree.rs"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/✍️drag-scroll-and-edit-api/🦀️.rs","canvas-field-events.rs"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🔬️reference/🦀️.rs","canvas-field-paint.rs"],["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🔗️tree-structure-edits/🦀️.rs","canvas-field-structure.rs"]]
parts = []
bases = {}
for source, staged in items:
    live = (root / source).read_bytes()
    candidate = (ticket / '🗑️generated' / staged).read_bytes()
    bases[source] = sha256(live).hexdigest()
    parts.extend(unified_diff(live.decode().splitlines(keepends=True), candidate.decode().splitlines(keepends=True), fromfile='a/' + source, tofile='b/' + source))
(ticket / 'canvas-field-scoped-witness-dec13.guarded.patch').write_text(''.join(parts))
(ticket / 'canvas-field-scoped-witness-dec13.guard.json').write_text(json.dumps({'parent_sha256':'d9ba43bc8bf22ef5d61b325f40ff9737e40c210a6469ea3512695a474f4ccc7f', 'bases':bases, 'status':'experimental, not for activation'}, ensure_ascii=False, indent=2) + '\n')
