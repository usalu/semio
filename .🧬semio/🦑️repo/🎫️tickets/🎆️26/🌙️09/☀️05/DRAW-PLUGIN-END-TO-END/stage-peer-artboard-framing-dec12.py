#!/usr/bin/env python3
"""🧵 Reconciles captured artboard and bounded framing modules for a guarded stage."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

root = Path(__file__).parent / "🗑️generated"
capture = root / "draw-editor-full-peer-dec12.zip"
closure = root / "draw-mounted-scene-closure-direct-close-dec12.zip"
assert sha256(capture.read_bytes()).hexdigest() == "16901a9f858f89436634c4e00f51105decc5cbb1dfebff3f463aa5c237facb21"
assert sha256(closure.read_bytes()).hexdigest() == "3f157240fe4f75ded9d1b8c2c36486e8bd820c18759d737ba3a97c8866fdf483"
with ZipFile(capture) as peer, ZipFile(closure) as local:
    witness = loads(peer.read("manifest.json"))
    stage = loads(local.read("stage.json"))
    files = {name:local.read(name) for name in local.namelist()}
    selected = {}
    for suffix in ("/📐artboard-work/🦀️.rs", "/🖼framing-work/🦀️.rs"):
        path, = (name for name in stage["bases"] if name.endswith(suffix))
        events = sorted((row for row in witness["matches"] if row["path"] == path), key=lambda row:row["hlc"])
        assert len(events) == 1 and events[0]["operation"] == "put" and events[0]["base"] is None
        digest = events[0]["sha256"]
        peer_body = peer.read("peer/" + digest)
        assert sha256(peer_body).hexdigest() == digest
        selected[path] = (digest, peer_body, local.read("tree/" + path))
    artboard = next(path for path in selected if "artboard-work" in path)
    framing = next(path for path in selected if "framing-work" in path)
    assert selected[artboard][0] == "f50cdc687ca5c4d68d76164fb8e539bef316d8c6216015a3ad96699eb6d85811"
    assert selected[framing][0] == "1fd2cd316e593b742d1f22ba988d0cbab18f1dfa4741467fa21fdd48e48496a7"
    peer_test = selected[framing][1].decode()
    marker = "#[cfg(test)]\nmod tests {"
    assert peer_test.count(marker) == 1
    bounded = selected[framing][2].decode()
    assert marker not in bounded
    bodies = {artboard:selected[artboard][1], framing:(bounded + "\n" + peer_test[peer_test.index(marker):]).encode()}
    new = {"version":1,"id":"draw-peer-artboard-framing-dec12","lane":"agent","title":"Reconcile Mounted Artboard and Framing","bases":{path: selected[path][0] for path in bodies},"deletes":[]}
    result = root / "draw-peer-artboard-framing-dec12.zip"
    with ZipFile(result, "w", ZIP_DEFLATED) as out:
        out.writestr("stage.json",dumps(new,ensure_ascii=False))
        for path, body in bodies.items(): out.writestr("tree/" + path,body)
    for path, body in bodies.items(): files["tree/" + path] = body
    stage["id"] = "draw-artboard-framing-hybrid-dec12"
    for path in bodies: stage["bases"][path] = selected[path][0]
    files["stage.json"] = dumps(stage,ensure_ascii=False).encode()
    hybrid = root / "draw-artboard-framing-hybrid-dec12.zip"
    with ZipFile(hybrid, "w", ZIP_DEFLATED) as out:
        for name, body in files.items(): out.writestr(name,body)
print(dumps({"stage":sha256(result.read_bytes()).hexdigest(),"hybrid":sha256(hybrid.read_bytes()).hexdigest(),"bodies":{path:sha256(body).hexdigest() for path,body in bodies.items()}},ensure_ascii=False))
