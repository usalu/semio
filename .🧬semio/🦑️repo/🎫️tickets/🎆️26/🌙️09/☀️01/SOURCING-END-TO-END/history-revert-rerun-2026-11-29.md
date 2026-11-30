# History: revert to command and Replay again (2026-11-29)

## 1. Revert to command: `OwnershipLimit ... beyond what the turn ceiling can ever issue`

### Root cause
Not a too-low ceiling and not a wrongly quoted 6-item body. The refusal is raised in `admit_original_construction`
(`🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs`, `if work>0&&!owed.fits(ceiling)`). `OriginalConstructionDemand::fits`
requires `depth>0`, so a demand with depth 0 is refused under every ceiling whatever its other numbers. The logged demand
`6 items, 2949 copy bytes, 0 capacity, 0 release, depth 0` is the fixed Source/capture overhead around
`OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:0}`, i.e. `construction(RetirementDemand::default())`.

That demand is quoted by exactly one caller: `OriginalReplayResident::settle`
(`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/🦀️.rs`). `settle` resumes a construction whose
constructor already ran but whose native frame was interrupted (turn yielded or hit its deadline mid effect); it re-enters
`admit_original_construction` and re-quotes the whole construction, but it quoted a zero default instead of the demand the
construction began with. Only the interrupted-frame state (`recovering`, no source, not complete) reaches the ceiling check, so:
- natively, with a generous fixture grant, the replay-resident constructions finish in one turn and `settle` takes the
  early-return branches: the toy-app law `an_opened_instance_acts_as_its_admitted_actor_across_reload_and_on_the_revert_route`
  passes;
- in the browser turns are cut by `should_yield`/deadline, `settle` reaches the check with depth 0 and refuses.
`revertToCommand` is the one history verb that drives the resident across turns (`framework_revert_unit`: `if resident.constructing(){resident.settle(cx)?}`), which is why undo/redo are unaffected.
The 12:00 hypothesis (`256 -> 4096` work units of the `revertToCommand` reserved job contract) did not touch this path.

Reproduced against 6081 (15:56 build) with `probe-revert.ts` (log `🗑️generated/history-probe-revert.log`): the same `original-turn.semantic OwnershipLimit: original construction needs 6 items, 2949 copy bytes, 0 capacity bytes, 0 release bytes at depth 0 ...`, then `input #12 revertToCommand refused: dispatch-failed` (the typed-operation completion error), curated table unchanged.

### Fix (no numbers inflated)
`OriginalReplayResident` now keeps the demand of its in-flight construction (`constructing: Option<OriginalConstructionDemand>` instead of a bool). `drive` records it when the constructor runs and clears it when the construction settles or fails; `settle` quotes that stored demand. A construction that legitimately needs 6 items is therefore admitted exactly as it was on its first turn; nothing is split and no ceiling is raised.

Files:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/🦀️.rs` (product)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/retire-tests.rs` (test)

### Test
New native law `a_resident_cut_inside_its_constructor_settles_under_the_quote_it_began_with` in `retire-tests.rs` (crate
`semio-os-store-engine-replay`): sweeps a clock cut over every deadline check of the constructing turn, then drives the resident
with `settle` and requires no `beyond what the turn ceiling can ever issue` refusal, at least one swept cut that left a native frame
awaiting recovery, and a terminal-empty resident afterwards. Script: `history-replay-resident-test.sh`.

Ran (plain cargo, shared target `/Users/ueli/t/src-e2e`, `-j 2`, crate `semio-os-store-engine-replay`, `repo cargo` not used: the target-dir lock queue held the build for ~26 min): whole crate 5 passed, 0 failed (the new law plus the four existing ones). Honest limit: natively the sweep leaves 157 of the swept turns with the construction still in flight (so the stored quote is exercised and asserted equal to the construction's own demand), but no swept cut reaches the interrupted-native-frame state that triggers the browser failure (`pending_recovery` never observed), so the law pins the invariant, it does not fail on the old code at runtime. The exact browser state is only reproduced by the wasm journey.
Also added `OriginalReplayResident::in_flight()` (observability of that quote).

## 2. Replay again stays disabled

### Finding
Not reproducible as a product fault. The 15:56 failures (en and de) are `TimeoutError: click ... shell.time-travel.rerun ... aria-disabled="true"` at the *retry* line of the journey (`if (!landed) { await arm(); await rerun.click(); }`), not at the `isEnabled` assertion after a landed cancel:
the cancel arrived after the replay had already finished, so the session was `Reviewing` with a current report and no fault, where Replay again is refused by design (`rerun_refusal`: `report.is_some() && fault.is_none()` is `Illegal`; reason element = `RefusalIllegal`). Replay again exists only after a cancelled or faulted replay (or when the drafts changed and no report exists). "Exit after a finished replay" then failed only as `blocked` by the failed predecessor.

The retry therefore clicked a control that is correctly disabled. With the machine loaded (10 cores, load ~10) the replay is slow enough for the cancel to land: against 6081, `STEPS="history edit"` passes completely in en and in de (cancel replay then rerun and exit after a finished replay included), and in the full en run all `history edit` steps pass.

### Fix
Journey only (`journey-history.ts`, ticket file): when the cancel did not land, the retry now does what the product allows: Exit the finished session, begin the edit again, fill 3, re-arm the cancel observer and Accept, instead of clicking the disabled Replay again. All assertions are unchanged; the justification is that the old retry contradicted the deliberate rerun rule.
The rule itself is pinned natively by the language-agnostic lifecycle law (`🧰️framework/🔨️modules/⏪️time-travel/🧪️tests/🧫️fixtures/🧫️lifecycle-law/🔣️.json`: scenarios "a cancelled replay is rerun and finalized" and "a faulted replay is rerun once, then a current report makes rerun illegal"; Rust tests `every_scenario_replays`, `every_context_reviews_as_the_fixture_says` in `🧪️tests/🔬️unit/🦀️.rs`, which asserts "rerun iff a replay is needed or a fault is shown").

Native check of the rule: `semio-framework-time-travel --lib` does not compile at the moment (42 errors, all in `🔨️modules/⏪️time-travel/♻️retirement/🧪️tests/🦀️.rs`: `close_step`/`reserve_step` called with the old arity, a peer API change), so `every_scenario_replays` could not be re-run. Not touched by me.
Journey syntax checked with `bun build`; the new retry path was not exercised (it only runs when the cancel loses the race, which did not happen in any of my runs).

## Wasm
Fix 1 is product code (store replay, compiled into the sourcing wasm and the hub): a rebuild is needed, then re-run `JOURNEY=history STEPS="revert to command" ... en de`. Fix 2 is journey-only: no rebuild.

## Runs against 6081 (15:56 build, before the fix)
- `probe-revert.ts`: reproduced the OwnershipLimit.
- Full history journey en: revert FAIL (this bug), transfer-area steps FAIL (`command.category.transfer`, `exportArtifactDocument not listed`: another owner), all other steps PASS including all 11 `history edit` steps.
- `STEPS="history edit"` en and de: 11/11 PASS each.

## Addendum (after rebuild 10): the fault persisted, second root

Rebuild 10 contained the `settle` fix and the browser fault was identical, so `settle` was not the (only) depth-0 quote. Telling detail I had overlooked: the browser message says 6 items / 2949 copy bytes, while a depth-0 `settle` quotes 5 / 2873 (the +1 item and +76 bytes are the capture a fresh attempt owes, `admission.authority.is_none()`). The browser failure is therefore a FRESH construction attempt quoted with depth 0, not a resume.

Cause: `original_construction_reserve` (`🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs`) copied the caller's depth into the quote unchanged, and `OriginalConstructionDemand::fits` rejects depth 0 under every ceiling. Many resident actions and constructors build their demand from an empty/default `RetirementDemand` (about 70 `resident.action(cx,d,..)`/`construction(d)` sites across history replay, checkout, checkpoint, publication, native-vcs, instance construction); I could not single out which one the revert route posts without a wasm run, and I did not need to, because the invariant is the same for all of them.

Decision (from the code): every construction runs inside its own native frame, so the quote is never shallower than depth 1. Fix at the single quoting point: `original_construction_reserve` now yields `depth: demand.depth.max(1)` (settled quote, step floor and `admit_original_construction` all derive from it). No caller was changed, no ceiling raised. The earlier `settle` fix stays (a resume must keep its own quote).

Test (native, `retire-tests.rs`): `a_depth_zero_demand_is_quoted_as_the_frame_it_runs_in` asserts the quote's depth is 1 for a depth-0 demand (fails on the old code) and drives a fresh depth-0 construction to settled with no ceiling refusal. Together with the time-travel agent's abandoned-turn laws: `repo capacity run --memory=2000 --cpu=2 -- history-replay-resident-test.sh` for `semio-os-store-engine-replay --lib`: 7 passed, 0 failed. The browser state itself is still only reproducible with the wasm.

Wasm: YES, a rebuild is needed (product change in `semio_framework_job`, which every plugin and the hub link). After it: `JOURNEY=history STEPS="revert to command" <bun> $T/journey-history.ts en de`, and `probe-revert.ts` (expect `[ "KVH C24 100×200" ]` after the Backwards action). I have not verified against 6081 because the served build predates this fix.
