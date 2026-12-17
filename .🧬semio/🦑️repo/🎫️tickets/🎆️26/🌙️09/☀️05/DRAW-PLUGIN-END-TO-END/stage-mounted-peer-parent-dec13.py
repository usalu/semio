"""🔧 Reconcile mounted projection seams from captured peer bytes."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

root = Path(__file__).parent / "🗑️generated"
source = root / "draw-artboard-paired-lane-dec12.zip"
capture = root / "artboard-paired-current-bases-dec12.zip"
assert sha256(source.read_bytes()).hexdigest() == "3250bda6d26fee13570b08a433d0a843f0781c4d1cf58aacc01293ba8e36476d"
assert sha256(capture.read_bytes()).hexdigest() == "7896f5b817b1ac068a59fa47a88dad8f7061aba59ae0892d08471a52d847d77e"
with ZipFile(source) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}
metadata = json.loads(entries["stage.json"])
member, = (name for name in entries if name.endswith("/🧵️mounted/🦀️.rs"))
path = member.removeprefix("tree/")
with ZipFile(capture) as archive:
    evidence = json.loads(archive.read("manifest.json"))
    event, = (row for row in evidence["matches"] if row["path"] == path)
    peer_digest = event["sha256"]
    assert peer_digest == "6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106"
    peer = archive.read("peer/" + peer_digest)
assert sha256(peer).hexdigest() == peer_digest
ancestor_digest = event["base"]
assert ancestor_digest == "77b8e0408334290087140d393e633703c87b2d0db84348a4c7f2be6cd4322fcd"
ancestor = Path("/Volumes/semio-store/v1/blobs") / ancestor_digest[:2] / ancestor_digest
assert sha256(ancestor.read_bytes()).hexdigest() == ancestor_digest
peer = peer.decode()
candidate = entries[member].decode()
assert sha256(candidate.encode()).hexdigest() == "4c749facd4a0d4e07bcbdb43ff58429cb863f5a3d332c716ebff177cd6a6f86d"

def once(body, old, updated):
    assert body.count(old) == 1, old[:150]
    return body.replace(old, updated)
assert "decide(self.identity,self.slot,keys)" in peer
old = "state.projection==SceneProjection::ViewerLayers||state.producer.as_ref().and_then(|producer|producer.document()).is_none_or(|document|!document.assets.is_empty())"
new = "state.projection==SceneProjection::ViewerLayers||state.projection==SceneProjection::EditorSources&&state.producer.as_ref().and_then(|producer|producer.document()).is_none_or(|document|!document.assets.is_empty())"
candidate = once(candidate, old, new)
old = "Some(mut i)if i.identity.matches(id)=>{i.pending_projection=i.pending_projection.max(projection);let pending=i.pending.is_some();r.instances[index]=Some(i);return pending},"
new = "Some(mut i)if i.identity.matches(id)&&i.pending.is_some()=>{i.pending_projection=i.pending_projection.max(projection);r.instances[index]=Some(i);return true},Some(i)if i.identity.matches(id)&&i.pending_projection>=projection=>return false,"
candidate = once(candidate, old, new)
seams = (
    ("extern crate semio_os_kernel as store;", "const KIND:"),
    ("struct State{", "fn visual_shell("),
    ("fn decide(", "fn geometry_demands("),
    ("pub fn prepare(", "pub fn with_query"),
)
merged = peer
for start, stop in seams:
    a = merged.index(start)
    b = merged.index(stop, a)
    c = candidate.index(start)
    d = candidate.index(stop, c)
    graft = candidate[c:d]
    if start == "extern crate semio_os_kernel as store;":
        session = candidate.index('#[path = "📥️raster-session.rs"]')
        graft = candidate[session:c] + graft

    if start == "struct State{":
        kind = candidate.index("#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]")
        graft = candidate[kind:c] + graft
    merged = merged[:a] + graft + merged[b:]
marker = '#[path = "🖼️visible-raster-roots.rs"]'
offset = candidate.index(marker)
peer_tail = merged[merged.index("pub fn with_query"):]
assert candidate[candidate.index("pub fn with_query"):offset].strip() == peer_tail.strip()
merged = merged.rstrip() + "\n\n" + candidate[offset:]
assert merged.splitlines() == candidate.splitlines() or merged.strip() == candidate.strip()
metadata["id"] = "draw-mounted-peer-parent-dec13"
assert metadata["bases"][path] == "d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede"
metadata["bases"][path] = peer_digest
entries[member] = merged.encode()
entries["stage.json"] = json.dumps(metadata, ensure_ascii=False).encode()
output = root / (metadata["id"] + ".zip")
with ZipFile(output, "w", ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
print(json.dumps({"archive": sha256(output.read_bytes()).hexdigest(), "parent":sha256(merged.encode()).hexdigest()}))
