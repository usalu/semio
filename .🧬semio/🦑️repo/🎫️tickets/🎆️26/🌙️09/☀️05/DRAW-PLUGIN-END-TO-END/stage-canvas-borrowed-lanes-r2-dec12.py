#!/usr/bin/env python3
"""🧩 Add paired borrowed Canvas2d lanes to the captured framework owner."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
root = ticket / "🗑️generated"
capture = root / "canvas-borrowed-peer-dec12.zip"
assert sha256(capture.read_bytes()).hexdigest() == "22a22e7e7d0c0c96402aa7a3a276e74462e0add8c39969dddfd3e1b614885050"
with ZipFile(capture) as archive:
    evidence = loads(archive.read("manifest.json"))
    heads = dict(evidence["entries"])
    for event in sorted(evidence["matches"], key=lambda row: row["hlc"]):
        heads[event["path"]] = event
    contents = {path: archive.read("peer/" + heads[path]["sha256"]) for path in evidence["live"]}
window, = (path for path in contents if path.endswith("/🪟️window/🦀️.rs"))
tests, = (path for path in contents if path.endswith("/🚚️scene-resources/🦀️.rs"))
main, = (path for path in contents if path.endswith("/🔌️plugin/🦀️.rs"))
expected = {window:"a9e6857fe2a40632a8893308c24b8fe8a4010e92af9849bd7ecdb09765bb6077", tests:"68570b3b1e3cc1d6c7ceb0835ff9bfb85170433bc961c27a684706c6b4e1bc42", main:"3a51c6183bf40d1872a54617e4bc28ad5c8420d4ceee499accf6ddbbaab22211"}
assert all(sha256(contents[path]).hexdigest() == digest for path, digest in expected.items())
window_body = contents[window].decode()
marker = "/// 🏷️ The accessible name of a surface"
assert window_body.count(marker) == 1
window_body = window_body.replace(marker, (ticket / "canvas-borrowed-lanes-dec12.rs").read_text() + "\n" + marker)
main_body = contents[main].decode()
marker = "    canvas2d_surface_from_borrowed_pages,"
assert main_body.count(marker) == 1
main_body = main_body.replace(marker, marker + "\n    BorrowedCanvas2dLane, canvas2d_surface_from_borrowed_lanes,")
tests_body = contents[tests] + b"\n" + (ticket / "canvas-borrowed-lanes-test-dec12.rs").read_bytes()
manifest = {"version":1,"id":"canvas-borrowed-lanes-r2-dec12","lane":"agent","title":"Publish Paired Borrowed Canvas2d Lanes","bases":expected,"deletes":[]}
target = root / "canvas-borrowed-lanes-r2-dec12.zip"
with ZipFile(target, "x") as archive:
    archive.writestr(ZipInfo("stage.json"), dumps(manifest, ensure_ascii=False).encode(), compress_type=ZIP_DEFLATED)
    for path, body in ((window,window_body.encode()), (main,main_body.encode()), (tests,tests_body)):
        archive.writestr(ZipInfo("tree/" + path), body, compress_type=ZIP_DEFLATED)
print(sha256(target.read_bytes()).hexdigest())
