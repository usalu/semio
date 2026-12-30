# Allowed stock, quality and warm setup

Nest2D now exposes each part's allowed stock IDs and optional minimum quality grade in the inspector and command arguments. An empty authored list allows all stock. A nonempty list stays restricted even when no listed target exists. Deleting the only permitted target leaves the part waiting, and undoing the deletion or recreating that ID restores eligibility. The document still stores its existing list of IDs, including temporarily absent targets. The solver's candidate filter and independent verifier agree. Explicit placement and canvas drops also respect the restriction, while an in-progress drag can preview its position.

Nest3D setup now converts warm placements one at a time and includes those units in the preparation stage. The initial validation and input copy, model construction, warm sorting and pruning, lane construction and final materialization remain synchronous.

## Verification

The standalone planar harness compiled the real solver and exercised the current stock-ID mapping on a live delete and re-add. The real verifier also rejected a forced placement on the unlisted sheet. A second case checked minimum-grade behavior against graded stock. An independent SQLite query confirmed the eligible-target outcomes, and the actual SQLite schema keeps allowed IDs without a foreign key to live stock. The spatial harness passed sliced warm setup, layout equivalence, fill resumption and source checks.

Twelve Rust modules parsed, both new JSON fixtures parsed, and git diff whitespace validation passed. The inspector, undo and editor-route regressions still need a native build.

The local storage sample recorded 6,259,064,832 free bytes against the 8 GiB compiler gate. The fresh fleet scheduler status request returned HTTP 401. The GitHub Pages worktree was clean during this pass. No fresh native/browser release was staged.
