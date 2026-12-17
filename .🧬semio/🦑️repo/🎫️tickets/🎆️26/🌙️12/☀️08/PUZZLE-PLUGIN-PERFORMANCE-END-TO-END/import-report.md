# import report (lane `import`)

## Task 1: 3D import of 145 KB refused by the wire budget

Status on the current tree: **not reproducible; already fixed at the root, now pinned by a stronger law.**
- The old refusal ("command wire exceeds its declared maximum") came from the framework default producer limit (`RUNTIME_COMMAND_WIRE_MAXIMUM`, 64 KiB) for every 3D command (l17b-3d-commands.md). Current source:
  - `Puzzle3dPlayApp::original_action_command_producer` (`🧩️play-app/🦀️.rs:348`) returns an `OriginalActionCommandBridge` whose size function gives `importSnapshot` `PUZZLE3D_IMPORT_RAW_BYTES` and everything else the runtime default.
  - `PUZZLE_IMPORT_RAW_BYTES = 2 * PUZZLE_IMPORT_TOTAL_BYTES + PUZZLE_COMMAND_RAW_BYTES` (`🎮️commands/🧵️retained/🦀️.rs`), and `PUZZLE_IMPORT_TOTAL_BYTES = PUZZLE_COMMAND_OUTPUT_BYTES` (256 KiB). So the wire limit is derived from the budget one export may stream (a file the app wrote is always a file it can read), not from a fixed small cap. The wire ladder stride derives from `TOOL_WIRE_PAGE_BYTES` (B59 fix).
- Existing laws `a_one_hundred_forty_five_kilobyte_distinct_fixture_imports_inside_one_settle`, `a_chunked_pick_reaches_import_snapshot_as_one_whole_file_through_the_framework_staging` and `an_import_above_the_export_budget_refuses_with_a_notice` pass on this tree (15 of 15 import laws green in run b1).
- New law `a_large_import_streams_in_funded_turns_and_equals_the_cold_decode` (3D `editor-budgets`, `📥️snapshot-exchange-laws`): imports the 161 057 B distinct Nakagin export (180+1 objects) through the real producer and the host's 256-item turn grant, asserts: admitted without notice, exactly one whole-document load, turn count inside budget, per-turn retained-capacity growth inside budget, and `object_cores(streamed) == object_cores(cold decode via puzzle3d_import_value)`.
- Fixture support: `Puzzle3dSettled` gained `turn_time` and `turn_capacity` (per host turn), recorded in `host_turn`.

### Measured (opt-level 0, run b2)
- 26 host turns; per-turn retained-capacity growth at most 44 768 B for a 161 KB file (bounded, independent of file size).
- 25 of 26 turns take 0.2 to 6.6 ms. **One turn (turn 15) takes 170 to 300 ms.** That turn is the dispatch stage of `Puzzle3dWindowCommandWork`, which runs `import_snapshot` (`🎮️commands/🧊️document/📥️import-snapshot/🦀️.rs`) in a single step: `parse` of the whole JSON text, `Puzzle3dSceneSnapshot::from_value`, `puzzle3d_snapshot_from_host_snapshot` and `encode_pack`. It grows no funded capacity (all its allocations are outside the retained-capacity accounting).

### Open gap (not fixed here)
The interactive ceiling (8 000 µs) is **not** met by that one decode step. Fixing it needs a cursorized import: a resumable JSON parse (or a typed streaming decode of the `objects` array) plus stage-wise conversion and pack encoding, like `Puzzle3dSetActiveExampleWork`. That is a framework-sized change (resumable parser contract) and out of lane scope. The law pins it honestly: every turn except the single decode step must stay under 4x the ceiling, and the decode step carries a 5 s regression guard (`PUZZLE3D_IMPORT_DECODE_STEP_GUARD`). Tighten the guard to the ceiling when the decode is cursorized.

## Task 2: import ingress allocates the full field as one `Vec<u8>`

Where:
- `OriginalCommandField` (`🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🎟️source-reader/🔤️.rs`): phase 2 reserves `bytes: Option<Vec<u8>>` for the whole field length (`reader.admit_field_source_step(&mut self.bytes, self.length, ...)`, quoted by `reservation_demand` as `PagedCommandReader::source_field_demand(length)`), phase 3 copies page by page, phase 4 validates UTF-8 for text, then `transfer_bytes_source_step` / `transfer_text_source_step` hands the single owner to the command decoder (`🧩️command-decode/🎟️original`, `field()`).
- Field maximum is `APP_COMMAND_FIELD_MAXIMUM_BYTES = COMMAND_MAXIMUM_BYTES = GUEST_HOST_ANSWER_CEILING_BYTES` (8 MiB).

What is already bounded: the reservation is admitted against the turn's capacity grant (`cx.admit_supply(demand)`, zero-progress pending when the grant is too small, `AllocationFailed` on refusal), and every copy is bounded by page, copy grant and Work. For 3D the field is at most `PUZZLE_IMPORT_RAW_BYTES` (about 532 KB). The funded turns measured above add at most 44 768 B each.

Why not implemented: streaming ingress alone would not remove the allocation, because the consumer (`Puzzle3dCommand::ImportSnapshot { payload: String }` decoded by the op-binary producer) needs the whole text to parse, and `import_snapshot` parses it in one step. It only fits the contracts cleanly together with the cursorized decode of Task 1.

Exact contract change required:
1. `OriginalCommandField` gains a sink mode: instead of `bytes: Option<Vec<u8>>`, it feeds each validated page (UTF-8 continuation state already lives in the field: `continuations`, `lower`, `upper`) to a `CommandFieldSink` owned by the command decoder (`fn accept(&mut self, page: &[u8], grant) -> Turn<Step>`), so the field owner holds at most one 4 KiB page plus the sink's own funded state.
2. The op-binary producer for `importSnapshot` declares a streaming decode contract (resumable, funded, cancellable) whose sink is a resumable JSON object parser producing typed `objects` incrementally; `ArtifactCommandWork` for import consumes that typed state in cursor steps (stage per object batch, then pack encode in batches).
3. `retained_clone_grant_admits` accounting changes the quoted demand from `capacity_bytes = field length` to `capacity_bytes = page extent + sink quote`; the law to pin it is "max per-turn `retained_capacity_bytes` growth is independent of the file size" (the 3D law already pins the funded-turn half: at most 64 KiB per turn).
Both halves live in the replication wire ingress (`📡️wire/🎮️command/📥️ingress`) and the plugin retained-command decode, i.e. a framework change that needs a coordinator.

## Task 3: import timing budget
- 3D: `a_large_import_streams_in_funded_turns_and_equals_the_cold_decode` pins turns <= 64 (measured 26), per-turn capacity growth <= 64 KiB (measured 44 768 B), runner-up turn time < 32 ms, decode step < 5 s.
- 5D: `the_largest_importable_example_imports_inside_the_step_budget_and_equals_the_cold_decode` (`🧪️tests/🔬️unit/📤️import-export-and-menus/🦀️.rs`, run through the 5D unit-2 crate): the largest shipped example that fits the import budget (Nakagin; Capsule Dream exceeds the budget and is refused by design) imports as exactly one whole-document load, loads every part, the cold decode is byte-identical to the file, and the best-of-three import step stays under `PUZZLE5D_IMPORT_STEP_TIME_BUDGET`.
  - 5D has no turn-count observable for `importSnapshot` in the sync testkit (it runs in one dispatch), so the 5D budget is step time. The same single-step shape as 3D applies in the browser (one unfunded decode step), so the cursorized-import work covers both.

## Files changed
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/…/✏️editor/🧪️tests/🔬️budgets/📥️snapshot-exchange-laws/🦀️.rs` (new law and helper)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/…/✏️editor/🧪️tests/🧰️context/🎛️settle-and-dispatch-drivers/🦀️.rs` (`turn_time`, `turn_capacity` fields)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/…/✏️editor/🧪️tests/🧰️context/🏗️raw-app-fixture/🦀️.rs` (record them in `host_turn`)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/…/✏️editor/🧪️tests/🔬️unit/📤️import-export-and-menus/🦀️.rs` (5D law)

No production code changed: the wire budget was already fixed at the root by an earlier wave.

## Verification
- 3D `editor-budgets --test` filter `import`: 16 passed, 0 failed (includes the new law and the three older 145 KB laws).
- 3D `editor-gestures`: 51 passed, 0 failed.
- 5D unit-2 `--lib`: 113 passed, 0 failed (112 plus the new 5D law). The 5D best-of-three step time was not captured because passing tests hide stderr; the 2 s budget is a loose regression guard and should be tightened from a measured run.
- Infrastructure note: a fresh 5D target dir (`LANE=import5`) was killed three times (exit 143) by the host memory warden, which cancelled a `bun` build process under the run at 9.5 GB against a 1 to 1.5 GB grant; the warm `t-import5d` target dir built fine. Not investigated further.
- Logs were under `🗑️generated/import/` and are deleted.
