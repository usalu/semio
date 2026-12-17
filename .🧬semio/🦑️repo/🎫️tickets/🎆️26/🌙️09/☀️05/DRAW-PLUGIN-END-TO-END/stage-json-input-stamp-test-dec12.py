#!/usr/bin/env python3
"""🧪 Add an input-owner replacement test to the exact exploratory stage."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
root = ticket / "🗑️generated"
source = root / "draw-mounted-json-input-stamp-dec12.zip"
assert sha256(source.read_bytes()).hexdigest() == "f344f62dcb1b8de64f0cb01bd11e18aafabaaffe12afb49f6066f99100846dbb"
with ZipFile(source) as archive:
    files = {path: archive.read(path) for path in archive.namelist()}
key, = (path for path in files if path.endswith("/🧮candidate-json/🦀️.rs"))
files[key] += b"\n" + (ticket / "json-input-stamp-test-dec12.rs").read_bytes()
manifest = loads(files["stage.json"])
manifest["id"] = "draw-mounted-json-input-stamp-test-dec12"
files["stage.json"] = dumps(manifest, ensure_ascii=False).encode()
target = root / "draw-mounted-json-input-stamp-test-dec12.zip"
with ZipFile(target, "x") as archive:
    for path, content in files.items():
        archive.writestr(ZipInfo(path), content, compress_type=ZIP_DEFLATED)
print(sha256(target.read_bytes()).hexdigest())
