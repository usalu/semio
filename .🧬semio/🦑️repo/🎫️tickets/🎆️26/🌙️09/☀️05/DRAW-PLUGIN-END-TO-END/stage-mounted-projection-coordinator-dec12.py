#!/usr/bin/env python3
"""🧵 Stages the complete captured projection owner against the captured coordinator."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

generated = Path(__file__).parent / "🗑️generated"
with ZipFile(generated / "draw-raster-peer-owners-dec12.zip") as source:
    local = source.read("live/1")
    peer = source.read("peer/6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106")
    capture = loads(source.read("manifest.json"))
assert sha256(local).hexdigest() == "d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede"
assert sha256(peer).hexdigest() == "6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106"
path = next(name for name in capture["live"] if name.endswith("/🧵️mounted/🦀️.rs"))
stage = {"version":1,"id":"draw-mounted-projection-coordinator-dec12","lane":"agent","title":"Restore Mounted Projection Lifecycle","bases":{path:sha256(peer).hexdigest()},"deletes":[]}
with ZipFile(generated / "draw-mounted-projection-coordinator-dec12.zip", "w", ZIP_DEFLATED) as out:
    out.writestr("stage.json", dumps(stage, ensure_ascii=False))
    out.writestr("tree/" + path, local)
print(dumps({"base":sha256(peer).hexdigest(),"candidate":sha256(local).hexdigest(),"bytes":len(local)}))
