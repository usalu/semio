# XLSX MediaIn under the interactive grant: stall and retirement depth

Test: `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` (crate `semio-s-artifact-stdio-xlsx-transitional`).
Logs: `🗑️generated/mediain/` (`r1` baseline with census, `r2`..`r6` iterations, `b1`..`b9` base lib, `all1` full workspace).

## Measurement (r1, with a per-turn census added to the test)
- The fault was raised after 58 host turns, in about 10 s (the 70 s earlier is the full-suite wall under load, not this fault): `interactive-job.producer-unfunded ... offered items=0 copy=920137 ...`.
- Census: nearly every turn is `command_ingress` MoreWork that itself spends 50 to 72 retained items. The preparation policy is 64 items per turn (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`). The command ingress (payload receiving) runs before the typed-operation publication unit of the same turn and spends the whole grant, so `drive_typed_operation_worker` is entered with `items=0`.

## Root cause 1: false "unfunded producer" verdict (plugin job scheduler)
`ToolOperations::drive_typed_operation_worker` (`🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs`) counted every non-yielding drive that spent nothing while the producer build was pending towards `WORKER_PRODUCER_UNFUNDED_CEILING` (256). That counts drives, not turns, and it does not distinguish "the preparation grant is below the construction floor" (real fault) from "sibling owners already spent the whole turn grant" (starvation, resolved by later turns). The publication pump calls the drive many times per turn, so 256 empty drives are reached in a few turns of ingress.

Fix (second version): the drive counts a spend-nothing drive only when the grant it was offered equals the mounted policy's grant (`policy_offered`). A drive offered less (siblings spent part or all of the turn) neither increments nor resets the streak. The first version used `cx.retained_turn_untouched()`; it was wrong: the settle fixture's turns are never untouched, so the existing law `an_unfundable_producer_build_ends_in_a_typed_fault_never_a_silent_stall` ran 4096 turns without the fault (c10). The existing `an_unfundable_producer_build_ends_in_a_typed_fault_never_a_silent_stall` law (1-item grant, fresh turns) keeps its meaning.

Regression (plugin layer, crate `semio-plugin-tests-14-2`, `...part-4/📡️host-events-intents-and-streamed-tick/🦀️.rs`): `a_turn_its_siblings_spent_is_never_an_unfunded_producer_build`. One-item app policy; funded turns until the operation sits in its `Worker` stage; then 512 turns (twice the 256 ceiling) in which the siblings spend every item of a 64-item host turn grant before `advance_typed_operation_publication`; the operation must still be in `Worker` and not `term=true`; then untouched turns must still end it in `interactive-job.producer-unfunded`.

Test faults found on the way (fixture, not production): (1) spending the whole fixture grant (items, bytes) 512 times burns the finite source stock, so the later settle could not birth its cancellation issuer ("exceeded its authored turn bound"): the starvation now spends only the 64 items of an armed host turn grant; (2) the settle fixture captured a zero-item grant after the loop, so a renewed turn is needed before it; (3) a fault page raised during the starved loop is not an `Err`, and `settle` reports it as the same `producer-unfunded` refusal, so asserting only the final refusal could not tell; the new assertion on the stage after the loop does.

Evidence about the fix: runs c3 to c9 (tests-14-2, filter `a_turn_its_siblings_spent`) were compiled with a temporary mutation `if false&&!whole_turn_offered{return None}` in the shared typed-operations file (my mistake, removed by the coordinator). They are without-fix results only, and with the weaker test of that time they still passed, because the final assertion could not discriminate (fault page vs. refusal). c1 and c2 ran with the first fix. The without-fix proof stands on the 21:18 gate run, where the real MediaIn interactive-grant test failed with the fix disabled (the old 58-turn fault). A mutation of the shared tree for the new stage assertion was NOT repeated.

## Root cause 2: retirement quote and step disagree on the body bound (store close, hit once the stall was gone)
After fix 1 the open completed, and the close of the instance failed in a shard turn: `VCS retirement exceeds admitted original depth: demands 5 of 3 (phase Complete, handoff true)` (r3). The diagnostic message now carries the numbers (and `ArtifactStoreVcsRetirementPhase` derives `Debug`).
- `RetirementSelection::step` quotes the child at the parent's body and then narrows the child grant to the quote (`copy_bytes` of a cold quote is 0). Owners in `🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements` ignored their `body` parameter and re-quoted at the narrowed `grant.maximum_copy_bytes`.
- Since the cold release became body dependent (`cold_release_fits(quote, body)`, other agent, coordinator order), the child quoted page-wise (depth 5) where the parent had quoted cold (depth 3).
- `box_close_step` (`♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs`) checked its depth with `box_depth` (a body-less quote, body 0) although `box_demands` quotes at the body.

Fixes: store owners step and quote under the selected body (`selected_body(body, effect)` = `body.max(grant copy)`), and `box_close_step` checks depth under its body (`box_depth_at`, the same quote as `box_demands`).

## Results
- `media_in` filter of the transitional lib (r6): 5 passed, 0 failed (`...completes_under_the_interactive_grant` ok; the fault itself ended after about 10 s, the completed open takes about 10 to 14 s on this loaded host).
- All xlsx test targets, `repo cargo ... test --manifest-path xlsx/Cargo.toml --workspace --no-fail-fast` (all6, exit 0): sqlite_laws 20/0, base_io_laws 18/0, model_laws 31/0, mutation_laws 36/0, base lib 50/0, base-model 9/0, base-mutations 1/0, strict lib 25/0, strict-mutations 12/0, transitional lib 38/0; 240 passed, 0 failed (the other targets hold no tests).
- The 9 failures seen in between (`closes_mid_reserved_commit`, `history_edits_end_to_end`, `conflict_history_edits_end_to_end`, x3 crates) were the concurrent cold-quote work of the puzzle lane; they went green by themselves after that lane's later edits (b11, b12) once `box_close_step` quoted its depth under the body.

## Gate `repo run @semio-tech/stdio-xlsx-rs:test --lang=en`: NOT green (gate1, exit 1)
- Compiles and starts `230 tests across 9 binaries`, then dies with `cargo exceeded its 15000ms budget` (`Budget of 15 s used up after 15 s on the wall clock`, host stretch 1.0). The `fundamental` level budgets the whole nextest invocation at 15 s with 4 test threads, and `slow-timeout = 15s, terminate-after = 1` per test (`.config/nextest.toml`).
- Measured per test (`t1`, cargo test with 4 threads on a host at load 10 or more, so inflated): the four MediaIn tests (`..._under_the_interactive_grant`, `..._under_the_shard_budget`, `..._beside_a_resident_editor_instance`, `..._marketplaces_..._shard_budget`) take 47 s to 99 s each, the two-millisecond-wall variant 26 s, two grid render tests 29 s and 36 s. Alone, the interactive-grant test needs about 10 s of debug build work (58 reactor turns of about 150 ms), which cannot share a 15 s budget with its three siblings.
- The honest repo-sanctioned answers are (a) level the MediaIn module as `mod quick` (names `quick::`, skipped at `fundamental`, 300 s budget) or a `quick` floor for the package, or (b) cut the per-turn cost of the decode. Neither was done: both change what the fundamental gate covers, and the task forbids raising budgets. The status of `gate-rs-test` was therefore NOT recorded by `xlsx-acceptance.sh`.
- A rerun with `-- --skip media_in_tests` (gate2) to prove the rest fits in 15 s died earlier with exit 75 (`the project graph could not be read: ... browser-bundle/.../texts/🟦️.ts cannot be loaded`, a file another agent was moving at that moment).

## Files changed by this work
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs` (stall verdict only for an untouched turn)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements/🦀️.rs` (`selected_body`, depth refusal names its numbers, `Debug` on the phase enum)
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs` (`box_depth_at`, used by `box_close_step`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📡️host-events-intents-and-streamed-tick/🦀️.rs` (new law `a_turn_its_siblings_spent_is_never_an_unfunded_producer_build`; written, NOT yet compiled or run: that test crate was not built in this session)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🧪️tests/🔬️media-in/🦀️.rs` (per-turn census and turn count in the failure message)
- Fix-forward of foreign breakage that blocked the build: `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🌳️artifact-tree/🦀️.rs` (temporary borrowed past its scope) and `.../🌲️artifact-tree-view/🦀️.rs` (missing `HasBase` and `Buildable` imports).
- Scripts in the ticket: `claude-mediain-test.sh`, `claude-mediain-base.sh`, `claude-mediain-all.sh`, `claude-mediain-time.sh`.
- Mistake to report: while stopping a stale run I used `pkill -f "repo cargo ... test --manifest-path"` once, which may have killed another agent's xlsx cargo run at about 11:19.

## Round 3 results (fix `policy_offered`, no mutation, c11)
- `repo cargo ... test -p semio-plugin-tests-14-2` (whole crate): 31 passed, 4 failed, 0 ignored. Passing: `a_turn_its_siblings_spent_is_never_an_unfunded_producer_build` and `an_unfundable_producer_build_ends_in_a_typed_fault_never_a_silent_stall`.
- The 4 failures are outside this change as far as the messages show (not proven by a without-change run): `a_utility_switch_in_a_dispatch_view_delivers_one_host_event_to_its_window` (host events assertion), `revert_to_command_restores_the_snapshot_and_appends_one_entry` and `revert_to_command_walks_the_document_lane_and_leaves_config_alone` ("original construction needs 6 items ... beyond what the turn ceiling can ever issue", tests-05-4 helper), `accepted_remote_prefix_notifies_before_later_refusal` (remote prefix assertion).
- xlsx media-in quick tests: not rerun by me (the coordinator runs the quick gate). The r6/all6 results above predate the `quick` move and the `policy_offered` change.
- Files changed in this round: typed-operations `🦀️.rs` (production, `policy_offered`) and the part-4 test file (rewritten law, no DIAG/eprintln left).
