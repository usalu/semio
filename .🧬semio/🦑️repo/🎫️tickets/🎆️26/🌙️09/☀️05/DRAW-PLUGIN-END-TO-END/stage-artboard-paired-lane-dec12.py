"""🔗 Preserve peer lane semantics in the paired funded stage."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

root = Path(__file__).parent / "🗑️generated"
source = root / "draw-artboard-paired-framing-dec12.zip"
capture = root / "artboard-paired-current-bases-dec12.zip"
assert sha256(source.read_bytes()).hexdigest() == "6a61ee2de2613c3af42309d58451aa226789b37b7e4e7c27d17332a39422185f"
assert sha256(capture.read_bytes()).hexdigest() == "7896f5b817b1ac068a59fa47a88dad8f7061aba59ae0892d08471a52d847d77e"
with ZipFile(source) as archive:
    entries = {name:archive.read(name) for name in archive.namelist()}
metadata = json.loads(entries["stage.json"])
with ZipFile(capture) as peers:
    evidence = json.loads(peers.read("manifest.json"))
    heads = dict(evidence["entries"])
    heads.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
    for suffix in ("/📐artboard-work/🦀️.rs", "/📦owned-lane/🦀️.rs"):
        name, = (name for name in entries if name.endswith(suffix))
        path = name.removeprefix("tree/")
        head = heads[path]
        assert metadata["bases"][path] is None and head["operation"] == "put"
        digest = head["sha256"]
        peer = peers.read("peer/" + digest)
        assert sha256(peer).hexdigest() == digest
        if suffix.startswith("/📦"):
            test = peer[peer.index(b"#[cfg(test)]"):]
            anchor = b" use semio_plugin::ScenePageSegment;"
            assert test.count(anchor)==1
            test = test.replace(anchor,anchor+b"\n const SEGMENT_BYTES:usize=WINDOW_RESOURCE_MAX_BYTES;\n const MIN_SEGMENT_BYTES:usize=SEGMENT_BYTES-3;")
            assert b"#[cfg(test)]" not in entries[name]
            entries[name] += b"\n" + test
        else:
            assert digest == "f50cdc687ca5c4d68d76164fb8e539bef316d8c6216015a3ad96699eb6d85811"
        metadata["bases"][path]=digest
metadata["id"]="draw-artboard-paired-lane-dec12"
entries["stage.json"]=json.dumps(metadata,ensure_ascii=False).encode()
output=root/(metadata["id"]+".zip")
with ZipFile(output,"w",ZIP_DEFLATED) as result:
    for name in sorted(entries):
        result.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
print(sha256(output.read_bytes()).hexdigest())
