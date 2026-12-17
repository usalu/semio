# fix2d original emission (2026-12-11): NOT fixed, premise corrected, no source change

## Result
No source file changed. The law `original_node_emission_publishes_and_undoes_with_exact_receipts` stays red. The requested fix ("mirror how 3D and 5D fund apply_diff and preparation") has no template: 3D and 5D do not fund it.

## Evidence (read this session)
- 3D (`🧊️3d/.../✏️editor/📬️store-preparation/🦀️.rs`, Config line 106, Play `advance_prepared` 292-326) and 5D (`🖐️5d/.../✏️editor/🧰️kit/💾️store-preparation/🦀️.rs`) run `inverse`, `apply_diff_cold` and `prepare_one_item` and return `RetainedCloneProgress::default()`, exactly like 2D. They are green only because no heap-observer law exists for them (the only `observe_heap_allocations_on_this_thread` use in the puzzle plugin tree is the 2D emission test). `funded-kits-audit.md` (PUZZLE-PLUGIN-PERFORMANCE-END-TO-END) says the same.
- The only funded one-item apply cursor in the repo is raster (`RasterOneItemApply`, `🧩️mutation-candidate`, 752 lines, plus the 393-line resident store preparation with `OriginalPublicationAssembly` and sealer). It is a bespoke per-kind cursor.
- No puzzle kit has `RetainedDiff` or `RetainedMutation`. 2D only has partial fragment applies under `🧬️schema/🔺️diff/🧳️retained` (meta, nested lists, nodes), written Dec 10 03:54; the framework keyed list diff apply (`RetainedListDiffApply`, retained2d-9) exists but is unmounted.
- Announcement flush (turn 1) was already fixed by the flush lane: `StoreLog::authored_operations` encodes envelopes only with a backbone attached (flush-report.md). It cannot be measured until turn 0 is paid, so no framework-paid flush is needed beyond that.

## Cause (unchanged, confirmed by heap2d/fund2d numbers)
Turn 0 unpaid: `mutation.inverse` 1932/958, `apply_diff_cold` 11643/5254 (`Arc::make_mut` deep clone + apply + `forget_derived`), `prepare_one_item` 14279/7993. All posted as default progress.

## Why I did not mount a fix
- The law is exact (requested and released bytes per turn), so partial funding or a measure-and-report step in the kit is the rejected test-observer hack; a computed byte estimate cannot be exact.
- Lawful route = `retained2d-design.md` sections 3 to 10: `RetainedDiff for Puzzle2dDiff` (5 keyed lists, 5 row patches), `RetainedMutation` with 36 leaf decide/inverse/close preparations, stepwise snapshot clone authority, `Puzzle2dOneItemApply`, raster-shaped resident parent with `advance_publication`. Prior lanes sized it at several thousand lines of quote-exact code and ten or more 15 to 35 minute builds. "No dual route" makes it all-or-nothing (all 36 kinds before the cold `advance` is removed), so it cannot land in one bounded session without leaving dead or half-mounted code.
- Native runs queue (position 3 at last check). Baseline run `🗑️generated/o2d-1.log` was started and was still queued when I stopped; delete it with the other generated logs at ticket close. No 2D editor test was touched, so none needed rerunning.

## Next step
Dedicated lane following design section 10, step 1 first: finish the keyed list `RetainedDiffApply` mounting for `Puzzle2dDiff` (meta, target regions), with frozen per-kind JSON cases cross-checked against cold apply, then nodes/edges, leaves, cursor, and one mounting step that deletes the cold calls. Verify first that `RetainedClone` on `Puzzle2dSnapshot` yields a stepwise clone authority.

## Touched files
None (this report and `🗑️generated/o2d-1.log` only).
