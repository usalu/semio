# wfc-fem cells

**Paused 2026-12-24 ~04:10** by the coordinator (`fleet-turns.py`, `../paused-sessions.txt`): the shared stdio code is tested first. Wait for the coordinator's message.

No cell is done. Nothing has compiled, so no round trip or third-party oracle has run.

| artifacts | state | per-cell detail, n/a reasons |
| --- | --- | --- |
| wfc 2d, grid2d | written, mounted (`orphans.py` 0, `mesh-matrix.py` complete) | `cells-wfc2d.md` |
| wfc bitmap | written, mounted | `cells-bitmap.md` |
| wfc 3d, grid3d | written | `cells-wfc3d.md` |
| fem 2d, fem 3d | written | `cells-fem.md` |

## When resumed, in this order
1. wfc 2d: fleet `test-file` on `◻️2d/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` (runs the whole lib); fix; then grid2d, 3d, grid3d, bitmap, fem 2d, fem 3d.
2. Before each build: `orphans.py 🀄️wfc` / `🏗️fem`, and `repair-manifests.py` if a manifest lost entries.

## Open beyond builds
- fem 3d binary glb not written (JSON glTF only; check wfc 3d too). fem 2d dwg import not wired.
- DWG tests check the header only; `acadrust` 0.5 can now serve as the third-party reader.
- Loss notices on downloads (`ArtifactDownloadOutput::with_notices`, brief.md) not checked in these packages.
- Shared: `SemioImageToGif` turns opaque black transparent when the image also has transparent pixels (bitmap writes (0,0,1) and reports it). fem structure schema files older than their users (blocker g1-m21-378).
