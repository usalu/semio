# raster-colour verdicts (tests-1)

Status 2026-12-23: fixes written, not compiled; raster-colour runs no raster builds (its two runs were stopped), raster-build's run verifies them. Paths are below `🧬️schema/🧬️mutations/`. No limit, check or test was loosened, removed or skipped.

| Test | Wrong part (code, schema, asset, test, harness) | Cause, with file and line | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |
| `apply_filter_tests::the_committed_quintets_are_a_print_of_the_leaf` | test | `🌈️apply-filter/🧪️tests/🦀️.rs`, `the_committed_quintets_are_a_print_of_the_leaf`: the leaf ran on the decoded before-document, whose image assets hold no pixels (`asset_shared` in `🔺️diff/🖌️repaint-canvas/🦀️.rs:38` reads the child's local owner), so every case with pixels became a no-op | it runs on the table's in-memory before-document, which is first asserted to print as the committed one; committed files unchanged | no |
| `fill_region_tests::the_committed_quintets_are_a_print_of_the_leaf` | test | same loop in `🪣️fill-region/🧪️tests/🦀️.rs` | same | no |
| `change_layer_adjustment_kind_tests_switches_the_tone_layer_from_levels_to_curves::{applies_to_committed_after, committed_diff_applies_to_after, inverse_restores_before, declared_outcome_holds, committed_json_is_canonical}` | test | `🎚️change-layer-adjustment-kind/🧪️tests/📈️switches/🦀️.rs`: snapshots with adjustment params were dropped; owned maps refuse a plain drop (`🧬️schema/🗺️owned-map/🦀️.rs:303`) | the test retires every snapshot it builds; assertions unchanged | no |
| `unit_tests::history_edit_inputs_resolve` (gradient-fill, retouch-stroke) | schema | `🌈️gradient-fill/🧬️schema/🔣️.json` and `🖌️retouch-stroke/🧬️schema/🔣️.json`: enum options and nested fields had no label | EN/DE labels added | yes: editing such a step in history now has labelled inputs |
| `unit_tests::history_edit_inputs_resolve` (change-layer-adjustment-parameter) | schema | `🎛️change-layer-adjustment-parameter/🧬️schema/🔣️.json`: `expected` and `value` take mixed types but asked for the `text` widget, which edits strings only | the widget key is removed from both | yes: the history editor offers no plain text box for these two |
| `binary_tests::raster_owner_caps_and_all_mutation_variants_retire_one_owner_per_grant` (25 of 30) | test | the variant list in `🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` was short | nothing by raster-colour: the gradient-fill and retouch-stroke rows are already in the current file | no |

Not colour, for the same `history_edit_inputs_resolve` run: change-layer-blend-mode, change-guides, change-layer-content. `retained_adjustment_parameters` is raster-build's.
