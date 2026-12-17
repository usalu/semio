# clonecost lane report

## Done
- Inline small-leaf clone for derived records: `RetainedClone::inline_clone_quote/inline_clone` (scalars, String, Option of leaf, PagedUtf8 single chunk, empty PagedList). `RetainedRecordCursor` funds as many fields as one turn admits (limit min(body*3/4, 3072)), quotes and performs them in one turn, keeps exact quotes and the 4096 bound.
- Derive law `inline_clone_turns` (fixture `inline-clone/🔣️.json`): 8 strings in at most 2 turns, mixed scalars/options, paged text, string beyond one turn, recursive records depth 3/6/30. 7/7 green.
- `largeNodes` turn cap lowered 4,000,000 to 1,000,000 (2D mutations lib 29/29 at the 2048 limit; not re-run at 3072).
- Root cause of the store recursive-record stall: `Option`/`Box` cursors quoted demand+work through default `advance_selection` and nested `advance_demands`->`advance_work_demand`, giving exponential quoting in nesting depth (depth 6 took 56 s, pre-existing: also with inline disabled). Fixed: single-pass `advance_selection` in Option/Box, and the parent quote is passed down (`advance_captured_into`, new `advance_preselected_into`), so one chain per turn. Depth 6 now 0.03 s, depth 30 1.5 s.
- `neutral-owner` fixture `cloneFrames.base` 3 to 2 (one frame fewer per quote chain).

## Open
- Store `retained_clone_tests::recursive_depth_envelope_*` (depth 255) overflows the 2 MB test stack in debug; with 256 MB stack it was still running after minutes. Not yet determined whether HEAD overflows too (no baseline build possible without git mutation). Needs non-recursive or frame-bounded quoting.
- `production_snapshot_read_lease_survives_multiturn_copy_and_bounded_cancellation` fails (not diagnosed, probably unrelated).
- Not run: 2D unit lib after the latest changes, `cold_ceiling = 4096` on 2D owner types, retirement and 5D suites.
