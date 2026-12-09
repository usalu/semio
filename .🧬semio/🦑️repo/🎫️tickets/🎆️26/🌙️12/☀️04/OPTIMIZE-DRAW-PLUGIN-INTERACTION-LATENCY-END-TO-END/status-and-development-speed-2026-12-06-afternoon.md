# Status and Development Speed (2026-12-06, 16:00)

Supersedes `status-and-development-speed-2026-12-06.md` (02:30).

## 1. Progress

The performance work itself is unchanged since the morning. All eight optimizations are implemented, and their direct tests are green (see the 12-05 report, section 1). Today was verification of the parts that touch every plugin, plus repair of broken test infrastructure found along the way.

| Area | State |
|---|---|
| Scene batching, incremental plan, stroke outline, render gate, build profile, draw editor, viewer, export | **Green** (unchanged) |
| Relay: post-turn-relay `original_unit_flow` (4 tests) | Root cause found: the fixture stock was drained, because the copy budget is never refilled. Fixed by sizing the stock from `FIXTURE_TURN_BOUND`. A first attempt put the const in the wrong module; that is corrected. Run a18 is compiling (565 crates). |
| Relay: actor publication and vocabulary | **Green**, including the new crossing-codec round-trip test |
| Actor crate (`semio-framework-actor`) | 10 failures, all pre-existing drift (not caused by this ticket). Fixed statically: 2 product bugs (result page bytes during admission), and fixtures that now use the code's own quote functions. Waiting on a build (`actor-crate-test-repair.md`). |
| Shard, shard-laws, shard-executor (kernel test driver) | Executor 10 of 15, laws 66 of 90 in run 3. The root cause of most failures was a too-small driver grant; fixed. Identity tests were fixed at the root (an allocating waker in `block_on`, chunk cutoff, authority return). A 64-byte probe and exact crossing counts wait on a build. |
| `plugin-tests-16` | The batching test's setup was fixed. `original-emission` is **not** caused by the batching, as the one-unit experiment proved. Its root cause is being probed (`[DIAG-UNIT]`). Run `t16-d` is compiling. |
| End-to-end browser latency | The dev server is building again: 668 compiler artifacts, past the old schema blocker. The probe is ready (`end-to-end-latency.md`). |
| `refreshed_turn` stock check | Proposed, audited and reverted: 7 tests rely on clamped grants (`refreshed-turn-stock-audit.md`) |

## 2. Problems hit today, and fixes

- **`repo` capture crash.** "Closed captured runtime entry command required" blocked every new `repo cargo`. Cause: another machine grew the stdin loader to 34,855 characters, while the entry schema cap was 32,768 and the closure schema already allowed 65,536. Fixed:
  - one owner of the limit;
  - the error now names the failing field and limit;
  - a test fails at 75% of the bound.

  Details in `repo-entry-capture-crash.md`.
- **The fix did not reach runs.** `repo` runs from a sealed snapshot of its own sources, replaced only by promotion. After promotion, the door fails with `partitionKernelMissing`, because the snapshot-relative key and the live-relative key don't match. **This currently blocks every new `repo cargo` on this host.** An agent is fixing the key normalization. `SEMIO_REPO_SEAL=live` is not accepted as a workaround.
- **Memory warden killed `t16-batch-b`** after 2¼ h. The memory guard killed several others too: exit 130 and 143, swap at 7.6 of 9.2 GB.
- **Torn snapshots:**
  - kernel-history fault-label count (111 vs 112);
  - `FIXTURE_TURN_BOUND` module placement.
- **Silent launch deaths.** Shard runs 4 to 6 died because `nohup … &` was started inside a background tool shell. Fixed: runs now launch as one background call with `EXIT=$?` in the log.
- **Disk below the hard watermark** (13.5 GiB "free" by the tool's measure). `repo cache gc` is blocked by the same crash. I deleted 330 MB of finished ticket logs; builds wait for space instead of failing.
- **Our own regression:** the crossing-codec test needed the `entrypoint` feature of `semio-framework-async`. Fixed.

## 3. Expected finish

- **Blocker first.** No new `repo cargo` can start until the sealed-partition key fix lands. Estimate: 30 to 90 minutes.
- **Then two queued reruns,** about 1 to 2 hours each under memory pressure, run in parallel where memory allows:
  - shard driver run 10;
  - actor fix 4.
- **Already running and unaffected:**
  - relay a18, followed by the wgpu check;
  - `t16-d`;
  - the dev server, with the probe about 15 minutes after the server is up.

**Estimate: 4 to 7 hours** to all green plus end-to-end numbers, then ticket close. The main risk is the tool blocker lasting longer.

## 4. Anticipated risks

- The sealed-partition fix sits in an area other agents are editing right now (`🏛️sealed`). Expect more churn or conflicting edits.
- `original-emission` may expose a real unreceipted allocation in post-publication revalidation (`revalidate_mounted_publication`). That would be a product fix in the plugin SDK.
- The shard identity 64-byte allocation in `execute_turn` may be a real per-turn leak for every plugin.
- Memory: each big Rust test run needs 1.2 to 3.5 GB. More than 3 or 4 at once triggers the warden.

## 5. Resource use

- **Agents active:**
  - relay verification;
  - shard test driver;
  - `plugin-tests-16`;
  - actor-crate repair;
  - `repo` capture and partition fix.

  Read-only audits ran on a Haiku agent.
- **Builds:** five large runs concurrently today, which is the memory ceiling. Every slot beyond that was killed by the warden. CPU is not the limit; memory (16 GB) is, and from now on the `repo` tool blocker. While builds wait, agents do static root-cause work, which is how most fixes today were found.
- **Honest gaps.** Several hours of build time were lost to:
  - the tool crash;
  - one warden kill;
  - three silent launch deaths.

## 6. Clean long-term solutions for development speed

New items first, then the earlier ones.

1. **Keep the `repo` tool's own sources out of the blast radius (new, highest impact today).**
   - **Problem:** one machine's edit to the build closure broke every build on every host.
   - **Fixes:**
     - a schema-level invariant test (limits defined once, with growth warnings, partly done today);
     - promotion only through a gate that first runs a self-check, a tiny real build with the new sealed tool;
     - automatic rollback to the last good sealed snapshot when the door fails.
2. **Atomic tool promotion with a consistent key space (new).** The sealed partition uses snapshot-relative keys, the door uses live-relative keys. One canonical key type should be shared by producer and consumer, and enforced by the type system or schema.
3. **Fixture budgets from code, never literals (new, recurring).** Most "test rot" today came from fixtures with hand-written copy, fuel and step numbers:
   - the actor crate (10 tests);
   - shard identity (4 tests);
   - post-turn-relay (4 tests);
   - the admission fixtures.

   Make the quote functions (`*_demand`, `admission_copy_bytes`) the only allowed source in tests, and lint for literals passed to grant constructors.
4. **Diagnosable errors by default (new).** The capture crash took hours partly because the message named no field. Schema validation errors must always carry the path and limit.
5. **Shareable unit cache keys** (from the 02:30 report). Still the largest compile-time win: 0 of 535 identical cross-lane compiles shared a key.
6. **Prebuilt wasm test fixtures and per-feature test crates.** `plugin-tests-16` alone needs about 110 minutes to compile one test. Split it, and build fixtures once per revision.
7. **Memory-aware launch accounting per agent.** Have the scheduler refuse an agent's second big run while one is queued, and report the queue position. Agents then plan instead of stacking runs that get killed.
8. **A reliable detach primitive.** `repo run --detach --log <path>` writes `EXIT=` itself, so agents never hand-roll `nohup`/`&` shells, which died silently three times today.
9. **Atomic replica writes** (still open): temp file plus rename, and generation-consistent snapshots, to stop torn reads such as the 111 vs 112 labels.
10. **Native interaction benchmark** (`repo bench plugin draw`): crossings, turns and work units per interaction, so latency regressions show in seconds without a browser.
