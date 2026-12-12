# Metadata receiving scope refused after a long session (2026-12-08)

## Symptom

Browser scenario `machines-all` (806 steps, one page session) fails at step 770 (`I-mesh-stl-cutb` click to commit) with
`original-turn.native-return-refused: authority (invariant-violated): InvalidValue: original metadata receiving scope refused`.
The same 44 steps pass on a fresh document.

## Root cause

Only `🧰️framework/…/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs` raises that sentence. `OriginalManifestMetadata`
received its actor string (`receive`, phases 8 and 10, and the window projection that shares `receive`) and its view
(phase 6) through `StepContext::with_native_receiving`, the *unquoted* scope. An unquoted scope claims **half** of the
turn quantum left at that moment (`unquoted_receiving_grant`), by design, so it never starves the turn that drives it.

The owner, however, only checked its indivisible step against the **whole** remaining grant
(`retained_clone_grant_admits(cx.retained_grant(), d)`). Whenever the copy bytes left in the turn were between `d` and
`2d`, the check passed, the scope was funded with less than `d`, the construction step could not be paid inside its
scope and the scope came back with a retained refusal, which the owner then reported as a fixed sentence.

That window is not rare. `step_slice` in `…/🛂️manifest/🦀️.rs` repeats paid receiving steps inside one turn until the
turn's own slice is spent, so every long command drives the leftover grant down through exactly that band; whether one
step lands in it depends on the byte count of the command and of everything received before it in the same turn. A long
session simply sweeps through more byte alignments (larger documents, more commits, bigger arguments) until one
alignment hits the band. A fresh document replays the same 44 steps with different alignments, so it passes.
It is a funding bug, not accumulated state: nothing grows, the budget was simply not scaled to the actual next action.

The message hid the actual cause (`scope.message()` was dropped), which is why it looked like a mystery.

## Fix (framework)

`metadata.rs`

* `receive` funds its scope with `with_native_receiving_work(&mut scope, d, …)`: the scope share is raised to cover the
  indivisible step `d` (never above the whole turn) and the call yields (`Ok(false)`) when `d` cannot fit the turn, the
  same pattern the store replacement, tool-run tick and record owners already use.
* Phase 6 (view bytes) computes `receiver.demands(body, units)` first and passes it as the floor of
  `with_native_receiving_work`.
* A new `refused()` builds the refusal from `scope.message()` and the retained progress, so any future refusal names its
  real cause.

Other owners still using plain `with_native_receiving` with an indivisible action (audit list, not changed here):
`store/operation-wire/replacement`, `store/initialization/{owners,replay}`, `declaration/app/lifted/retirement/birth`,
`declaration/emission/metadata/view`, `tool-run/instance/publication-and-member-refresh`, `docs/staging/checkpoint`,
`flow/host/evaluation-source/receive`. They should move to `with_native_receiving_work` with their own floor when they
next show the same refusal.

## Native turn budget for the deep production document

`PRODUCTION_DECODE_TURN_FACTOR = 8` in the process3d `production-envelope` test was a constant multiplier on a fixed
fixture allowance (`maximumWindowRestoreTurns = 131072`). The decoder spends turns in proportion to the payload's
tokens, so a fixed allowance can never be right for a growing document. The allowance now scales with the wire:

* schema `🧪️testing/🎟️caller/🧬️schema/🔣️.json` + fixture `🎟️caller.json`: new `windowRestoreTurnsPerWireByte`.
* `OriginalFixtureCaller::window_restore_turns(wire_bytes)` = `max(maximumWindowRestoreTurns, wire_bytes * windowRestoreTurnsPerWireByte)`.
* The process3d test uses `window_restore_turns(wire.len())`; the factor constant is removed.
* Language-agnostic check in `🧪️tests/🟦️.ts` (SQLite oracle for the scaling formula).

## Tests

* `original_manifest_metadata_receives_under_a_turn_grant_earlier_owners_already_spent`
  (`🧰️ops/🧪️tests/original-view-read.rs`, law in `metadata-tests.rs`): drives the real metadata owner through the full
  receive/close cycle on turns alternately pre-spent down to 256…24576 spare copy bytes.
* Results: see the section below.

## Results

STATUS (unverified by a green run): the fix and tests are in the tree but no build has finished green yet.

* Rewritten law `original_manifest_metadata_receives_under_a_partly_spent_turn_grant` (metadata-tests.rs) drives `receive` on turns leaving 1x..4x the step demand. Its "before" run (log receiving-scope-15-before.log, pre-fix tree) is still queued/running; the "after" run (16) was cancelled on the coordinator's request to run builds one at a time and must be re-run after run 15 exits.
* Earlier attempts failed on harness issues, not on the product: the pre-existing law `original_manifest_metadata_closes_during_source_handoff` also fails at its first `admit` assertion in the current tree (TURN grant of 1 item no longer fits the settled quote; independent of this change), and a full-flow variant with pre-spent grants stalled in the pre-fix tree without a refusal, so it was replaced by the focused `receive` law.
* Not yet measured: the process3d `MEASURE production decode` line (run 10 hit ENOSPC); `windowRestoreTurnsPerWireByte` is a provisional 64 and must be tightened to about 2x the measured turns/wire-byte.
* Cause is a static analysis (unquoted scope = half of remaining grant vs. whole-grant admission check); the browser message now carries `scope.message()`, so if step 770 still fails after rebuild the log names the real cause.

## Update (runs 19-28)

* Run 19 (current lane): the new law `original_manifest_metadata_receives_under_a_turn_grant_earlier_owners_already_spent` passes with the fix. A pre-fix ("before") run on a current lane is still outstanding (lanes repo-4/5/6 repeatedly compiled stale sources and the capacity/disk queues cost 20-40 min per run).
* `original_manifest_metadata_closes_during_source_handoff` (pre-existing failure) root causes found by instrumented runs:
  1. Its `TURN` (1 item, 32768 copy bytes) is below the settled construction quote (21 items, 85726 copy bytes), so admit could never settle: stale test grant, now the browser-like grant (64 items, 1 MiB).
  2. `admit` is a multi-turn construction: it returns `false` (step Pending, no fuel spent) on the first turn, as the `birth` helper already assumes. The test asserted a single turn; it now drives admit through `birth`.
  3. Run 28 (current lane): admit now passes its first turn as `false` with the owner placed in the slot, and the retry hit `original metadata destination is occupied`. `OriginalManifestMetadata::admit` now refuses an occupied slot only when its admission is terminal-empty (settled and adopted); a pending admission resumes (documented `Ok(false)` contract). Production callers guard with `metadata.is_none()` and are unaffected.
  Verification of 1-3: run 29 (`receiving-scope-29.log`) was queued in the scheduler when this was written; it has not finished.
* Temporary diagnostics (eprintln in `job/construction`, DIAG/DENIED in tests) were removed; construction `🦀️.rs` is restored byte for byte.

## Update 2 (runs 29-33)

* BEFORE/AFTER CONFIRMED: with the pre-fix `metadata.rs` (plain `with_native_receiving`, no floor) the new law fails (run 31, `metadata-tests.rs:41`): `native construction exceeds original Job grant` (OwnershipLimit). With the fix it passes (runs 19, 25, 28, 29). The fix is restored byte for byte from `metadata.fixed2.rs` in the session scratchpad (only my change differed).
* `original_manifest_metadata_closes_during_source_handoff` still fails, now at its first `advance` (run 29): `binding the original work requires the frame's recorded binding to equal the control's work binding` (`frame/🦀️.rs` `bind_original`). `admit` is multi-turn (a bind turn, then the construct turn), which this law never exercised after the settled quote grew; with the `admit` resume guard and `birth` it now reaches `advance`, where a receiving frame still carries the work binding of an earlier admit turn. Not caused by the scope floor; the frame lifecycle across a multi-turn construction needs a framework fix (reset the frame binding when the construction continues in a later turn) which is not done.
* `job/🏭️construction/🦀️.rs` restore check: byte-identical to the pre-diagnostic backup; the only diff against HEAD is another agent's `ORIGINAL_CONSTRUCTION_FAILURE_ITEMS` 4 -> 1 which predates my backup. Edits others made to that file during the ~1 h diagnostic window could not be detected and would have been overwritten.
* process3d MEASURE run: run 32 was reaped while waiting for capacity, run 33 (`receiving-scope-33-process3d.log`) is queued.
* Audit candidates still plain `with_native_receiving` with a whole-grant admission check before the scope (same latent bug): store `initialization/replay/native` (physical, advance), `initialization/owners` (166, 174, 201), `operation-wire/replacement:140`; each needs its floor demand (`quote`/`demand`/`task.demands`) and a build-verified suite run.

## Update 3 (runs 34-36)

* Applied together (compile verified in run 34): `bind_original` rebinds an unstarted frame (Empty phase, no ack identity/action/work action/grant/allocation/recipient) to the new turn's work binding, because the origin path binds first and returns Pending when preparation is unfunded, leaving a stale binding for the next turn; floors added to store `initialization/owners` (3 sites) and `initialization/replay/native` (2 sites). `operation-wire/replacement:140` has no explicit demand and stays plain.
* Full `semio-plugin-runtime-ops`: unit tests 13/13 ok; `original-surface-view-read` aborts (SIGABRT, panic in destructor during cleanup after `...resumes_across_genuine_actor_epochs...` panics at original-view-read.rs:210/195). Four surface tests fail. Run 36 (isolated): `original_surface_read_pins_actual_registry...` panics at :87 `read.as_mut().unwrap()` on None, because `rig.turn(admit)` ignores a `false` and the construction needs a second turn. This is the same multi-turn `admit` behaviour as the metadata handoff law and predates my frame/floor edits (it was already visible in run 27 DIAGD, before them). These tests need the same treatment (drive admit to settlement), or the framework should settle a construction in its first funded turn; that is a separate decision.
* Not done: process3d MEASURE (the run needs ~28 GiB disk room and stalled), windowRestoreTurnsPerWireByte still provisional 64 and the MEASURE eprintln remains in production-envelope; cad editor crates; confirming the handoff law with the frame rebind.

## Update 4 (run 37 queued)

* Decision: multi-turn construction is the design; tests are wrong. `original-view-read.rs` now has `Rig::settle` (admit driven across turns, bound 64) and `Actor::settle`; all seven admit sites (read, capture, busy, actor, foreign) use it. Metadata handoff law already uses `birth`.
* Frame rebind in `bind_original` REVERTED (unproven necessary); re-add only if the handoff law still fails with the binding error.
* `operation-wire/replacement` take_input now floors at `header::<Option<RetainedOwnedProjection<M>>>()` (the demand `take_input_native` itself admits against).
* Audit left plain on purpose: `tool-run publication-and-member-refresh`, `docs/staging/checkpoint` (step with the scope's own issued grant, self-admitting), `staging/child-group`, `hydration/mutation` (pass the whole `cx` grant to a step with no demand API; a whole-grant floor would exceed the scope quantum and starve), `job/receiving/steps native_received` (generic). Converting these needs per-step demand APIs.
* Run 37 (`receiving-scope-37.log`): full `semio-plugin-runtime-ops`, serial, queued on capacity (host memory saturated by other agents).

## Update 5 (runs 38-44)

* Runs 38-42 failed to build in other agents' crates (derive dependency, `retirement_seed` refactor); run 43 (`receiving-scope-43.log`) is the first full build after those fixes and ran the `original-surface-view-read` target in 2.9 s: 3 passed, 4 failed.
* Hang located: the 2 h 45 min spin of `original_surface_read_pending_is_not_absence…` is `release_read` in `original-view-read.rs` (its `while !terminal_is_empty()` close loop makes no retained progress per turn). Every `while` in `original-view-read.rs` (10) and `metadata-tests.rs` (5) is now bounded by a 5000-turn counter that panics; `Rig::settle` panics after 64 turns. Run 44 prints the read's close demands, the stock and fuel when the bound fires (cause not yet known).
* `original_manifest_metadata_receives_under_a_turn_grant_earlier_owners_already_spent`, `original_surface_clone_capture…`, `…resumes_across_genuine_actor_epochs…` pass.
* `original_manifest_metadata_closes_during_source_handoff` still fails at `metadata-tests.rs:20:51` with the binding invariant even without the frame rebind.
* `removed_surface_view_retires_within_the_next_funded_turns` fails at the final allocation balance (born+seed 52097 vs released 50433, 1664 bytes unreleased); the test never calls `admit`, so it is independent of the settle helper and of my floors; origin not yet established.
* Floors now in tree and compile-verified (run 37): store initialization owners/replay, operation-wire replacement, child-group (`next_publication_demand` added), hydration mutation (cursor `demands`).

## Rebuild for the browser

`semio-plugin-runtime-ops` (reactor runtime custody manifest), and everything that links it: the reactor/process
extension wasm components (all four process extensions), then the host bundle. The caller-policy change affects tests only.
