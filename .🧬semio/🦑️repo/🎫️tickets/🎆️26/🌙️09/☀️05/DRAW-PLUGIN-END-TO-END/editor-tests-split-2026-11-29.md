# Draw editor-tests: split proposal (2026-11-29, preparation only, nothing applied)

Goal: bring the final link of `semio-s-artifact-draw-drawing-editor-tests` under the 4096 MB warden ceiling for real (no ceiling raise, no carving-list entry, no boundary override, no stubs, no law dropped). Measured so far: 4506 MB (warden cancel, pp1 a1, 2026-11-29 16:15); 4136 MB, 4683 MB and 5015 MB in `editor-tests-carve-2026-11-28.md`; an EMPTY companion mounting only the shared prelude and harness peaked at 5171 MB.

## 1. Which law uses which heavy crate (counted occurrences in the test sources, 2026-11-29)

| law file (size) | heavy crates it names | needs the shared fixture (`DrawingAppFixture`, `drawing_app()`) |
| --- | --- | --- |
| `unit/command-laws` (22 KB) | `examples` (1 test), aggregate `create_drawing_app` (1 test), export proof (1 test) | only those three tests; 8 of 11 tests use none |
| `unit/gesture-laws` (21 KB) | ui-locale | yes, 39 harness calls |
| `unit/selection-laws` (28 KB) | scene-paint, scene-mounted, ui-locale | yes, 44 harness calls |
| `unit/canvas-laws` (19 KB) | base64, stdio-pdf (export read-back), ui-locale | yes, 31 harness calls |
| `unit/utility-laws` (25 KB) | ui-locale, mutations | yes, 33 |
| `unit/window-laws` (14 KB) | ui-locale | yes, 21 |
| `unit-2/envelope-laws` (10 KB) | metadata, mutations | yes, 13 |
| `unit-2/pointer-laws` (13 KB) | ui-locale, editor, mutations | NO (no fixture, no harness call) |
| `unit-2/node-laws` (42 KB) | png, base64, ui-locale | yes, 56 |
| `archive-load` (8 KB) | examples, editor-commands | yes (`drawing_app`) |
| window ownership (config tests, 16 KB) | aggregate (`create_drawing_app`) | builds its own app from the aggregate |
| `clipboard runtime` (13 KB) | host-arena, scene-paint | yes |
| `unit/prelude` (10 KB) | examples, scene-mounted, aggregate | defines the fixture |

Heavy dev-dependencies of the crate and who really needs them: `png` and `base64_codec` (only `node-laws` png export law, `canvas-laws` export laws), `semio-s-artifact-stdio-pdf` (only `canvas-laws` PDF read-back), `host-arena` (only the clipboard runtime), `scene-paint` and `scene-mounted` (selection laws, prelude, clipboard), `examples` (prelude, one command law, archive-load), `ui-locale` (most laws, light).

## 2. Why moving laws between crates does not by itself reduce the peak

The shared fixture needs `semio_s_artifact_draw_drawing::editor_manifest::create_drawing_app`, which lives in the aggregate crate `semio-s-artifact-draw-drawing`. That crate depends on `-io`, `-read`, `-write`, `-viewer`, `-examples` (the png, pdf, dxf and export closure). So EVERY law that uses the fixture links the whole closure, and the 5171 MB empty-companion measurement is exactly this: the closure plus one instantiation of the fixture app type, independent of how many laws are mounted. A second fixture-using crate therefore peaks about as high as the first. Splitting fixture laws across crates would only add crates that each exceed the ceiling.

## 3. What can honestly live in a lean companion (no prelude, no harness, no aggregate, no export closure)

Candidate crate `semio-s-artifact-draw-drawing-editor-tests-lean`, `[lib] path` at `...✏️editor/🧪️tests/🪶️companion-lean/🦀️.rs`, dev-dependencies only: `semio-framework`, `semio-framework-async-macros`, `semio-framework-value`, `semio-framework-pack-json`, `semio-os-kernel`, `semio-plugin` (artifact-app-testing feature), `semio-ui-locale`, editor, editor-commands, editor-tool, editor-interaction, model, mutations, geometry, `serde_json`, test allocator. NOT: aggregate, `-io`, `-write`, `-read`, `-viewer`, `-examples`, scene-paint, scene-mounted, host-arena, png, base64, stdio-pdf.

Laws that qualify:
1. `unit-2/pointer-laws` (13 KB, all of it): no fixture, no harness. Needs its own import list instead of `use super::*` from the prelude (test-source edit).
2. The 8 command laws that use neither the aggregate, examples nor export: `drawing_action_bridge_round_trips_every_command`, `the_layer_tree_drop_verb_decodes_its_union_and_move_layer_stays_strict`, `the_layer_tree_drop_handler_requires_exactly_one_of_layer_id_and_kind`, `a_malformed_move_layer_payload_is_a_typed_decode_fault_and_the_next_action_decodes`, `drawing_command_op_text_round_trips_every_variant`, `drawing_command_op_binary_round_trips_every_variant`, `optional_field_rows_keep_their_pre_migration_bytes`, `every_command_row_prints_starting_with_its_wire_keyword`. The file `command-laws` splits in two: the lean part moves, `retained_route_dispositions_are_exact_and_exhaustive` (aggregate), `set_active_example_resolves_the_registered_catalogue` (examples) and `export_proof_joins_the_retained_factory_contract` (export) stay.

Source moved: about 13 KB (pointer) plus about 15 KB (command part), roughly 28 KB of the 230 KB in `editor-tests`.

## 4. Expected effect (honest)

The lean crate links a much smaller closure and should sit far below 4096 MB (estimate only, unmeasured). But `editor-tests` keeps the aggregate closure and the fixture, so its peak will fall by little (source and monomorphisation of 28 KB out of 230 KB). This split alone is unlikely to bring `editor-tests` under the ceiling. It only removes laws that never needed the heavy closure from the heavy crate, which is the right thing to do but not the cure.

## 5. What would actually reduce the heavy crate (needs a decision, not done)

a. Lower debuginfo for the two test crates (`debug = "line-tables-only"`). The workspace manifest route is refused by repo cargo (`Cargo authored profiles belong to canonical two-intent consumption`, reference 7e02be25, tried 16:20 and reverted 16:50). The only precedent is `.cargo/config.toml` `[profile.dev.package.<crate>]`; the policy env overrides `CARGO_PROFILE_PROTOTYPE_*` are listed in `policy.json`. Both are shared configuration: coordinator's call.
b. Make the fixture not need the aggregate: `create_drawing_app` and `editor_manifest` live in the aggregate crate (the editor's `🛂️manifest/🦀️.rs` is path-mounted into it). Moving the manifest into a crate below `-io`/`-write` would let every fixture law drop the export closure. This is production code: frozen until staged, and it changes the crate graph.
c. Split the fixture laws by what they need after (b): export laws (`canvas-laws` export tests, `node-laws` png test, the clipboard host-arena runtime) in a heavy crate; the rest in a fixture crate without the export closure. Not possible before (b).

## 6. Registrations the lean crate would need (from `editor-tests-carve-2026-11-28.md`)

- drawing workspace `Cargo.toml` `members` (one path entry; no profile table, no boundary key).
- `📦️packages/🦀️rust/📋️native/🔣️.json` catalog entry and `📋️native/🧪️tests/🔣️.json` `expectedPackages` (41 to 42, with the current value re-read first; peers edit these).
- `/Users/ueli/Documents/semio/📋️build-owners.json` entry next to `semio-s-artifact-draw-drawing-editor-tests-2`.
- `🥣️companion/🦀️.rs` and `🍰️companion-2/🦀️.rs` mount lists shrink accordingly; the verification expectations in `verify-draw-native-current26.py` reference `unit_tests::...` names and need a re-read.
- Path lengths stay far below 256 characters (same depth as `🍰️companion-2`).

## 7. Order after the coordinator reports staged

1. Re-read all files above (peers edit them).
2. Create the lean crate, move `pointer-laws` and the command-law part unchanged, adjust imports only.
3. `check --tests --keep-going` over the lean crate and `editor-tests`.
4. Measure the lean crate's peak (record the warden `[unit-cache]` number), then `editor-tests` and `editor-tests-2` again.
5. If `editor-tests` is still over the ceiling, take decision 5a or 5b to the coordinator; do not raise anything.
