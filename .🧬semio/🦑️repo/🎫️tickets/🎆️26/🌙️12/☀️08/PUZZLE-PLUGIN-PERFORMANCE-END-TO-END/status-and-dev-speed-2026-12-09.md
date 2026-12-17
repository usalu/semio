# 📊 Status and Development-Speed Report (2026-12-09 12:50)

## Progress

### Done and verified

| Area | Result |
|---|---|
| 3D precompute (brush index, `Arc` results, incremental invalidation) | 30/30 |
| 3D fill (label index, typed fill objects) | 36/36 |
| 3D windows / editor gestures, incl. mutation-latency law (9 → 8 turns via dispatch-turn worker unit) | 51/51 |
| 3D editor defects (testkit `LoadOperationDocument`) | 53/53 |
| 2D projection cache, entity index, `forget_derived` regression fix, cost laws | 119/120 |
| 5D typed conversions, shell offsets, import helper refusal fix | unit-2 112/112 |
| 2D/5D in-place `ColdMutationDiff::apply` | compiles; apply-sharing laws pass |
| Viewers (streamed writers + fingerprint caches) | 3D 7, 5D 13, 2D 6 |
| Store: no announcement envelopes encoded without backbone (removed ~2 MB/turn deflate churn) | focused law green |
| Store: `run_with` no longer widens the operation extent; `transfer_into` follows between actions | durable-group 24 → 35 of 47 |
| Retained clone: page-wise cold retirement, `cold_ceiling` derive attribute | 29/29 |
| Typed-ops publication | 11/11 |

### Open

1. **2D `original_node_emission_publishes_and_undoes_with_exact_receipts`** (the only red 2D test). This is pre-existing. The 2D publication preparation is unfunded (`RetainedCloneProgress::default()`). The fix is a full retained-mutation port for 36 kinds; the design is in `retained2d-design.md`, about 2–4k lines over six steps. The clone-authority prerequisite (`clone2d`) is done.
2. **Per-field clone turn cost.** About 36 turns per string and about 1250 per node, caused by the derive's boxed cursors. The `clonecost` lane is running.
3. **12 durable-group failures**, mostly "original work requires its original caller loan". The `durable4` lane is running. These are framework defects exposed by other sessions' refactors, not caused by Puzzle.

### Estimate

- **`clonecost` and `durable4`:** about 1–2 h each.
- **2D retained port:** realistically 1–2 days of serialized lanes, because each 2D build is about 5–30 min on the queue.
- **Ticket close:** after the retained port lands, or once it is split into its own ticket if the dev prefers. This ticket's other items are done.

## Problems faced → fixes

| Problem | Fix |
|---|---|
| `repo cargo` hangs and the installed binary is stale | `native-tests.sh` runs the pinned toolchain under `repo capacity run` |
| Scheduler grants outlived their command; wrappers hung | Relay pid probe (live tree) plus `wrapper-watchdog.py` (ended 9 hung wrappers) |
| Cargo processes sharing `build-dir` deadlocked on unit locks | `flock` around every lane's cargo |
| Stale `Cargo.lock` (`--locked`) | Offline `cargo metadata` refresh |
| Test helpers matched only `LoadDocument` | Accept `LoadOperationDocument` (2D/3D/5D) |
| Snapshot cache kept painting the old board after an in-place diff | `forget_derived()` on apply |
| Heap-law "fixes" that observe the runtime heap | Rejected and reverted, so laws stay non-tautological |
| Warden killed cargo above 9.5 GB; the 2D unit-tests link peaks at 4.1 GB above its ceiling | Warden asks to carve the 2D unit-tests crate (see below) |

## Resource use (honest)

- **Host:** 12 cores, 15.8 GB RAM; the session budget is about half of that.
- **Lanes:** 2 Sonnet lanes now (peak 7).
- **Bottleneck:** the single `flock` on the shared cargo `build-dir`. It prevents the deadlock, but it serializes every build, so more lanes mostly queue. CPU sits at load 7–20 of 12 cores, and memory has about 9 GB free.
- **Conclusion:** adding agents would not speed things up now. The build pipeline is the limiter, not agent count.

## Clean long-term solutions for development speed

1. **Fix cargo `build-dir` locking at the source.**
   - Per-lane `build-dir` with a shared read-only artifact cache, or `repo`-owned build serialization per crate graph rather than one global flock.
   - This removes the deadlock and the global serialization together, which is the biggest single win.
2. **Carve oversized test crates along the taxonomy.**
   - The 2D unit-tests crate (120 tests, 4.1 GB link, 5–30 min rebuild) should split per feature folder.
   - Then one law change rebuilds about 1/10th of the crate.
3. **Make scheduler grants die with their command.**
   - Use a pidfd/process-group reaper in the scheduler itself, instead of the ticket-local watchdog.
   - Then no agent needs bespoke wrappers.
4. **A one-shot `repo test <crate> --filter <law>` that never hangs.**
   - Promote the relay fix into the sealed implementation snapshot.
   - Then `native-tests.sh` copies disappear from tickets.
5. **First-class funded publication for every artifact kit.**
   - A generic `RetainedDiff`/`RetainedMutation` derive for keyed `PagedList` deltas and row patches.
   - Then 2D, 3D and 5D (and future plugins) get funded apply by derive, not a 2–4k-line hand port each.
6. **Diagnostics in sticky errors by default.**
   - Wrapping refusals hid the root cause; several lanes spent hours re-deriving it.
   - Always carry the original refusal, as now done for binding.
7. **Keep `HEAD` closer to the worktree** (archivist cadence).
   - Lanes could not bisect against `HEAD` because it is far behind, which forced manual hunk reversal.
8. **Per-law fast oracles.**
   - Heap and turn laws should print a per-step census on failure: quote vs. receipt, by step and owner.
   - Then the diagnosis needs one run instead of tracing patches.
