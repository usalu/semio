# Genesis "unscheduled replay retirement was refused" (2026-11-29)

## The check
`retire_unscheduled` in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🛑️cancel/🦀️.rs` (~l.301) maps any failed close step of a replay owner no scheduler holds to this literal and drops the cause. Genesis reaches it via `store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:121` (`units.retire_unscheduled()` for the unit-flag replay).

## Reproduction and result
Native plain cargo (coordinator's env, own target dir src-genesis, -j 2), tree state of about 12:20-12:55:
- `editor_commands::load_document_json_tests::initial_document_has_populated_demo_stock`: PASSES in its own process (with a temporary `[DEBUG]` print of the failure at the refusal: never fired; print removed, verified 0 left).
- The crate was NOT reproducible as failing at genesis in the current tree. No code fix by me was needed or made in the replay/cancel file (net diff of mine: none).
- Most plausible cause of the reported failure: the then-uncommitted 10:45 change in `🌱️value/♻️retirement/🦀️.rs` + `🎮️controlled/🦀️.rs` that made cold-release quotes depend on the body bound (`cold_release_fits(quote, body)`): `retire_unscheduled` quotes the copy axis at body 0 and the others at `copy`, so axis quotes taken at different bodies can flip cold/ladder and starve a grant (release 0 vs quote 21 seen in peer TRAP traces, idle 4096 turns). Peers then edited controlled/factory-root (12:34), cursor-ledger (12:36), compact-close (12:50); my later rebuild (sources of ~12:55) has genesis green.
- Follow-up hazard (not changed): per-axis `demands(owner, 0)` vs `demands(owner, copy)` in `retire_unscheduled` should quote every axis at one body.

## Per-test sweep (one test per process, build ~12:20 sources, before the 12:34-12:50 peer fixes)
109 tests: 74 ok, 35 failed, none with "unscheduled replay retirement". Failure classes: (1) fixture did not reach terminal-empty witness, idle 4096 turns, last quote copy 56 depth 11 (close-ladder starvation, same family as above; peers' TRAPCTRL prints at that time); (2) "live original Store slot remains allocated" at store close; (3) browser-grant tests: `UI dispatch rejected unknown action key 'setFilterMinAvailability'` and similar Faults (command registration, not retirement); (4) missing fixtures `🧪️tests/🧫️fixtures/...` (relative path from the curation dir: tests must run from the crate dir, harness cwd artefact of my sweep); (5) Restock, see below.
"decoded edit retirement exceeds admitted depth" (`store/📒️ledger/♻️retirement/🦀️.rs:246`, file untouched since Nov 28 11:29) is a plain grant-depth refusal: it fires when the grant's `maximum_depth` is below the decoded-edit quote (`mutation factory depth + 1`). It is the same family (a ladder quoted at one body/depth and granted at another); I did not isolate it natively, so the browser fault must be re-checked after the next wasm rebuild.

## Wasm
The refusal logic is target independent, so yes the same code runs in wasm; but genesis passes in the current tree, so a rebuilt wasm should boot. The 11:32 hub build (before 12:34-12:50 fixes) could still carry the depth fault.

## Restock (restock-progress-2026-11-29.md results, `restock-progress-cargo.sh`, fresh tree)
editor_actions retained: 4/4 ok. editor_commands: 6 pass (initial_document, set_active_example, stock merge, checkpoint round trip, run-to-completion, work progress) and 2 FAIL (mounted):
- `restock_job_lists_monotone_progress_and_publishes_the_whole_merge`: `units` empty, i.e. `operation_progress_snapshot()` never lists `stockFromCatalogue` after any `turn`.
- `restock_cancelled_after_its_first_checkpoint_...`: same ("lists its first checkpoint").
Genesis is no longer the blocker; these are Restock reasons. Progress is only listed after a `CheckpointReady` outcome while the operation is not `terminal_seen` (`🔌️plugin/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs:38`, set in `🧵️retained-command/🔄️full-operation/🦀️.rs:462`). Likely the whole work (few modules) finishes inside one maintenance turn, or the job never emits a checkpoint through the mounted path; not fixed, left to the Restock owner (check `ToolExecutionContract::resumable(.., 1, 1)` and whether `turn` of the test harness drains all steps).

## Cleanup
Target dir /Users/ueli/t/src-genesis deleted; my genesis logs deleted; temporary debug print removed.
