# GIS Integration Audit, December 10

Read-only inspection of the GIS plugin instructions, existing acceptance plan and prior ticket evidence. No live server or browser was started by this audit.

## Launch and acceptance

The full s shell is the primary integration route: `repo ./📜️script.ts dev playground s react prototype` (6070). Standalone GIS Map and Terrain use the same command with `gis2d` (6040) and `gis3d` (6083), respectively. Launch one server at a time after the signed Hub and trusted publication are ready. Run `repo tools exec node -- <ticket>/browser-acceptance.mjs <stage>` for each of `shell-first`, `shell`, `shell-index`, `gis2d`, and `gis3d`. The wrapper checks editor and viewer routes, histories, spatial interaction, terrain raster import/export and Space Index creation and reopen. See [browser acceptance plan](browser-acceptance-plan.md) for precise conditions and Chrome configuration.

## Evidence and gaps

- [December 9 status](gis-status-december-09-2205.md) records three Hub binary links, but retained preparation, catalog publication, Hub readiness, shell and signed browser stages were not proven. A link is not end-to-end acceptance.
- [Native contract drift](native-repo-contract-drift.md) records stale installed repo capacity contracts preventing growth and a blocked install; its observations are time-bound and require a current check. Recapture a retained cut after installing a matching generation.
- [Acceptance assertion audit](browser-acceptance-assertions-audit.md) notes exact persisted Map label/coordinates and signed Viewer scene/read-only enforcement lack a browser witness. The native Viewer scene law is narrower than a signed browser proof.
- [Selector audit](acceptance-selector-drift-audit-2026-12-06.md) found the map renderer attribute absent only for the optional `--expect-renderer` assertion; the standard GIS2D wrapper does not pass it.
- [Prior browser attempts](browser-lane-results.md) repeatedly failed before a server was served due to planning, capacity and source churn. Those attempts do not establish GIS UI failure or success.

## Checklist

1. Confirm the current source cut, installed repo contract, trust/session and Hub readiness; record the actual route and output.
2. Launch the shell and run all three shell stages, verifying exact artifact identity and persisted edits, role restrictions, undo/redo and raster re-export.
3. Run standalone Map and Terrain stages with their own servers, including pan/zoom, history, layer controls and raster edge cases.
4. Capture each stage verdict and any unverified content or read-only assertions; distinguish a failed prerequisite from a completed acceptance run.

## Retained Hub reuse inspection

At 02:19 UTC the managed cut directory contained only `cbf0fd777358` and lease metadata. Earlier linked cut `ecff845e5142` is absent; the December 8 report recorded its admission-protocol mismatch. The December 9 report records expiry and lane reclamation for `6df86a5d278c`. This inventory does not establish whether the current cut has a valid linked binary and receipts. The supervisor supports `--retained-hub[=<digest>]`, binds the shell to the private Hub source digest, and requires readiness. The retained catalog execution report says phase reuse is intentionally disabled by an attempt nonce until complete actor identity and verification receipt exist. Therefore neither the old link nor old preparation alone establishes a usable signed Hub; inspect current cut, binary and receipts before attempting the supported retained route.
