# Curve priority: live production seam

The requested priority modes are not implemented. No product schema, UI or solver was changed: each of the visible choices would require more than an independent reorder.

The live engine's `Nester::advance` reads `problem.elements[next]` and increments `next`; `warm_placement_states` and `warm_placement_after` decide whether a retained warm row is visible by comparing its authored index with that same cursor. A shortest-first order of copies 1, 2, 0 would make that comparison incorrect. The preparation reserves pins and compatible warm placements first, which must remain true under the new ordering.

`LinearSolve::advance` appends every placed or unplaced result as it is computed. The active job's `emit_linear` checks `linear_batch_matches` against the next contiguous authored segment before appending. The fixture `curve-priority-prefix-cases.json` exhibits the conflict: a result for copy 1 is not an accepted first segment; after all three copies resolve, placed [1,2] and unplaced [0] do form a valid authored partition. `curve-priority-prefix.test.ts` uses an independent SQLite-authored ordering to check these cases. It is an oracle for the seam, not a product test.

The complete implementation must first add and persist the priority to the schema, source identity and guarded plan event. It then needs a paid stable ordering owner retaining source indices and a separate processed-position map, followed by bounded authored-index result staging and chunk traversal. It must preserve pinned and accepted warm identity/poses, progress and cancellation, and make `rebind` and `hold` retain old owners until funded retirement rather than replacing them immediately. The current Finish path still calls synchronous `Nester::with_pins`/`prepare_warm`, and its collections and retirement do not provide original allocation/release receipts. Adding the new index without that owner would introduce another unpriced allocation and drop. See `curve-paid-frontier.md` and `curve-priority-contract.md` for the shared lifecycle and UI/codec test boundary.

The SQLite test was requested through the managed Bun tool; its actual outcome is recorded separately when available. It cannot establish engine, event, mounted UI or compile behavior.

The five fixture cases matched the authored-prefix rule in a direct read-only JavaScript evaluation. The managed Bun/SQLite test did not start while waiting for machine capacity and was cancelled after 62 seconds to avoid competing with the native build; SQLite execution and all production behavior remain unverified.

At 19:09 UTC the repository-managed focused Bun run completed with one passing test and five SQLite-backed assertions. This verifies the fixture's authored-prefix conflict only. There is still no production priority implementation.

## Implementation checkpoint, 2027-01-01

The Curve snapshot now persists Input, LongestFirst or ShortestFirst. All five authored JSON schema definitions require one of those values. SQLite uses a constrained column and reconstructs the typed value; the source identity incorporates the order. The current example and mutation and result fixtures were updated. Ajv validated the five plan definitions, the complete example and the guarded change-linear before/after, mutation and diff. Direct SQLite persisted the three values and rejected an unknown one. Four independent SHA-256 source vectors now verify the new identity including distinct orders.

The engine and inference changes introduce a separate bounded processing order, authored-prefix staging, and intermediate preview projection. The existing job still consumes the authored prefix for publication. The focused real Rust harness requested a 512 MB grant and has not run. The bilingual inspector selector and command tests are staged for application once the solver path is verified. Full native, mounted and paid lifecycle verification remain open.

## Editor wiring and browser acceptance

The inspector shows the localized processing order for Curve mode. The shared `change-rules` command also exposes Curve mode, gap and priority. The dispatcher publishes one guarded `ChangeLinear` when the selected order changes. The UI fixture covers all three choices in English and German and excludes the field from sheet mode.

The `--curve-order-live` mounted probe expands the Short rail inventory, starts a live solve, switches to Shortest first, checks the same run is still active, and checks that the authored curve is preserved. Its modules loaded successfully in `20270101T052329452Z-95077-mp4fpf`. Independent SQLite reference and source-identity checks passed in `20270101T052329434Z-95079-vm5qzk` and `20270101T052329434Z-95078-4ptf04`. The current release and the standalone native priority check are still running or queued. The inspector changes need a new frozen cut and mounted verification.

## Inference contract verification

The independent Ajv matrix initially reproduced the inference-specific schema rejecting an otherwise valid authored Curve plan with a processing priority. That standalone inference input schema now uses the same required enum as the snapshot, mutation and diff. The separate low-level engine Problem geometry schema still supplies its ordering through the engine API, so its geometry fixture needs no plan field.

The six contract surfaces accept Input, LongestFirst and ShortestFirst. All reject a missing or unrecognized priority. The negative reproduction and corrected comparison are recorded in 20270101T061818966Z-24926-b8oqi7 and 20270101T061845241Z-26374-kfmdui. The maintained Ajv check is nest-release/curve-schema-contract.mjs.
