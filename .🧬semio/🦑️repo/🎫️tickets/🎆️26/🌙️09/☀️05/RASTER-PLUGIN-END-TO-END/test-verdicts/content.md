# Verdicts: content session

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. The Rust has not been recompiled since these changes; only the leaf's TypeScript test ran (7 pass, 0 fail).

| Test | Wrong part | Cause, with file and line | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |
| `change_layer_content_tests::the_committed_vector_applies_and_inverts` | test | `X/🧬️schema/🧬️mutations/🔤️change-layer-content/🧪️tests/🦀️.rs` (`with_assets`, `replay`, `undo`) folded snapshots that own image payloads and let them drop; `X/🧬️schema/🖼️image-payload/🦀️.rs:70` panics on a payload dropped without retirement | Test now retires every snapshot, mutation and diff it creates (`retire_raster_snapshot`, `retire_raster_mutation`, `bridge_step`, which retires its diff). Every assertion kept | No |
| `change_layer_content_tests::the_sparse_diff_is_the_committed_one` | test | `X/🧬️schema/🧬️mutations/🔤️change-layer-content/🧪️tests/🦀️.rs` (`with_assets`, `replay`, `undo`) folded snapshots that own image payloads and let them drop; `X/🧬️schema/🖼️image-payload/🦀️.rs:70` panics on a payload dropped without retirement | Test now retires every snapshot, mutation and diff it creates (`retire_raster_snapshot`, `retire_raster_mutation`, `bridge_step`, which retires its diff). Every assertion kept | No |
| `change_layer_content_tests::inverse_sums_to_the_negative_diff` | test | `X/🧬️schema/🧬️mutations/🔤️change-layer-content/🧪️tests/🦀️.rs` (`with_assets`, `replay`, `undo`) folded snapshots that own image payloads and let them drop; `X/🧬️schema/🖼️image-payload/🦀️.rs:70` panics on a payload dropped without retirement | Test now retires every snapshot, mutation and diff it creates (`retire_raster_snapshot`, `retire_raster_mutation`, `bridge_step`, which retires its diff). Every assertion kept | No |
| `change_layer_content_tests::every_shared_case_applies_or_is_refused_and_undoes` | test | `X/🧬️schema/🧬️mutations/🔤️change-layer-content/🧪️tests/🦀️.rs` (`with_assets`, `replay`, `undo`) folded snapshots that own image payloads and let them drop; `X/🧬️schema/🖼️image-payload/🦀️.rs:70` panics on a payload dropped without retirement | Test now retires every snapshot, mutation and diff it creates (`retire_raster_snapshot`, `retire_raster_mutation`, `bridge_step`, which retires its diff). Every assertion kept | No |
| `unit_tests::history_edit_inputs_resolve` (only the `change-layer-content` leaf) | schema | `X/🧬️schema/🧬️mutations/🔤️change-layer-content/🧬️schema/🔣️.json:80` declared `"widget": "group"`, which is not a declared widget (`🧰️framework/🔨️modules/🛂️manifest/🔡️mutation-inputs/🦀️.rs:664`) | `"hidden"`: the text or shape union has no history form. The test stays red for five other leaves that are not this session's | Yes: the history panel could not build the inputs of a text or shape edit |

## Why the editor releases the images and only the test did not (from reading, not from a run)

- **Displaced documents:** the store retires each snapshot it replaces (`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🦀️.rs:603-605`, and on drop), and for raster that is `retire_raster_snapshot` (`X/🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs:390-392`).
- **Operations:** the aggregate declares `retire_cold = retire_raster_mutation` (`X/🧬️schema/🧬️mutations/🦀️.rs:55`), and that function names both `ChangeLayerContent` and `AddLayerAsset` (`:90-99`), the two operations a content edit emits with or about an image.
- **Diffs:** an asset diff holds plain `SemioImageSnapshot` values (`X/🧬️schema/🔺️diff/🧱️delta-model/🦀️.rs:9-11`), so dropping one needs no retirement.
- **The test** called the convenience `apply_raster_mutation`, which hands ownership of each new snapshot to its caller, and the caller did not retire them.

Not claimed by this session: every other row of `tests-1-failures.md`, including the other five leaves of `history_edit_inputs_resolve`.
