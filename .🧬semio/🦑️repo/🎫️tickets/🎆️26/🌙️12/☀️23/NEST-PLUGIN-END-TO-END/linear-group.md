# Linear group drag

Dragging an already selected linear copy holds the selection, moves all copies by the same arclength delta, and commits one rules mutation only when every pin validates. A missing copy or invalid resulting pin rejects the whole move. The gesture records the serialized linear plan and discards a preview or drop if it changed after press. Cancel releases held presence without a document mutation.

The language-neutral fixture `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/linear-group.json` is consumed by the Rust group-drag test and `linear-group-oracle.py`. SQLite 3.54.0 independently computed distances `[6.0, 8.0]` and identified one member crossing the first run after the invalid shift. Oracle command: `SEMIO_TOOL_PYTHON=/usr/bin/python3 repo tools exec --light python -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/linear-group-oracle.py` (passed).

The focused Rust test `repo test-rust -- semio_s_artifact_nest_2d::editor::dispatch_commands::linear_tests::group_drag_preserves_offsets_and_rejects_the_whole_move` was cancelled while queued for machine capacity; blocker g1-m01-100 records this. No Rust test result was obtained.

## Previous concurrency limitation

The stored `ChangeRules` mutation carries only replacement rules. Its successor validates and unconditionally replaces the full rules on the projection, and its history target has no conflict segment. If another edit is applied after the gesture reducer reads its snapshot but before this mutation is applied, the replacement can overwrite that edit, including unrelated planar rules. The gesture base check only detects changes already visible at dispatch. A complete fix requires a new linear-specific mutation containing expected and replacement linear snapshots, a guard against the current projection, a guarded inverse, and tests for rejection and preservation of unrelated rules.

## Guarded linear mutation

`ChangeLinear` compares the complete expected linear plan with the projection at application and replaces only that plan. A mismatch refuses the mutation, and the inverse compares the replacement before restoring the original plan. Linear drag, nudge and pin operations emit this mutation. Planar rules and other document fields are retained from the application projection. General `ChangeRules` remains a whole-rules replacement.

The shared `linear-cas.json` fixture exercises successful application after an unrelated spacing edit, stale-plan rejection and rejection of an inverse after a subsequent linear change. The Rust mutation test checks the production successor and inverse. `linear-cas-oracle.py` independently checks guarded updates and inverse behavior using SQLite; it passed. The initial broad Rust request downloaded 668 missing crates and was cancelled while waiting for capacity. The focused request `repo test-rust -- semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::component::tests::linear_compare_and_swap_preserves_unrelated_rules_and_guards_inverse` is queued; no native result was obtained. The independent Ajv check then accepted the canonical JSON payload and rejected four invalid variants.
