# Rectangular stock canvas resizing

Selected rectangular stock displays right edge, top edge and opposite corner handles. The origin remains fixed by the rectangle schema. Dragging previews its dimensions, publishes a retained resize leaf to the running nesting job, and commits one conditional shape event on release. Cancellation, invalid size, and a conflicting outline discard the gesture. Non-shape stock fields remain untouched by the conditional mutation.

The language-neutral fixture is checked independently by stock-resize-oracle.cjs with polygon-clipping. The focused Rust test covers preview, release, cancellation, invalid dimensions, preserved cost, and conflicting geometry. Nightly rustc parsed all modified Rust files; full native build depends on the shared build capacity.


## Resident solver and commit integration

The retained resize leaf now passes through the conditional ResizeStock mutation contract. The resident run overlays it over the committed stock snapshot, retargets the planar solver, and drops the overlay on cancellation or when committed dimensions no longer match. While the effective stock differs from the committed snapshot, the job retracts provisional placement operations and still publishes geometry and progress for the live preview. The inspector width and height controls use the same conditional event.

The mutation validates against the application-time document, preserves quantity and metadata, and guards its inverse. A focused Rust harness exercised the actual successor and held-overlay functions with an independent SQLite comparison. Ajv validated the leaf and aggregate JSON Schemas. The focused native job and mutation regressions are authored but have no completed native test result.
