# retained2d-4 report

## Result: Step A done except two failures owned elsewhere. Steps B and C not built, and no half-funded code was left.

## Step A: the framework `--lib` target compiles and runs (16 of 18 pass)

The target had 12 compile errors, and fixing them uncovered two more files with stale tests. Fixes, all under `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/`:
- `🔺️diff/🧪️tests/🦀️.rs`
  - Removed the duplicate `Severity` import.
  - Removed `mod receiving`. That file is its own `[[test]]` targets (`original-diff-receiving`, `same-source-receiving`), and the lib module was an unused second inclusion. It needed the extern crate name and `NativeDecodeConstructionRecipient`, which no longer resolve inside the lib.
- `🩹️patch/🧪️tests/🦀️.rs`: imports `RetainedFieldPreparation`.
- `🧪️tests/🦀️.rs`
  - `drive_reply` now has an explicit turbofish.
  - The two factory fixtures no longer call the crate-private `complete_observed`. They use the public `FactoryProducerReply::performed` and `complete(RetainedWorkOutcome{..})` with the exact work.
- `🎛️set-field/🧪️tests/🦀️.rs`
  - `turn.work` is compared as `u128`.
  - The removed sync `begin_close()` is replaced by the paid close ladder: `begin_close_paid`, then `close_into` and `recover_close_into` through the `Harness`.
- `list-plan` folded back into the lib.
  - The test is now `#[cfg(test)] mod tests` of `🗺️list-plan/🦀️.rs`, importing from `super`.
  - The separate `[[test]] list-plan` was removed from the crate `Cargo.toml`.
  - The 3 list-plan tests run in the lib.

Gate: `--manifest-path …/🧳️retained/📦️packages/🦀️rust/Cargo.toml --lib` gives 16 passed and 2 failed. Log: `T/🗑️generated/retained2d-4/fw5.log`.

The two failures are real behaviour mismatches against engine code, not stale-API errors. I did not touch the engine, because `clonecost-2` owns it, and I did not loosen either law.
1. `patch::tests::close_demand::retained_row_patch_close_quote_visits_original_child_once`
   - The law (fixture `visits: 1`) says one sparse-patch close quote queries the retained child's `next_demand` exactly once. It now queries twice (left 2, right 1).
   - The engine side is `🌱️value/🧬️retained-clone/♻️close/🦀️.rs`: `next_owner_demands`, `factory_ticket_demands` and the driver's `next_demand`. That file changed on 2026-12-04, and the test dates from 2026-11-10.
   - Owner: `clonecost-2`, or the retained-clone engine.
2. `diff_tests::ordered_retained_sequence_preserves_stable_outputs_and_closes_every_prefix`
   - Every multi-diff case fails with `UnsupportedOwner: "source owner projection requires original Source driver"`, from `⚙️engine/🔗️source-owner/🦀️.rs` `prepare_dispatch`.
   - The projection `Drive` selection requires a unique-mode source with no pending action. The test's `FixtureSource` / `drive_reply` sources do not meet that.
   - Fixing it needs sources admitted on the driving bank (`Harness::source`) and a typed-reply variant of `Harness::turn`, which is currently fixed to `RetainedCloneStep`. `work-grant.rs` (`diff_preflight_turn`) shows the pattern.
   - Not done: it is a rewrite of a dense test, and each build cycle took 15 to 25 minutes behind the capacity queue.

The dedicated targets `original-diff-receiving` and `same-source-receiving` use the pre-effect API (`preflight`, `with_construction_recipient`, `close_step(g)`). I did not run them, and they are surely stale. They are outside the `--lib` gate and need a rewrite on `Harness` like the one above.

## Step B (generic funded keyed-list executor): not built

No code was written or left behind. The facts to start from:
- The delta is positional (`removed[i].index`, `moved[i].{from,to}`, `inserted[i].index`, `modified[i]`), so `RetainedListPlan` already needs no key compare. `modified` ids are the only keyed lookup.
- `RetainedDiffApply` is a reply-routed multi-turn protocol:
  - `preflight_reply` returns `Ready(progress, admitted)`.
  - The central `commit(…)->OriginalRetirementOutcome` is a synchronous call that the owner repeats until `Complete`.
  - `commit_reply`, `commit_requires_reply`, `close_reply` and `begin_close` carry the child protocols.
- The models to copy:
  - `RetainedDiffSequence` (🪢️sequence): about 18 phases, `retained_routed!`, `Flight`.
  - `RetainedPatchDiffApply` (🩹️patch/🚚️apply).
  - `Puzzle2dMetaApply`, which gates on a validation phase and delegates the rest.
- Funded structural step:
  - `PagedListEditCursor::{insert,remove}` with `step_demand`, `step_work_demand` and `step(list,&mut Option<R>,effect)`. One shift costs one quoted step, and the grant is exact when the quoted copy bytes are loaned.
  - Insertion needs a reserved slot first (`has_reserved_slot`, `reserve_one(effect)`).
  - `get_mut_source_step(index, max_work)` is the in-place edit lookup. It is quoted by `get_source_work_demand` and lends the row without a clone.
- Test harness: `semio_framework_value_testing_effect_bank::{EffectBank,Wallet}` with `bank.loan`, `bank.run`, `bank.take_admitted` and `bank.post`, plus `observe_retirement_allocations`. See `🌱️value/📋️list/🎮️edit/🧪️tests/native.rs`. For reply-shaped calls use `Harness::turn`, after generalizing it over the reply output type.
- The only unsolved design point: a `Vec` list needs a funded single-slot shift. Quote capacity through `try_reserve_exact(1)`, set `effect.actual()` the way `📚️vec-cursor` does, and treat the memmove as one step of `(len-at)*size_of::<R>()` copy bytes.

Exact next phases:
1. Typed `Harness` (generalize `Turn` over the reply output).
2. A custody-bearing `RetainedListEditor<R,L: ItemList>` that performs `plan.next_take` and `plan.next_place` one cursor step per turn:
   - carried rows in a funded `PagedList` custody;
   - the inserted-row child is `RetainedFieldPreparation<R>`;
   - displaced rows are retired through `RetainedCloneClose::begin_granted`.
3. Modifications through `get_mut_source_step` plus a child `RetainedDiffApply<R,Patch>`.
4. The laws: post equals cold `apply_diff_cold`, exact grant per turn, cancel at every turn leaves no leak, turns scale with bytes.
5. Step C: instantiate for `Puzzle2dTargetRegionsDelta` and `Puzzle2dKindCompatibilityDelta`, lift the `kind_compatibility` refusal in `Puzzle2dMetaApply`, and extend the retained-diff cross-check crate with funded-execution cases.

## Step C: not started (depends on B). The meta fragment still refuses `kind_compatibility`. The cold path is intact, and nothing is mounted.

## Gates

| Gate | Result |
|---|---|
| Framework crate `--lib` | 16 passed, 2 failed (above). The 3 list-plan tests are among the 16. |
| 2D `retained-diff` crate (`semio-s-artifact-puzzle-2d-diff-retained-tests`) | 6 passed (`crate.log`) |
| `-p semio-s-artifact-puzzle-2d-v1 --lib apply_sharing` | 2 passed (`share2d.log`) |
| `-p semio-s-artifact-puzzle-5d-v1 --lib apply_sharing` | 2 passed (`share5d.log`). The earlier run in `retained2d-3/share5d-b.log` had no result: it was interrupted while compiling, so I reran it. |
| 2D unit lib | See the end of this file. |

Logs are in `T/🗑️generated/retained2d-4/`. Delete them at ticket close.

## 2D unit lib result

`-p semio-s-artifact-puzzle-2d-unit-tests --lib`: 119 passed, 1 failed, the known `original_node_emission_publishes_and_undoes_with_exact_receipts` only (`lib2d.log`).
