#!/usr/bin/env python3
"""🧵 Stages a source-bound artboard root lookup beside the mounted owner."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

ticket = Path(__file__).parent
root = ticket / "🗑️generated"
base = root / "draw-raster-graph-reservation-dec12.zip"
assert sha256(base.read_bytes()).hexdigest() == "323a30700481bc1549206bb67d600a15f8c6b90e3d5399bec63de0356d265509"
with ZipFile(base) as source:
    files = {name:source.read(name) for name in source.namelist()}
owner = next(name for name in files if name.endswith("/🧵️mounted/🦀️.rs"))
text = files[owner].decode()
marker = '#[path="📐artboard-work/🦀️.rs"]\nmod artboard_work;'
assert text.count(marker) == 1
text = text.replace(marker, marker + '\n#[path="🎟️artboard-root.rs"]\nmod artboard_root;', 1)
files[owner] = text.encode()
path = owner.removeprefix("tree/").removesuffix("🦀️.rs") + "🎟️artboard-root.rs"
assert "tree/" + path not in files
files["tree/" + path] = (ticket / "artboard-root-cursor-candidate.rs").read_bytes()
stage = loads(files["stage.json"])
stage["id"] = "draw-artboard-root-cursor-dec12"
stage["title"] = "Add Funded Artboard Root Lookup"
assert path not in stage["bases"]
stage["bases"][path] = None
files["stage.json"] = dumps(stage, ensure_ascii=False).encode()
result = root / "draw-artboard-root-cursor-dec12.zip"
with ZipFile(result, "w", ZIP_DEFLATED) as out:
    for name, body in files.items(): out.writestr(name, body)
print(dumps({"archive":sha256(result.read_bytes()).hexdigest(),"root":sha256(files["tree/" + path]).hexdigest()}))
