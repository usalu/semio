# Curve priority: live production seam

The requested priority modes are not implemented. No product schema, UI or solver was changed: each of the visible choices would require more than an independent reorder.

The live engine's `Nester::advance` reads `problem.elements[next]` and increments `next`; `warm_placement_states` and `warm_placement_after` decide whether a retained warm row is visible by comparing its authored index with that same cursor. A shortest-first order of copies 1, 2, 0 would make that comparison incorrect. The preparation reserves pins and compatible warm placements first, which must remain true under the new ordering.

`LinearSolve::advance` appends every placed or unplaced result as it is computed. The active job's `emit_linear` checks `linear_batch_matches` against the next contiguous authored segment before appending. The fixture `curve-priority-prefix-cases.json` exhibits the conflict: a result for copy 1 is not an accepted first segment; after all three copies resolve, placed [1,2] and unplaced [0] do form a valid authored partition. `curve-priority-prefix.test.ts` uses an independent SQLite-authored ordering to check these cases. It is an oracle for the seam, not a product test.

The complete implementation must first add and persist the priority to the schema, source identity and guarded plan event. It then needs a paid stable ordering owner retaining source indices and a separate processed-position map, followed by bounded authored-index result staging and chunk traversal. It must preserve pinned and accepted warm identity/poses, progress and cancellation, and make `rebind` and `hold` retain old owners until funded retirement rather than replacing them immediately. The current Finish path still calls synchronous `Nester::with_pins`/`prepare_warm`, and its collections and retirement do not provide original allocation/release receipts. Adding the new index without that owner would introduce another unpriced allocation and drop. See `curve-paid-frontier.md` and `curve-priority-contract.md` for the shared lifecycle and UI/codec test boundary.

The SQLite test was requested through the managed Bun tool; its actual outcome is recorded separately when available. It cannot establish engine, event, mounted UI or compile behavior.

The five fixture cases matched the authored-prefix rule in a direct read-only JavaScript evaluation. The managed Bun/SQLite test did not start while waiting for machine capacity and was cancelled after 62 seconds to avoid competing with the native build; SQLite execution and all production behavior remain unverified.

At 19:09 UTC the repository-managed focused Bun run completed with one passing test and five SQLite-backed assertions. This verifies the fixture's authored-prefix conflict only. There is still no production priority implementation.
