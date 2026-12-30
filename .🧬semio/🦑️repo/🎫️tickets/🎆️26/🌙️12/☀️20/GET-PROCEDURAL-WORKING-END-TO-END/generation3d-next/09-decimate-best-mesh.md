# 09 Decimate: best mesh plus achieved ratio

- A decimation that runs out of admissible collapses now returns the best mesh (kernel job and journal gesture). `MeshRefusal` (only `DecimationShortfall`) is removed.
- New `MeshDecimation` (contract) with `achieved_ratio()` and `adjusted()` (English, German). `HalfedgeMesh::decimate[_with_progress]` and `MeshOverlay::decimate` return it.
- Flow `brep.mesh.decimate`: a `00-result-notices` notice `mesh.decimate.targetMissed` (params `requestedRatio`, `achievedRatio`, `faces`); no extra outputs. **Apply after `00-result-notices.patch`.**
- Lowpoly decimate: `Effect::Notify` carrying both texts on two lines, because the command handler has no locale.
- Fixture `shortDecimation.achievedRatio`, Rust and TypeScript tests. The TypeScript oracle reuses the existing collapse proof.

Not run (no builds). Verdict needed: mesh kernel unit, journal, jobs and modeling tests; `polygon-kernel/🟦️.ts`; flow mesh extension tests; generation3d `mesh-support`; lowpoly commands.
