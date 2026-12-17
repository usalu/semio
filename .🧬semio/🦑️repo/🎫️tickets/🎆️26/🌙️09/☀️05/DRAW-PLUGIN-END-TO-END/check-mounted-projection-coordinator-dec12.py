#!/usr/bin/env python3
"""🧪 Checks guarded projection source and coordinator geometry landmarks."""
from hashlib import sha256
from json import loads
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).parent / "🗑️generated"
with ZipFile(root / "draw-mounted-projection-coordinator-dec12.zip") as source:
    meta = loads(source.read("stage.json"))
    path, base = next(iter(meta["bases"].items()))
    projection = source.read("tree/" + path).decode()
with ZipFile(root / "draw-raster-peer-owners-dec12.zip") as capture:
    peer = capture.read("peer/" + base).decode()
    local = capture.read("live/1").decode()
with ZipFile(root / "draw-mounted-raster-coordinator-dec12.zip") as source:
    conditional = source.read("tree/" + path).decode()
assert base == sha256(peer.encode()).hexdigest()
assert projection == local
assert sha256(projection.encode()).hexdigest() == "d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede"
def section(body, start, end):
    assert body.count(start) == body.count(end) == 1
    return body[body.index(start):body.index(end)]
for start, end in [("fn fail_current(", "/// 🔁️ The complete previous picture"), ("fn visual_shell(", "/// 🚚️ Moves the reused geometry"), ("fn adopt(", "/// 🧮️ Compares the keys"), ("pub fn initialize()", "/// 🔍️ Reserve"), ("pub fn with_query<", "pub struct GeometryOwner"), ("pub fn maintenance_pending(", "pub fn maintenance_demands(")]:
    assert section(projection, start, end) == section(peer, start, end), start
for body in (projection, conditional):
    for required in ("producer.snapshot_lease_issuer()!=Some(revision.issuer)", "snapshot_authority_matches(revision.generation,revision.canonical)", "advance_original_with_rasters(cache,cache.revision(),cx)", "session.close(&host,cx)", "return_snapshot_from_hydration(&mut state.hydration_read", "with_previous_raster_cache("):
        assert required in body, required
    assert body.index("session.close(&host,cx)") < body.index("return_snapshot_from_hydration(&mut state.hydration_read", body.index("session.close(&host,cx)"))
for required in ("enum SceneProjection{Geometry,EditorSources,ViewerLayers}", "fn raster_phase(", "pub fn prepare_viewer(", "pub fn with_viewer_lane", "Option<LaneView<'_>>,Option<MountedEditorArtboard>", "lane.rebind(previous.identity,previous.job_id,state.identity,state.job_id)"):
    assert required in projection, required
assert "prepare_source(source,document,SceneProjection::Geometry)" in projection
assert "state.projection==SceneProjection::ViewerLayers||state.producer.as_ref().and_then(|producer|producer.document()).is_none_or(|document|!document.assets.is_empty()){None}" in projection
assert "if state.projection==SceneProjection::EditorSources" in projection
print("PASS: exact projection/base guards, six unchanged coordinator functions and custody landmarks; projection behavior differs intentionally")
