# World3d mesh table contract

Browser `World3dHost/🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts` rebuilds the table when `meshesJson` changes, retaining records by exact per-mesh wire text. Omitted entries do not remain in the returned table; returning a page may require rebuilding geometry. Last-picture storage captures meshes and instances together. Every current instance meshId must be present in the same scene, including the unit mesh used by cages and obstacles, and staged/held bodies.

`World3dHost/🛤️tool-run-trace-lane/🟦️.tsx` resolves `instance3d` trace records by numeric mesh table index. Filtering or reordering can change that meaning while a trace is resident. A scan found no explicit `Instance3d` producer in current Nest 3D Rust, so this is a framework contract risk, not an observed Nest trace failure. Preserve or remap any such index-based references atomically if introduced. The public all-mesh export can remain separate.

Add tests for complete instance-to-mesh references and stable IDs, page A→B→A, load playback, held/staged and linked child replacement; a mounted browser test should verify geometry and picking after removal/reintroduction. Existing `🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes/🟦️.tsx` tests lane assembly, and `🎨️paint/🦀️.rs` contains streamed mesh payload tests; neither alone demonstrates this scenario. No edits or tests were made.
