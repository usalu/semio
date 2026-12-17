# retained2d-5 report

## Result: Step B phases 1 and 2 done and green (typed Harness; funded list editor with custody, exact quotes, cancellation and the four laws on Vec and PagedList). Phases 3-4 (inserted-row clone child, modification child, `RetainedDiffApply` wiring) and Step C not built; nothing half-funded is left. One stale law still fails.

Gate: framework retained `--lib` = 21 passed, 1 failed (`diff_tests::ordered_retained_sequence_...`). `retained_row_patch_close_quote_visits_original_child_once` now passes. Log: `T/🗑️generated/retained2d-5/b6.log`. 2D crates, 2D unit lib and apply_sharing were not rerun (no 2D file touched).

## Built (all under `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/`)
- `🪡️field/🧪️tests/harness.rs`: `Turn`/`Frame`/`Call`/`Recorded` generic over the reply output; new `Harness::turn_as<O>(g,units,progress,call)`; `turn` is its `RetainedCloneStep` wrapper.
- `🪜️list-editor/🦀️.rs` (new, exported as `list_editor`, `RetainedListEditor`, `RetainedListStore`, `RetainedVecEdit`):
  - `RetainedListStore<R>`: `PagedList` over `PagedListEditCursor` (one swap per step), `Vec` over a funded step.
  - **Vec shift decision**: one quoted step per shift. Removal/insertion copy bytes `(rows moved+1)*size_of::<R>() + header`, Work `1+moved`. Growth (len == capacity) is its own step: a fresh `try_reserve_exact(len+1)` buffer, rows appended, old buffer dropped; capacity/release quoted as `(len+1)*size` / `cap*size`, `effect.actual()` set as in vec-cursor, so the receipt equals the physical allocation and release (no realloc ambiguity).
  - `RetainedListEditor<R,S>`: drives `RetainedListPlan` take/place. Phases Stage (custody `Vec<Option<R>>` exact capacity) -> Fill (chunked by `body`) -> Take (cursor edits; removed row retired via `RetainedCloneClose`, carried row stowed) -> Place (fetch from custody or the caller-staged inserted row, cursor edits) -> Release. `demand`/`work_demand` quote the exact next turn; a turn the grant does not admit changes nothing. Close ladder retires slot, staged row, custody rows, then custody backing. Reply-shaped `advance` (retirement needs the original producer invocation).
  - Limit: rows whose retirement needs an original close loan are not routed (native retirement only); wire with `retained_routed!` in phase 3.
- `🗺️list-plan`: `moved_len()`, tests module `pub(crate)`, `each_small_delta` extracted.
- Laws (`🪜️list-editor/🧪️tests/🦀️.rs`, on Vec and PagedList): post equals the slot oracle (sampled small deltas) and the frozen `list-plan` fixture; each turn run on its exact grant, plus denied variants (items, copy, capacity, release, depth minus one) that change nothing and cost nothing; cancel before every turn: nothing duplicated, nothing lost beyond removed rows, close retires exactly the held rows and ends terminal; turns follow shifted bytes (Vec turns constant over 8 vs 512 rows, copy bytes differ by exactly the extra rows; Paged turns differ by exactly the extra shifted rows). Cold-algebra equality against `apply_diff_cold` lands with the 2D cross-check (Step C).

## Open: `ordered_retained_sequence_preserves_stable_outputs_and_closes_every_prefix`
Rewritten onto `Harness::source` plus `turn_as` (typed, sources on the driving bank; `h.native` for commit, `h.turn` for close). It still fails at the first real preflight turn (demand copy 6053, depth 2: the projection of the original snapshot) with `UnsupportedOwner: source owner projection requires original Source driver`. Admitting sources on the driving bank is therefore not sufficient, and a `RetainedClone` derive on `Projection` did not help (tried, reverted). The engine (`⚙️engine/🔗️source-owner` `prepare_dispatch`) wants the original `Projection` source driven in Unique mode by a Source driver (source-hold flow); the harness has no such driver. Owner: retained-clone/storeclone.

## Next phases
3. Inserted-row child `RetainedFieldPreparation<R>` over `diff.project(inserted index)` feeding `stage_inserted`; modification child via `get_mut_source_step` + `RetainedDiffApply<R,Patch>`.
4. `RetainedDiffApply` impl (preflight validate + stage, commit = editor turns, close = editor close), reply routing via `retained_routed!`.
5. Step C: 2D TargetRegions and KindCompatibility fragments, lift the `kind_compatibility` refusal, funded cases in the 2D `retained-diff` crate.
Logs in `T/🗑️generated/retained2d-5/` to delete at ticket close.
