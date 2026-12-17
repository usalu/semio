#!/usr/bin/env python3
"""🧪 Witnesses the captured caller and mounted owner surface obligations."""
from hashlib import sha256
from json import loads
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).parent / "🗑️generated"
with ZipFile(root / "draw-mounted-raster-coordinator-dec12.zip") as stage:
    metadata = loads(stage.read("stage.json"))
    owner_path = next(iter(metadata["bases"]))
    owner = stage.read("tree/" + owner_path).decode()
with ZipFile(root / "draw-raster-peer-owners-dec12.zip") as capture:
    local = capture.read("live/1").decode()
assert sha256(local.encode()).hexdigest() == "d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede"
with ZipFile(root / "draw-mounted-surface-callers-dec12.zip") as stage:
    caller_meta = loads(stage.read("stage.json"))
    bodies = {name[5:]:stage.read(name).decode() for name in stage.namelist() if name.startswith("tree/")}
    assert set(bodies) == set(caller_meta["bases"])
editor = next(body for path, body in bodies.items() if path.endswith("/✏️editor/🖥️play-app/🦀️.rs"))
viewer = next(body for path, body in bodies.items() if path.endswith("/👁️viewer/🦀️.rs"))
assert "|plan,revision,fresh,assets,artboard|" in editor
assert "::prepare_viewer(" in viewer and "::with_viewer_lane(" in viewer
assert "take_snapshot_read_with_activation()" in editor and "take_snapshot_read_with_activation()" in viewer
assert "FnOnce()->Result<(store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,Option<semio_plugin::ActivationLease>),Fault>" in owner
assert "FnOnce(Option<&PreparedScene>,u32,bool)->R" in owner
assert "pub fn prepare_viewer(" not in owner and "pub fn with_viewer_lane" not in owner
for required in ("enum SceneProjection", "pending_projection:SceneProjection", "fn raster_phase(", "lane:Option<OwnedLane>", "fn prepare_frame(", "pub fn with_viewer_lane", "pub fn prepare_viewer(", "Option<LaneView<'_>>,Option<MountedEditorArtboard>"):
    assert required in local, required
assert "state.projection==SceneProjection::ViewerLayers" in local
assert "state.projection==SceneProjection::EditorSources" in local
assert "lane.rebind(previous.identity,previous.job_id,state.identity,state.job_id)" in local
assert "state.lane.as_ref().and_then(|lane|lane.view(state.identity,state.job_id))" in local
assert "state.identity.matches(identity(render))" in local
print("INCOMPATIBLE: activation handoff matches; visual lane, viewer projection, framing and lifecycle are absent")
