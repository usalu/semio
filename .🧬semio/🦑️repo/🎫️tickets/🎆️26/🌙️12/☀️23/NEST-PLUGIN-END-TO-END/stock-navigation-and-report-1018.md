# Spatial stock, report, and navigation

- Spatial container metadata now uses a compact guarded operation and diff. Extracted patch checks cover undo, primitive resize, linked scale, and quantity edits in both application orders. Native serialization, reload and mounted tests remain pending.
- Spatial reports use one engine audit for authored inline geometry and captured linked geometry, preserving authored totals if exact geometry is unavailable. The engine is built once to derive both cargo and violations on this report path. The detached SQLite fixture passed for volume, fill, centroid and height, and the missing-geometry fixture passed for authored totals. A native regression compares linked and inline reports and body bounds; it has not run.
- Spatial mesh bodies use already-computed local bounds for identity or negated-identity quaternions. Nonidentity rotations continue to use exact transformed vertices.
- Planar and spatial keyboard traversal now enters a selected part kind at its first copy or moves backward to the preceding copy. Spatial navigation continues to prefer explicitly selected copies. The spatial SQLite and extracted Rust check passed 13 vectors and an empty catalog. The planar focused check is documented in [planar waiting reservation and keyboard selection](planar-waiting-reservation.md).
- Waiting reservations have a shared language-neutral fixture and reference oracle, including stale placement/pin races, atomic group refusal, undo, and quantity shrink. The 11 reservation and three quantity cases passed in SQLite. Persistent reservations are still an open editor and solver feature.

## Integration and delivery

The routed Go journal verification completed its process but failed before tests because the runner passed emoji path segments as a Go import path. The logged missing-host-export error is not present in the current live source. A focused Go fallback using exact current sources under temporary ASCII package names is waiting for its own capacity admission. It is not a Nest build.

The current workspace remains under the native compiler disk requirement. No fresh native editor tests or mounted current-source browser acceptance ran. The earlier component release stopped at descriptor-emitter admission. The Pages checkout is clean, with no new release staged.
