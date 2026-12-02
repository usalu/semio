# Thesis MediaIn: host lifetime deadline and teardown

## Cause 1: 30 s host lifetime spans the whole open (harness model error)

- `HostLifetimeStock::ELAPSED` mirrors `NativeFrameRootPolicyV1::initiating_event` (30 s per initiating native event). It is correct for the native frame caller.
- The PDF thesis opens through the browser shard path (`shard_media_in_open`). In the real shard host every delivered shell event and every scheduler tick is a separate turn that receives a Kernel-issued input (`IssuedShardTurn`, `OriginalShardEvent` in `plugin/host/shard`), with its own fuel, grant and deadline; a lost turn deadline is a retryable `plugin.reactor-turn-deadline` fault. The host never debits one 30 s lifetime across the 95 k turns of an open.
- The harness armed `arm_host_lifetime` ONCE before the first command page, so wall time, fuel and retained stock of all turns were debited against one native event. After ~1550 pages (2939 turns, 29.99 s) the fixture refused with "host lifetime deadline exhausted".
- Not quadratic: the logged `ShardTurn` records show constant per-turn work (415-540 fuel, 16 copied items, 1358 copied bytes) for page 1 and page 1550 alike. The ~10 ms per turn is debug-build harness overhead (reactor turn, page encode, ack bookkeeping), flat across the open. 1550 pages x about 2 turns per page is simply the 6.3 MB in 4 KB pages.

Fix: `shard_media_in_open` re-arms the host lifetime for every shard turn (a turn is one host event), so the 30 s wall, the lifetime fuel and the retained stock are still enforced per event, never across events. The ceiling is unchanged.

`ShardTurn` now records `wall_us`; `shard_census` prints the mean wall time per eighth of the open so a quadratic open would show up.

## Cause 2: teardown double panic aborts the test binary

`ColdDocumentPairIngressRegistry::drop` asserted `thread::panicking() || empty`. The registry lives in a thread-local, so it is dropped during thread teardown, after the test panic was caught; `panicking()` is then false, the assert panics inside a TLS destructor and Rust aborts ("thread local panicked on drop"), hiding the first failure. The drop now reports the leak on stderr and never panics.

## Harness changes (same file `harness/🦀️.rs`)

- `shard_media_in_open`: lifetime re-armed per shard turn; every UI patch the instance publishes during the open is acknowledged with `PatchAck` like the shell does (previously only close/surface helpers acked).
- `shard_turn`: each turn is issued its own event stock (`fixture_succeed_event_stock`), `ShardTurn.wall_us` added, census prints mean wall per eighth.
- `shard_close_instance`: the failure message now carries close work, retained progress, grant, ceiling, MoreWork sources and the app diagnostic.

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs` (drop no longer panics)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🧰️harness/🦀️.rs`

## Results (package `semio-s-artifact-stdio-pdf-pdf17-media-in-tests`, logs in `🗑️generated/thesis-*.log`)

- Original failure fixed: the open (6.3 MB, 1550 pages, ~95 k turns), the edit and the Save now run to completion; no lifetime refusal, no abort, the first panic is reported cleanly.
- 13 of 14 tests of the package pass (runs 5-8).
- OPEN: `media_in_of_the_bachelor_thesis...` still fails afterwards in `shard_close_instance`: the instance does not retire within 16 384 close turns.
  Not a stock problem: with a fresh event stock per turn the grant at failure is full (528 MB copy). Not unacked acks or patches (both now delivered). Close turns cost ~5.5 ms wall each and ~11 fuel; `retained_progress` creeps ~1.8 items and ~72 bytes per turn (linear, same rate at turn 4 k and 40 k); MoreWork sources are `close_cleanup, reconcile, lifecycle`; `app.close_terminal_is_empty()` stays false and the pump holds `session=true`. A run with a 4 M-turn cap was still looping after 58 min. The profile (`sample`) shows the time in `dirty_surface_render::drive_turn_reconcile` -> `PatchTracker::has_drivable_work/has_work` (a thread-local tracker the closing instance keeps re-arming), so the thesis-sized document makes the reactor reconcile/close-cleanup arm MoreWork forever without publishing a patch or releasing the app; the 2-page documents retire in a few turns. This is a separate defect behind the former 30 s masking (reactor `reconcile_arms_turn` / `plugin_step_close_cleanup`), not the host lifetime.
- Not run (per coordinator): page-editor-tests, page-editor-authoring-tests, native-save-original-tests.

## Close livelock follow-up (framework)

Diagnosis (runs 4-13, logs deleted):
- Reconcile spin: `PatchTracker::has_drivable_work` counted a closing instance, so `drive_reconcile_within` burned its whole 1024-opportunity budget every turn on a drive that could pick nothing (about 5 ms per turn, the `sample` profile). Fixed with `has_drive_candidates` (same predicate without the closing term) used by the drive loop; `reconcile_arms_turn` still arms the turn for a closing instance. Per-turn wall dropped from about 5.5 ms to about 1 ms (full package 279 s -> 148 s).
- Close pump: `plugin_step_close_cleanup` ran ONE pump call (a third of a lifecycle step) per host turn. It now runs up to `RUNTIME_CLOSE_PUMPS_PER_TURN` (256), ending at the first non-Ready status or the first step that released nothing (the zero-progress stall is counted per funded turn; an unconditional loop made 3 tests fail with `plugin.internal.zero-progress`).
- With both fixes 13 of 14 tests pass (run 5) and the thesis close is faster, but the thesis instance still does not retire. The close rung is `OwnedStores document phase=CurrentSnapshot active=true advance=false`, demand 0/0/0 depth 7: the document store disposer is retiring the thesis snapshot through the derived `RetireOwned` cursors, which pop one drop-owning element per step (`Collection::close_step`). Retained progress per turn stays at the 16-item baseline of any turn, i.e. the lifecycle steps of a turn after the first make no measurable progress; I could not find why (the later steps return without a stall reading and without a `should_yield`). The next measurement is a per-step print in `close_owned_stores_step` (stage, step, grant, demand); I added it and could not run it: after run 9 every `repo cargo` run failed in source capture because another process kept editing `/Users/ueli/.l/3f08/s/repo/.storybook` ("kept changing in all 4 attempts"), and an earlier run was blocked by `semio-plugin-instance-jobs` exceeding its 262144 byte source boundary through another agent's edit.

## Additional files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs` (multi-step close pump per turn)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🩹️patches/🏃️tracker-drive-and-work-predicates/🦀️.rs` (`has_drive_candidates`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs` (drive loop uses it)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧪️tests/🔬️reconcile-spin/🦀️.rs` (new law `a_closing_instance_does_not_burn_the_drive_loops_opportunity_budget`, in the reactor-core unit test host; not yet run)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` (`typed_operation_diagnostic` now ends with the close blockers)

## Owned-store retirement: per-element ladder (root cause, session 3)

- The close grant of a turn moves at most 16 items (`TEST_RETAINED_POLICY` mirrors the host policy: 16 items, 32 KiB copy, 1 MiB capacity/release, depth 128). `Collection::close_step` (and `DequeCollection`) retired every drop-owning element through the full ladder: pop into `pending`, reserve a frontier slot, birth the element cursor, push it, step its fields, pop the terminal scaffold. That is about ten items per element, each item one step, so a snapshot with N owned elements needs about 10 N / 16 turns. The thesis snapshot (typed content-stream operators, COS objects) has far more than 16 384 x 16 / 10 owned elements, so the close can never finish inside the turn ceiling, and the retained progress shows exactly the flat 16 items per turn.
- Not a bug in the pump, the reconcile drive or the close ladder rung: they grant what the policy allows. The cost unit was wrong: one item per element instead of one item per slice.
- Fix (`value/♻️retirement/📋️collection/🦀️.rs`): a drop-owning collection releases the run of cold elements at its tail (each element is cold when its own `retirement_cold_bytes` quote is `Some`, the same quote the whole-owner cold path uses) in ONE step: one item, one work unit, `count * size_of::<T>() + header` copy bytes, the summed cold bytes as release. The slice is bounded by `COLD_SLICE_ELEMENTS` (1024), by the body's copy grant and by `COLD_RELEASE_CEILING_BYTES` (64 KiB), so quote and step stay constant time and agree. Elements that are not cold still retire through the ladder, unchanged.
- Regression test: `original_controlled_large_owned_snapshot_retires_within_a_size_proportional_step_bound` in package `semio-framework-value-retirement` (`🎮️controlled/🧪️tests/🦀️.rs`): 4 096, 65 536 and a 16 384 element deque of `(String, Vec<u32>)` drained with one item per step; asserts at most one step per element, at most `2 * ceil(N / slice) + 8` steps and linear growth over slice.

## Tool blockage

All `repo cargo` runs failed in `build:implementation-source` with `Internal error: Bounded physical current reset intent required` and later `Bounded original image retirement record required`: another agent was rewriting `🧰️framework/🛍️products/🦑️repo/…/♻️reset/🟦️.ts` at the same time. `close-run.sh` (this folder) retries only such tool errors every 3 minutes, up to 8 times.

## Status

Unverified after the last edit: the edits since run 5 (stall break in the pump loop was verified in run 5; the debug prints were removed afterwards) compile only in principle. The thesis test still fails at close; the new reactor law has not been run.

## Close rate investigation — handoff

State at hand-off (runs 5-19, thesis test `media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally` in `semio-s-artifact-stdio-pdf-pdf17-media-in-tests`, workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml`). The thesis close still does NOT retire in 16 384 turns. All other media-in tests pass (13/14). Use `close-run.sh <manifest> <package> <log> [args]` (runs with `SEMIO_SOURCE_SNAPSHOT_MODE=off`, retries repo-tool errors). Logs: `🗑️generated/close-*.log`; delete when done.

### Done and verified
- `semio-framework-value-retirement` fully green (run 18, default 262144-byte source boundary; the temporary override was reverted): cold-slice release for drop-owning collection elements (`📋️collection/🦀️.rs`: `cold_slice`, `COLD_SLICE_ELEMENTS`=1024, bounded by the body copy grant and `COLD_RELEASE_CEILING_BYTES`), regression tests in `🎮️controlled/🧪️tests/🦀️.rs` (65 536-element `Vec`/`VecDeque` with a covering grant, 262 144 elements with a 12 MiB backing), the stale cold-quote test fixed (ceiling is 64 KiB, fixture capacity 8000), and the lib test modules that need only the public surface moved into the new target `retirement-lib-laws` (`🧪️tests/🔬️lib-laws/native.rs`) to meet the source boundary (the pre-existing crate was already 6.7 KB over). Small `doc(hidden)` accessors were added for it (`Leaf::value`, `Bytes::original`, public `close_step` on `Leaf`/`Bytes`/`OriginalResult`, `pub use OriginalResult`).
- Rejected: releasing a large contiguous backing in chunks via `shrink_to`: the allocation ledger prices a realloc as a birth (observed `(131088,196608)` vs receipt `(0,65520)`). A backing above the release grant still stalls; a covering grant is required (the thesis grant is 512 MiB, so this is NOT the thesis blocker).

### Measurements (thesis close)
- Pump: 3 pump calls per lifecycle step (outcome-ack, resume, step), 256 calls/turn = ~85 job steps/turn. Raising the cap to 16 384 gave no more ladder steps and made the test 5x slower; cap is back at **256** (`RUNTIME_CLOSE_PUMPS_PER_TURN`).
- A close turn costs ~365 µs wall (native, debug) of the 8 000 µs interactive ceiling; the 50 M turn fuel is essentially unused (49 999 978 left at the end). So neither fuel nor time ends a turn.
- Each owned-store ladder step moves exactly 1 copied item, never zero (200 k calls, 0 zero-progress in `close_owned_stores_step`); the stage stays `0` (document store, `CurrentSnapshot`) the whole run. The engine gates (work, admission) and the two owned-store gates never fire.
- Ledger (run 18): `[batches 3260, ladder steps 208252, ...]` = 64 ladder steps per `advance_close_batch` (the policy item cap 64 of `INTERACTIVE_COMPONENT`), only 3 260 batches in 16 384 turns, mounted grant not exhausted (copy 1 MiB, nothing posted), context grant 528 MB. So ~99.7 % of the ~1.3 M close job steps do no close work: they return before the mounted close (`advance_source` early exits). Run 19 adds per-exit counters to find which.
- The collection counters showed few `Vec` cursor events: the ~200 k single-item steps are cursor transitions of derived records/enums/boxes, not `Vec<T>` element pops, so the cold slice does not touch them. Warm-element batching (known release quote, plain drop) is still to do, but first the 99.7 % job-step waste above.

### Temporary diagnostics that MUST be removed before finishing
- `CLOSE_BATCH_DIAG` (24 atomics) and its updates in `advance_close_batch` (`🏇️mounted-owner/🦀️.rs`), the `mark()` calls in `advance_source` (`⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs`), the `eprintln!` print of the ledger in `close_diagnostic` (`🧵️instance/🔌️plugin-app-impl/🦀️.rs`, `OwnedStores` branch), and the leftover `zmark` helper plus the `disposal gate`/`stores gate` prints in `🪜️maintenance-ladder/📥️staging/🏪️lifecycle-stores/🦀️.rs`, and the `work gate`/`engine admits gate` prints in `♻️retirement/🎮️controlled/🦀️.rs`. Earlier `[CLOSEDIAG]` prints were already stripped by another agent (they broke heap-observation laws in `semio-plugin-tests-03-2`: prints that allocate are forbidden; only atomics + `eprintln!` of integers are safe, and even those must go).

### Open items / next step
1. Read the run-19 ledger (`close-media-in-19.log`, line `[CLOSEDIAG] batch ledger ... | advance_source: calls, yield_top, cell_busy, pages, drain, maint_prog, maint_open, surfaces, ladder`) to see where the other ~99.7 % of job steps exit, and fix that (candidate: the maintenance/lifecycle sources each take a job step before the ladder).
2. Then raise ladder steps per batch beyond 64 only through a derived (not constant) policy, extend batching to warm elements, and re-measure turns and µs/turn.
3. Remove all diagnostics, then: `semio-plugin-tests-03-2` (root Cargo.toml, `--no-fail-fast`, 53/53 incl. `original_guest_job_loan_retains_whole_value_error_and_actual_context`), `semio-framework-value-retirement`, and the whole media-in package green.
4. Known independent failures: `semio-plugin-tests-07-2 --lib` has 3 time-travel scaling laws failing the same way with the slice disabled (not caused by this work). The new reactor law `a_closing_instance_does_not_burn_the_drive_loops_opportunity_budget` (`⚛️reactor/🧪️tests/🔬️reconcile-spin`) is run by `semio-plugin-tests-03-2`.

### Addendum (after run 19-20)
- Run 19 failed at `rung=[GrantedMounted]` (not `OwnedStores`) with different totals (copied_items 533 875): the tree moved under the measurements (other agents edit the close and tool-operation paths), so re-measure before trusting the OwnedStores numbers above. The ledger print was moved to the top of `close_diagnostic` (plugin-app-impl) so it shows for any rung, and is now allocation-free (stack array + `eprintln!`), but it is still a diagnostic to remove.
- Run 20 was cancelled by SIGINT while waiting for host capacity (no result).
- `semio-plugin-tests-03-2` laws with heap observation must stay green: do not leave any print/Vec/String in the close path when finishing.
