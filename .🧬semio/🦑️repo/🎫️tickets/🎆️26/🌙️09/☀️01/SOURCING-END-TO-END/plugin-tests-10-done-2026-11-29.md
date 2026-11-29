# semio-plugin-tests-10: 29/30 (2026-11-29)

Plain cargo -j 2, `RUST_MIN_STACK=128M`, one test per process (`pt14-final.sh`, `pt14-142.sh`, `pt14-t10.sh`, `pt14-retry.sh` in the ticket folder). Target dir `/Users/ueli/t/src-pt14` and all `pt14-*` logs deleted. Paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

## Result
- tests-10: 29 PASS, 1 FAIL (timeout at 120 s): `retained_child_group_publishes_one_acknowledged_parent_child_gesture_and_retires`. NOT 30/30.
- tests-14-2 composite tests (`a_child_survives...`, `group_undo_skips_a_foreign_tail_child...`, `the_child_content_view_never_goes_stale...`): 3/3 PASS with the shared ladder untouched.

## What moved the failing test (four fixture layers and three product layers, in order)
1. `existing child edit requires its retained original command authority` fixed: `KeyedTestApp::CompositeEdit` (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🗝️keyed-dispatch-fixtures/🦀️.rs`) now reuses the shared `CompositeEditLadder` (the foundation include of `...-x/🪜️composite-child-ladder` is correct; no duplicate). The job gained `ladder`/`prepared` fields and an `operation: AppOperationContext` source (retired with the other owned sources). The ladder is retired before `complete` so it holds no custody while the result is presented. Contract work units use `TEST_APP_COMMAND_WORK_UNITS_PER_STEP` (256, unchanged and not tuned).
2. `member requires its exact retained typed preparation and retirement authority`: the keyed parent had no `build_document_store_owners`; added the same one `TestApp` installs.
3. Test `part-2` ACK-wait loops did not renew fixture turns (fuel exhausted, maintenance never entered): added `fixture_renew_turn` per iteration in the three inner loops.
4. `maintenance must process the presented result as an external input wait`, three product causes:
   - `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns`: the `maintenance_probe_input_waits` counter was gated by `cfg(test)` of a dependency crate (never counted); now `cfg(any(test, feature = "artifact-app-testing"))` as its sibling probe.
   - `🧩️composition/♻️root` (`advance_original_child_root_retirement`): a blocked child step (empty child receipt) was reported as non-empty progress (`+ reserved` bytes) every call, so maintenance never idled; empty now stays empty. `🪜️maintenance-ladder` stage 4 maps an empty child-root receipt to `AwaitingInput` ("awaits the original holders of its snapshot leases").
   - `🎮️command/📥️admission` (`ToolLatestWinsRegistry::advance`): scanning a live key whose claim is unfinished returned `copied_items: 1` progress forever; it now reports idle unless the claim finished or an admission scan is active.
   With these the test reaches the ACK, the Child/Ui/Terminal pages arrive and the delayed-ACK wait passes.
5. Added `semio-plugin-tests-05-4` dependency to `🧷️companions/🧵️tests-14-2` (its part-4 sources import it after a peer restructure; same as tests-16).

## What is NOT fixed (remaining stall)
After the Terminal page is ACKed the typed operation stays `runnable` for the rest of the 100,000-turn loop: each `plugin_continue_typed_operations` turn costs 5-85 ms (growing) and never reaches `!more`. The call graph (macOS `sample`) sits in `typed_retirement` -> `close_original_effect_step` -> `ToolCancellationLeaseRetirement::close_step` for `KeyedTestApp` (maintenance unit `GrantedMounted`, stage 103, reports non-empty "progress" each turn). Budget independence: with 16 work units per step instead of 256 the stall is identical (1,200+ turns in 90 s, still runnable), so it is not a budget artefact and the budget was left at 256. Suspect: the job's cancellation lease custody is never returned/closed on the retirement path of this keyed job (the pre-ack reading was "cancellation cleanup awaits its original lease custody"), or the retirement reports progress without terminating. Next step: instrument `ToolCancellationLeaseRetirement::close_step` and `typed_retirement` for the keyed job and check why its terminal witness never becomes empty.

## Hygiene
All `[DEBUG]` markers/tracing/probes added in this run were removed (the pre-existing peer print `[DEBUG] live-cleanup stall fault` in `cleanup-turns` is untouched). The tree compiles for tests-10 and tests-14-2. The transient peer compile breaks I hit (store text-io `advance_batch`, `RowAction.pressed`, instance-laws `declared_commands.clone()`) were fixed by their owners and are not mine.
