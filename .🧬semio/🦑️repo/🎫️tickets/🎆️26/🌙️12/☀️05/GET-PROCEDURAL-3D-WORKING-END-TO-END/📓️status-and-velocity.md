# Status and Velocity Report — Get Procedural 3D Working End to End

Snapshot: 2026-12-06 ~02:40 CET. Host: 10 cores, 16 GiB, load 8–14, swap 4.1 of 5.1 GiB, 5 rustc processes.

## Progress by lane

| Lane | State | Evidence |
|---|---|---|
| TypeScript (typecheck, plugin and package suites, 45 generation3d test files) | ✅ green | `📓️ts-status.md` |
| Native `repo` install (repo-mcp `build.rs`, source boundaries, capacity-ledger, `attach` arity, `repo dev` routing) | ✅ installed, `repo dev --help` and the semio MCP gateway initialize | `📓️native-repo-install.md` |
| `repo journeys` native-owner route | 🟡 implemented and installed; first real run is queued in the scheduler and has not reached activation yet | `🗑️generated/journeys.log` |
| Rust composition tests (`semio-s-composition-laws`, generation3d tests) | 🟡 14 stale-API callers fixed; rerun queued (position 2) | `📓️rust-status.md` |
| Procedural guest component (build3) | 🟡 still planning (graph read), ~4 h wall-clock, almost all of it queueing or graph reading | `🗑️generated/proc-component-build3.1.txt` |
| MCP gateway (`check-all`, DispatchAction redispatch, replay test) | 🟡 check queued (position 1); redispatch not written yet | `📓️mcp-guest-failures.md` |
| Browser journeys (mount, examples, inspection, plus geometry, edit and re-evaluate, undo/redo, export rows) | ⏳ blocked on the journeys run and the dev server | `📓️browser-journeys-status.md` |
| Capacity gate head-of-line, dead asks, idle grants, stray grant files | ✅ TS green; Rust twin and native parity queued as one batched cargo run | `📓️capacity-head-of-line.md` |
| Scheduler work class (scripts are not compiles; cargo reservations scale with the package closure) | ✅ new tests 5/5 against a Python oracle; existing-suite regression run in progress | `📓️scheduler-script-class.md` |

## Expected finish

The machine does not compute much. Every compile reserves 9651 of 14336 MB, so there is exactly one compile slot. Roughly 5 compile jobs are queued at 15–60 min each, after 10–15 min of graph reading each, so I expect:

| Milestone | Expected time |
|---|---|
| Gateway check and composition test results | +1–2 h |
| Procedural component built, gateway restarted, MCP validate/export/9 examples re-verified | +2–3 h |
| Browser journeys (all cases plus the deeper rows), then ticket close | +3–5 h |

Each fix round-trip, if more failures surface, costs another queue cycle (~1 h).

## Problems faced and fixed

1. **Repo MCP down / launcher-only `repo`.** Unblocked the native install with:
   - the `test-rust` MCP tool exposure,
   - `unitLimits` rows (repo-mcp tests, repo-cli, cache-store and five library crates),
   - the missing capacity-ledger types,
   - the `attach` arity and the `scheduled_session` export.
2. **Native `repo dev` "Unknown command".** Fixed by routing the root registry commands to the workspace script, guarded by neutral fixture vectors.
3. **Journeys "Original native caller capabilities required".** Added a `journeys` target and the native `repo journeys` route (`journeys-native-owner` vector).
4. **Procedural component graph budget (1097 > 1000).** Added a budget row.
5. **MCP guest failures.** The root causes were a stale gateway binary, a stale guest component, and the wrong validate budget. Fixed:
   - headless codec budget classes,
   - extension routing,
   - geometry export ports generated from `EXPORT_FORMATS`.
6. **Capacity head-of-line blocking.** Added EASY backfill (TS and Rust).
7. **Starvation stalls:**
   - Killed two orphaned `run-many` grants that each held a 3.9–5.5 GiB reservation for hours at about 0 CPU.
   - Deleted five asks from dead pids, two of them `alone`.
   - The capacity agent added dead-ask GC, idle hysteresis and a stray grant file sweep.
8. **Scheduler misclassification.** Script-only `repo run` targets reserved the full 9651 MB compile slot. They now book `phase:script`, and cargo books by closure size (`🏷️work-class`).
9. **Queue hygiene.** Dequeued six duplicate or non-critical compile jobs, so the goal-critical ones moved from position 8 to position 2.
10. **Stale composition test callers.** Fixed 14 sites: flow-eval resolve/release, the add/remove/set widget commands, `host_snapshot`, the sequence runtime, and others.
11. **Dev server crash.** A schema change on disk caused "broker schema differs". Restarted the server.

## Anticipated risks

- **Composition tests and gateway check-all:** will likely surface further stale callers. Each one needs another queue round-trip.
- **Procedural component:** the fleet store has no manifest, so the full local build will also queue for the single slot.
- **Headless `geometry:out`:** still needs the DispatchAction redispatch in the gateway before MCP export of OBJ works.
- **Journeys:** run on the old 9651 MB booking. The new work-class only helps runs submitted after it lands.
- **Swap:** at 4.1 GiB and growing. The warden will pause admissions if pressure rises.

## Are resources saturated?

No. The machine is not compute-bound; it is serialization-bound:
- **Compile slot:** one compile slot because of a flat 9651 MB reservation, while the observed peaks of small checks are 0.2–1.2 GB.
- **Planning:** every `repo run` spends 10–15 min reading the project graph slice before it queues or compiles. During that time it holds nothing useful.
- **CPU:** load averages 8–14 on 10 cores, but much of it is graph scanning and hashing, not rustc.
- **Fleet offload:** failed ("Action upload timed out"), so no remote capacity is used.
- **Agents:** five Sonnet lanes are active, but they mostly wait on the same single queue. Adding agents would only add queue entries.

## Clean long-term solutions for development velocity

1. **Right-sized reservations.** Done for scripts and closure buckets. Next, learn per-crate and per-target peaks (`phase:cargo:<closure-hash>`) and admit 3–4 small compiles in parallel instead of 1.
2. **Resident graph service.** Keep the project graph warm in a daemon with incremental file-event updates (the replica already knows every change), so `repo run` plans in seconds instead of 10–15 min. Targets without `dependsOn` should skip the full slice read entirely.
3. **Liveness-based reclamation in the scheduler and capacity gate:**
   - Reclaim a ticket or grant when its holder is orphaned (ppid 1), shows sustained low CPU and low memory against its reservation, or its pid or start time is dead.
   - Release the scheduler slot during non-compile phases (planning, linking waits, test execution).
4. **Fair queueing with aging.** Batch and agent runs should not be starved by interactive or fleet arrivals. Agents should get one queue position per lane, with automatic deduplication of identical or subsumed cargo invocations (a `check` of crate A is subsumed by `test` of A).
5. **Working fleet offload.** Fix the action upload timeout (content-addressed chunked upload, resumable) so the 50+ machines absorb compiles. Today every agent compiles on its own host.
6. **Shared compiled-artifact cache.** The fleet store missed the procedural component manifest. Publish component and wasm artifacts per source hash on every successful build so that most agents only download.
7. **Fast inner loop for Rust tests.** Let `repo test-rust <crate>::<test>` (now exposed via MCP) build only the needed test binary and reuse the warm target directory, without a full workspace snapshot.
8. **Source-boundary and budget checks in `repo limits`.** Agents hit `unitLimits` and graph-budget refusals only at build time, after an hour of queueing. A fast pre-flight check would catch them in seconds.
9. **API-drift detection.** The 14 stale callers came from API changes that never ran the dependent composition tests. Add a cheap `cargo check --tests` of the reverse-dependency closure to the edit-health gate, so drift is caught at edit time and not at the next agent's test run.
10. **Observable queue.** Show a `repo queue` (or MCP resource) listing jobs with owner, age, phase, CPU and memory. Agents currently cannot tell whether they are blocked by a stall, a duplicate, or real work without reading the scheduler internals.
11. **Pre-queue validation of cargo invocations.** A `repo cargo -- check -p A -p B` whose packages span two Cargo workspaces (`Cargo.toml` and `🧰️framework/Cargo.toml`) waited more than 2 h in the scheduler, then failed instantly. `repo cargo` should resolve the package selection against the workspaces before queueing, and either reject the selection or split it into one run per workspace automatically.
12. **Fleet ready-stage warm-up must not hold the compile slot while planning.** The `ready` sidecar's `run-many` held the single scheduler slot for about 2 h at about 10 % CPU without starting rustc. It skipped the queue because of its ready-stage claim. A job should be admitted to the compile slot only when it actually reaches the compile phase.
13. **Generated inputs as declared dependencies, not runtime refusals.** The procedural component build (about 9 h of queueing and planning) failed because `🗣️dsl/✨️derive/🗂️schema-document-index` was missing from its snapshot ("run repo run @semio-tech/dsl-derive-rs:generate-schema-index"). The stdio composition owner preparation also failed on a stale `🌎️hub/🤖️generated/🧩️composition/🦀️.rs` ("run composition prepare"). Generators such as `generate-schema-index` and `stdio-preparation:prepare` should be `dependsOn` edges of every target whose build reads their output, so the graph regenerates them instead of failing hours in.
14. **The launcher must never brick on contract drift.** A peer edit to the workspace namespace policy schema made the native binary hand every command to a stale seed launcher, so every agent on the host lost `repo`, including `repo run repo-mcp:install`. The fix (a `Namespace::Drifted` route, written and not yet built) plus a self-describing refusal message naming the seed installer are in `📓️native-repo-handoff.md`.
