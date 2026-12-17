#!/usr/bin/env python3
"""🧵 Witness the captured coordinator and staged raster ownership seam."""
from hashlib import sha256
from json import loads
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).parent / "🗑️generated"
ledger = loads((root / "draw-release-vector-reconciliation-dec12.json").read_text())["paths"]
ends = ("/exchange.rs", "/page_transfer.rs", "/blob_flow.rs", "/🖼️visible-raster-roots.rs", "/📥️raster-session.rs", "/🗃️raster-cache/🦀️.rs")
rows = {}
for archive in ("draw-page-scope-stage-dec12.zip", "draw-vector-phase-frames-e6a6987e1dae.zip"):
    with ZipFile(root / archive) as source:
        for name in source.namelist():
            if name.startswith("tree/") and name.endswith(ends):
                path = name[5:]
                body = source.read(name)
                assert ledger[path]["state"] == "needs-reconciliation" and ledger[path]["peer"] is None
                assert sha256(body).hexdigest() == ledger[path]["proposed"]
                rows[path] = body.decode()
assert len(rows) == 6
with ZipFile(root / "draw-raster-peer-owners-dec12.zip") as source:
    local = source.read("live/1").decode()
    peer_bytes = source.read("peer/6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106")
    peer = peer_bytes.decode()
    assert sha256(peer_bytes).hexdigest() == "6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106"
for name in ("snapshot_raster_session", "authenticated_raster_cache", "visible_raster_roots"):
    assert name in local and name not in peer
for name in ("fn hydrate(", "fn raster_phase(", "return_snapshot_from_hydration", "with_snapshot_raster_lookup"):
    assert name in local and name not in peer
assert "Ok(self.advance(cx))" in peer
assert "self.hydrate(cx)?" in local and "self.raster_phase(cx)?" in local
assert "SnapshotRasterSession" in next(body for path, body in rows.items() if path.endswith("/📥️raster-session.rs"))
assert "VisibleRasterRoots" in next(body for path, body in rows.items() if path.endswith("/🖼️visible-raster-roots.rs"))
assert "SnapshotRasterLookup for AuthenticatedRasterCache" in next(body for path, body in rows.items() if path.endswith("/🗃️raster-cache/🦀️.rs"))
assert "ReservedBlobPageExchange" in next(body for path, body in rows.items() if path.endswith("/page_transfer.rs"))
assert "PageTransfer" in next(body for path, body in rows.items() if path.endswith("/blob_flow.rs"))
assert "pub struct PageExchange" in next(body for path, body in rows.items() if path.endswith("/exchange.rs"))
print("PASS: six staged bodies match their proposed hashes; coordinator mounted lifecycle lacks raster admission and retirement")
