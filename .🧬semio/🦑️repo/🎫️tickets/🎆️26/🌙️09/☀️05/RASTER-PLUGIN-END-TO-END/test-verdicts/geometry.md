# raster-geometry verdicts (tests-1)

Nothing here is compiled or re-run yet. Paths are below `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.

| Test | Wrong part (code, schema, asset, test, harness) | Cause, with file and line | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |
| geometry `a_selection_transform_moves_the_selection_with_the_pixels_and_undoes` | code, test | `✏️editor/🎮️commands/🫳️transform-selection/🦀️.rs:238` built packed spans with `from_value`, which always refuses; the test decoded them the same way | new `RasterSelectionSpans::from_rows` (`🧬️schema/🎯️selection/📦️coverage/🦀️.rs:45`), `into_parts` (transform-selection `:176`) moves the selection into the config edit; test builds and retires its spans | yes: every free transform of a selection failed |
| geometry `every_other_geometry_command_undoes` | code, test | same (its pixel nudge moves a selection) | same | yes: nudging a selection failed |
| mutations-pixels `transform_image` `the_committed_quintets_are_a_print_of_the_leaf` | test | read fixtures from a folder that no longer exists | repository root path, pixel case harness as `apply_filter` | no |
| mutations-pixels `transform_image` `the_inverse_restores_the_exact_prior_image_extent_and_placement` | test | dropped leased image payloads without retiring them | undo mutations retired | no |
| raster-model `populated_document_round_trip_and_reparse_refusal_retire_snapshots` | asset | both `🖼️assets` examples lacked the required `clipping` (`🧬️schema/📐️layer-model/🦀️.rs:311`) | `clipping=false` added | yes: the examples did not open |
| commands-2 `demo_example_document_carries_its_media_in_the_pool`, `emblem_study_switches_with_materialized_media`, `switch_compares_document_and_materialized_asset_identity` | asset | same | same | yes: choosing an example failed |
| editor-tests `retained_route_dispositions_are_exact_and_exhaustive` | test | expected only the artifact lane for every geometry tool | exact lanes per tool | no |
| editor-tests `history_edit_inputs_resolve` (change-guides leaf only) | schema | `axis` had no label in `🧬️schema/🧬️mutations/📏️change-guides/🧬️schema/🔣️.json` | EN/DE labels for `axis`, its options and `position` | yes: a guide edit in history had no form |
| raster-diff `every_pair_of_moves_absorbs_to_the_sequential_result_and_inverts` | code | apply detached moved layers in row order, so a layer inside an already detached group was "carried" (`🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs:311`); a removed layer inside a moved group would have survived; "beneath itself" was judged on the base tree only | leaving layers detach deepest first; the ancestor check stops at a group that itself moves; new test `moves_and_removals_inside_a_layer_that_also_leaves_compose_and_invert` | yes: composed moves (history editing, undo of several moves) could be refused |
| raster-diff `removal_inverse_reinserts_the_base_subtree_at_its_base_address` | test | it wanted remove + reinsert to sum to nothing; `absorb` has no base tree and keeps it as a replacement | asserts the exact replacement and that applying it restores the base (`🧪️tests/🔬️layer-tree-delta/🦀️.rs:89`) | no: the undo itself was already right |

## Where the changed expectations come from

- Route lanes: `✏️editor/🎮️commands/📐️geometry/🧵️work/🦀️.rs:213` (`PUBLICATION_CONTRACTS`: `transformSelection` and `nudgeLayer` publish artifact and config) and `:146` (the job publishes the moved selection as a config edit).
- Removal then reinsertion: `🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs:19` (`remove∘insert (same id) → replacement`).

## Handover

The two `raster-diff` rows are owned by raster-build's agent (with the ungroup inverse). My edits to `🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs` and its `🧪️tests/🔬️layer-tree-delta/🦀️.rs` are still in place and were reported to raster-build; their verdict replaces these two rows if it differs.

## Related, not a Rust test of mine

- `history_edits_end_to_end`: the "base document does not load" cases should clear with the example fix; its label and widget cases are other leaves.
- TS fault notice test: run `apply-stroke-fault-notices.py` with the second-wave mount.

## Changed expectations, live stroke preview (not failures)

| Test | Changed | Where the rule changed |
| --- | --- | --- |
| `🖌️tools/🧪️tests` soft ramp | fixture `soft.profile` at distance 23: 43 → 21; checked exactly against the live stroke | preview now uses the kernel ramp (`✍️editing/🖌️live-stroke/🟦️.ts`), not six stacked strokes |
| `🖱️selection-focus` "draws once per frame" | `putImageData` rectangle instead of `lineTo` count | same file, the preview writes pixels |
| `🖱️selection-focus` color picker | fake canvas returns the cropped pixel | eyedropper reads a 1 × 1 canvas (`✍️editing/🟦️.tsx`, `sampleLayer`) |
| `🖌️live-stroke/🧪️tests` clone parity | overlay case removed, replaced by exact layer-pixel parity in `🪛️retouch.ts` | retouch previews real pixels (`LiveRetouch`) |
