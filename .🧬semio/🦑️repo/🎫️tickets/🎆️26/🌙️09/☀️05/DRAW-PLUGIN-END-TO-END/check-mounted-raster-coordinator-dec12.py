#!/usr/bin/env python3
"""🧪 Checks guarded raster hydration against the captured geometry owner."""
from hashlib import sha256
from json import loads
from pathlib import Path
from zipfile import ZipFile

generated = Path(__file__).parent / "🗑️generated"
with ZipFile(generated / "draw-raster-peer-owners-dec12.zip") as source:
    original = source.read("peer/6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106").decode()
with ZipFile(generated / "draw-mounted-raster-coordinator-dec12.zip") as stage:
    meta = loads(stage.read("stage.json"))
    path, base = next(iter(meta["bases"].items()))
    candidate = stage.read("tree/" + path).decode()
assert base == sha256(original.encode()).hexdigest()
def section(body, start, end):
    assert body.count(start) == body.count(end) == 1
    return body[body.index(start):body.index(end)]
for start, end in [("fn decide(", "/// 🩹️ Moves the visible picture"), ("fn patch(", "/// 🛑️ Retires the candidate"), ("pub fn with_visual<", "/// 🎯️ Borrow geometry"), ("pub fn with_query<", "pub struct GeometryOwner")]:
    assert section(candidate, start, end) == section(original, start, end), start
assert candidate.count("extern crate semio_os_kernel as store;") == 1
assert candidate.count("use crate::authenticated_raster_cache::AuthenticatedRasterCache;") == 1
assert "if !self.hydrate(cx)?{return Ok(JobStep::Running(None))}Ok(self.advance(cx))" in candidate
assert "producer.snapshot_lease_issuer()!=Some(revision.issuer)" in candidate
assert "state.transfer(false)" in candidate and "self.deferred_transfer=Some(adopt&&!self.cancelled)" in candidate
assert candidate.index("session.close(&host,cx)") < candidate.index("producer.return_snapshot_from_hydration(&mut state.hydration_read", candidate.index("session.close(&host,cx)"))
assert "advance_original_with_rasters(cache,cache.revision(),cx)" in candidate
print("PASS: exact coordinator guard, geometry seams, raster authority and close ordering")
