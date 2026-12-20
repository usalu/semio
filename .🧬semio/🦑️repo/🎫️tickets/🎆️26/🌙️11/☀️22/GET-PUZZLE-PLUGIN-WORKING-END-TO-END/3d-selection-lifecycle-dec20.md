# Puzzle 3D lifecycle selection evidence

The previous pass repaired dependency preflight and left current runtime acceptance open. This pass found a concrete acceptance defect in the React 3D lifecycle. The production world host serializes its painted selection as `selectedIds` in `data-selection-json`, while the lifecycle read `ids` and substituted an empty array. A clear-selection step could succeed without an actual clear, and a real pick or clipboard selection could never satisfy the expected ID.

The lifecycle now reads `selectedIds` and polls through an unavailable observation. Only a published empty list confirms a clear. The regression uses the actual production world selection serializer for populated and empty lists and independent neutral fixture cases for missing or invalid observations. The owning Puzzle Vitest run passed 60 tests across 16 files, including both new cases.

The mounted Source handoff regression now also exercises cumulative overflow. Inside the retained loan the fixture overflows the copy receipt, verifies that the same outcome remains resident, restores the fixture counter, and retries the funded handoff. Rust syntax parsing passed. Locked offline Cargo still stops before compilation on `pin-project-lite` 0.2.19, so the new Rust case has no execution verdict.

The fleet probe found the configured remote execution service unavailable. The graph service has a separate authenticated planning and capacity lifecycle. Inspection found no supported in-process planning route for these producers. Fresh WASM publication, activation, and the six React journeys still require actual execution. The lifecycle regression establishes the DOM observation contract without producing a browser verdict.
