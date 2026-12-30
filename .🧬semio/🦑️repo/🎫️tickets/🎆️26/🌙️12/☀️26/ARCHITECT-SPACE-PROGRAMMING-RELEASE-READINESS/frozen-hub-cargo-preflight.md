# Frozen Hub Cargo preflight

The selected component pass planner filters packages, but retains each actual owning workspace manifest. Architect declares the Hub Cargo workspace. The driver remaps the manifest and package paths into frozen source cut `0338d896189e`. The managed unit planner captures `cargo metadata --format-version=1 --locked --offline` with the original selected manifest before unit planning; the pass itself uses `cargo build --locked --manifest-path` and selected packages. No isolated workspace construction was found in that route.

The frozen Hub workspace includes Lowpoly, whose path dependency chain reaches the absent Lowpoly dispatch manifest. This is the same cut where Hub lock settlement already reported that missing path. Selecting Architect alone does not remove that workspace metadata exposure. Memo validation may affect whether metadata is re-run, so this is not a claim that the active run has already failed.

For a normal new source capture after restoration, the retained release descriptor emitter is a candidate for reuse: `ensureFreshDescriptorEmitterV1` checks its existing executable, compiler receipt and current source/Cargo freshness, rebuilding when the checks fail. It does not guarantee reuse or waive the new snapshot and provenance checks. No build was launched and no cut modified.
