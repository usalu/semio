# retained2d-1 report

## Result: clone-authority check done; step 2 (RetainedDiff for Puzzle2dDiff) NOT implemented. No source file changed.

## 1. Clone-authority check
- `Puzzle2dSnapshot` derives `semio_framework_value::RetainedClone`; the derive yields `type Cursor: RetainedCloneCursor<Self>`, a full stepwise authority (`advance_demands`, `advance_work_demand`, `advance_into`/`recover`, `close_demands`/`close_into`, `output_ready`, take, `terminal_is_empty`), not a one-shot clone. `PagedList` has its own cursor (`PagedListCloneEngine`). Verdict: no hand-written authority needed.
- Evidence run (`native-tests.sh`, lib of `.../📸️snapshot/🧪️tests/🧬️retained-clone`): 27 pass, 2 FAIL (pre-existing, nothing was changed by this lane):
  `history_edit_puzzle2d_retained_snapshot_clone_preserves_native_ownership_and_cancellation` and
  `history_edit_puzzle2d_borrowed_mutations_clone_every_authored_leaf_with_exact_retirement`.
  Both panic at the `settle_clone` close-quote assertion (`copy<=bytes && capacity<=bytes && release<=bytes && copy+capacity+release<=4096 && depth<=128`, test file line 50): a close-turn quote of the derived cursor exceeds the 4096-byte turn bound. The one-item route needs bounded close turns, so this must be triaged (which quote exceeds, probably a PagedList/PagedUtf8 close demand) before the apply cursor is built. Log: `T/🗑️generated/retained2d-1/clone.log`.

## 2. Why step 2 was not written (findings that change the design)
- The design's primitive `RetainedKeyLookup` (framework `🔎️key`) is bound to `Vec<R>` rows and `String` keys. 2D uses `PagedList<..>` and `PagedUtf8`, so it cannot be used. The usable precedent is 2D's own `🧬️schema/📸️snapshot/🔎️lookup` (`Puzzle2dIdentifierComparison`, bounded 64-byte funded compare) and `DrawingOriginalLookup` in the drawing plugin.
- `RetainedPatchDiffApply` / `retained_row_patch!` only handle patches whose fields are `Option<T>` swapped into same-typed row fields via `RetainedFieldPreparation<T: RetainedClone>`. Puzzle2dDiff fields are delta types (nodes/edges/regions/meta.kind_compatibility), not setters, and the patch/delta types do not derive `RetainedClone`. Scalar row patches (`Puzzle2dNodePatch` etc.) could use it with the row as `R` (projected from the post via `RetainedCloneRef::project`), but need `RetainedClone` derives on the patch records and key-located row projection.
- In-place list edits have funded primitives: `PagedListEditCursor::{insert,remove}` + `step_demand/step`, `get_mut_source_step`, `PagedList::reserve_one_funded`, `pop_source_step`; (`PersistentSplice` is for `PersistentList`, not `PagedList`).
- Layout/drawing/zip precedents show a keyed-list apply is 1000+ dense lines (layout `keyed-plan`, `list-move`, `collections`), each turn grant-exact (`retained_mutation_demand_fits`, `RetainedCloneProgress` receipts, `retained_routed!` recover paths, close ladder, Drop assertion). Test scaffolding (`FixtureSource`, `PostFixture`, `drive_reply`) lives in framework dev crates the 2D crate does not depend on yet. Plus full-workspace compile of the 2D tree takes about 30+ min per cold build on the serialized queue, so test-first iteration over ~7 fragment families did not fit.
- Writing unmounted, uncompiled/untested framework contract code would have left dead, unverified code, so nothing was added.

## Exact next step
1. Triage the two failing `retained-clone` tests (above): print which `close_demands` quote breaks the 4096-byte bound; fix it in the cursor owner (framework) or the derive-generated cursor. This blocks any funded close ladder for the 2D clone.
2. Add `semio_framework_value::RetainedClone` derive to `Puzzle2dDiff`, the five deltas and the `*Patch` records (schema `🧬️schema/🔺️diff/🦀️.rs`), plus dev-deps for `FixtureSource`/`PostFixture`/`drive` in a new test crate `🧬️schema/🔺️diff/🧳️retained/🧪️tests`.
3. First fragment: `meta.manifest_id` + `kind_catalogs` via `retained_row_patch!` over a `Puzzle2dMeta` projection, with frozen per-kind JSON cases and the `apply_diff_cold` cross-check (heap observer in tests only). Then target-regions (keyed delta, `Puzzle2dIdentifierComparison` + `PagedListEditCursor`), then nodes (scalar patch, handles, insertion/removal), edges.
4. Do not mount until all families are funded (design step 5).

## Not run
2D unit lib 119/120 and 2D/5D `apply-sharing` tests (no source changed, so unaffected).

## Files
Created: `T/retained2d-1-report.md`; generated log `T/🗑️generated/retained2d-1/` (clone.log, clone.out; delete when ticket closes).
