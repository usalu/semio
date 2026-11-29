# XLSX MediaIn under the interactive grant: stall and retirement depth

Test: `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` (crate `semio-s-artifact-stdio-xlsx-transitional`).
Logs: `🗑️generated/mediain/` (`r1` baseline with census, `r2`..`r6` iterations, `b1`..`b9` base lib, `all1` full workspace).

## Measurement (r1, with a per-turn census added to the test)
- The fault was raised after 58 host turns, in about 10 s (the 70 s earlier is the full-suite wall under load, not this fault): `interactive-job.producer-unfunded ... offered items=0 copy=920137 ...`.
- Census: nearly every turn is `command_ingress` MoreWork that itself spends 50 to 72 retained items. The preparation policy is 64 items per turn (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`). The command ingress (payload receiving) runs before the typed-operation publication unit of the same turn and spends the whole grant, so `drive_typed_operation_worker` is entered with `items=0`.

## Root cause 1: false "unfunded producer" verdict (plugin job scheduler)
`ToolOperations::drive_typed_operation_worker` (`🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs`) counted every non-yielding drive that spent nothing while the producer build was pending towards `WORKER_PRODUCER_UNFUNDED_CEILING` (256). That counts drives, not turns, and it does not distinguish "the preparation grant is below the construction floor" (real fault) from "sibling owners already spent the whole turn grant" (starvation, resolved by later turns). The publication pump calls the drive many times per turn, so 256 empty drives are reached in a few turns of ingress.

Fix: the drive records `cx.retained_turn_untouched()` on entry. Only a turn whose whole grant reached the drive untouched is evidence of an unfundable build. A starved drive neither increments nor resets the streak. The existing `an_unfundable_producer_build_ends_in_a_typed_fault_never_a_silent_stall` law (1-item grant, fresh turns) keeps its meaning.

Regression (plugin layer, `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📡️host-events-intents-and-streamed-tick/🦀️.rs`): `a_turn_its_siblings_spent_is_never_an_unfunded_producer_build`. It dispatches an operation under the rich policy, then 512 times renews the turn, spends the whole grant and drives `advance_typed_operation_publication`; the operation must still be pending, and the first fully funded settle must complete it and close.

## Root cause 2: retirement quote and step disagree on the body bound (store close, hit once the stall was gone)
After fix 1 the open completed, and the close of the instance failed in a shard turn: `VCS retirement exceeds admitted original depth: demands 5 of 3 (phase Complete, handoff true)` (r3). The diagnostic message now carries the numbers (and `ArtifactStoreVcsRetirementPhase` derives `Debug`).
- `RetirementSelection::step` quotes the child at the parent's body and then narrows the child grant to the quote (`copy_bytes` of a cold quote is 0). Owners in `🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements` ignored their `body` parameter and re-quoted at the narrowed `grant.maximum_copy_bytes`.
- Since the cold release became body dependent (`cold_release_fits(quote, body)`, other agent, coordinator order), the child quoted page-wise (depth 5) where the parent had quoted cold (depth 3).
- `box_close_step` (`♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs`) checked its depth with `box_depth` (a body-less quote, body 0) although `box_demands` quotes at the body.

Fixes: store owners step and quote under the selected body (`selected_body(body, effect)` = `body.max(grant copy)`), and `box_close_step` checks depth under its body (`box_depth_at`, the same quote as `box_demands`).

## Result of the isolated test
- r5 (all fixes, tree of 11:19): `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` passed in 13.85 s wall for the single test binary run (about 4 s of it is the test itself, the rest is binary startup under load).

## Open: base/strict/transitional `closes_mid_reserved_commit`, `history_edits_end_to_end`, `conflict_history_edits_end_to_end`
Nine failures (3 per crate) appeared between the green run of 09:44 and 11:32 and are not caused by this ticket's edits: with my retirement edits neutralised (b4) the same tests fail with `boxed retirement exceeds admitted depth`. They come from the concurrent change to cold releases (`cold_release_fits`, coordinator order recorded in `☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/l3d7-2026-11-29.md`): the page-wise ladder of a child is quoted at a body below the parent's quote. Instrumentation of the idle step (temporary, removed) showed a `ControlledRetirement` whose quote at body 56 is `{copy 21, release 21, depth 3}` (cold) while the grant it was given by its parent's page-wise quote is `{copy 56, release 0, capacity 0, depth 4}`, so `retained_clone_grant_admits` never holds and the step idles forever.
