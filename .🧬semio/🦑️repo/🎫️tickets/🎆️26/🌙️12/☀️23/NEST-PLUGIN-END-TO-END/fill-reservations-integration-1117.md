# Fill Remaining inventory and linked geometry

Nest2D and Nest3D distinguish waiting stock available to the solver from reserved copies. Both skip solver setup when all inventory is placed or reserved. When work is available, both warm-start against fixed placements, amend exclusions once, and stop stepping as soon as the eligible stock fits.

Nest3D captures linked part and container geometry through the host's child-content command path. New placements publish together in a guarded copy-state mutation that checks the expected waiting state and the affected inventory. The mounted command observes the captured child revision. Two metadata regression tests now initialize the spatial command session's preview-run field.

## Verification

- The ticket's planar and spatial harnesses passed against the actual fill helper bodies and real solver libraries. They check warm placement preservation, reservation exclusion, and the reservation-only early exit. The spatial harness also fits a mesh and checks that the result contains guarded waiting-to-placed additions. Typed harness adapters supply the editor boundary, so these runs establish solver behavior in isolation.
- The language-neutral fixture expectations were cross-checked against SQLite. Rust parsing, fixture paths, and diff whitespace checks passed.
- A native spatial regression covers a linked mesh capture and a peer reservation that rejects the stale fill mutation. Native and mounted execution are pending.
- The machine's latest compiler lease check was under the managed 8 GiB hard free-disk floor. Fleet status showed zero registered execution workers and HTTP 401 from the source scheduler. The Pages worktree was clean, and this pass produced no eligible build to stage there.

## Remaining work

Fill Remaining still runs synchronously. A resumable command needs bounded geometry capture and solver setup, progress, cancellation and retirement, with the captured source and child revisions checked before a single guarded publication. Nest3D currently warms the committed layout for Fill Remaining. Filling against active spatial previews needs an explicit rule for carrying the preview's warm positions forward to guarded publication. Native editor, mounted browser, and Pages deployment checks remain pending.
