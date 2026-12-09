# Status and Velocity Report — Get Procedural 3D Working End to End

## Update 2026-12-08 ~11:25 CET

### Progress
- **Done since 02:25:**
  - Text catalog cleaned (DE translations; test 3/3).
  - Journeys wedge root causes fixed: bounded closure readmission (14 pass), process watchdog exits 124 after 10 min without progress (17 pass), cargo reduced-start admission so 9.6 GB compiles no longer starve (18 pass).
  - Host-capacity suite green (145 files).
  - Graph service boot fixed: no `access(2)` on protected roots (8 pass), and the service runs.
  - Composition-laws test sources repaired.
  - Plugin mass file loss (08:05) observed and self-healed (norm back at 40 342 files at 09:17).
- **Running now:**
  - Journeys r19 (`mount`) has been on its native-dependencies step for ~45 min.
  - `run-tests4` (procedural-3d-io etc.) is queued behind it.
- **Blocked:**
  - **Journeys r19 is parked by macOS consent again.** The clang children of `cargo install trunk` have sat at 0 % CPU for 33 min. `sample` shows them in `llvm::sys::fs::access` → `access`. `UserNotificationCenter` is up, so the Documents-folder dialog is still unanswered. Nothing an agent can do clears it; **the user must click Allow** once.
  - **comp-run16 failed (exit 2) before compiling.** `ui-styling-tokens:generate` refuses because the `♻️mit-bestand` lock lists 56 stdio artifact packages as non-members. This is fallout of the file loss. A Sonnet agent is fixing it (→ `📓️mit-bestand-lock.md`).

- **11:30 — consent resolved:** protected reads answer again, the parked clang children finished, journeys r19 is compiling `trunk` (capacity grew to 5 jobs). Consent-stall detection landed (see `📓️consent-stall-detection.md`).

- **12:00–14:40:**
  - **Journeys plugin catalog:** `repo journeys` now adopts `SEMIO_PLUGIN_CATALOG` (`📓️journeys-plugin-catalog.md`).
  - **lsof guard:** tolerates lsof warnings about unrelated NFS mounts (`📓️lsof-descriptor-guard.md`).
  - **Disk hit 100 %:**
    - The cause is oversized cache images (over the 32 GiB unmap limit) plus an orphaned 23 GB cargo lane.
    - Freeing it brought free space to 22–34 GiB.
    - Lane reaping, eviction before refusal and a lane cap were added (`📓️disk-pressure.md`, `📓️cargo-lane-reaping.md`).
  - **My mistake:** deleting old repo generations also removed the one `dispatch-native.json` names, which blocked installs and every `repo cargo`.
    - It was restored, and generation `301b34a8` is now active (`📓️cargo-tool-refusal.md`).
    - Rule: never delete generations referenced by `dispatch-native.json`, `dispatch.json`, `dispatch-pending.json` or `current.json`. Use a `repo` command for generation cleanup.
  - **Journeys r22:** built all native dependencies but failed on that cargo refusal. r23 and comp-run20 are now queued serially.

### Expected finish
- **Once Allow is clicked:**
  - journeys mount: ~30–60 min (trunk plus the wasm build);
  - the rest of the journey cases: ~1–2 h;
  - composition-laws and procedural-component build13: ~1 h each, serial because of the memory budget;
  - MCP re-verification of the 9 examples: ~30 min.
- **Realistic end to end:** ~4–5 h after consent is granted.
- **Without consent:** every native compile under `~/Documents` stalls, so no ETA.

### Problems faced and fixed (this window)
TCC `access` hang in the graph service (fixed in code); cargo starvation; watchdog gaps; readmission wedge; stale service memo after file loss (restart); stale DE texts.

### Anticipated
- The same TCC stall will hit any tool that probes access (clang, git, bun). A Sonnet agent is building consent-stall detection: a native child tree with no CPU progress plus a pending consent ends with a typed, retryable refusal instead of hanging forever (→ `📓️consent-stall-detection.md`).
- More lock or manifest drift from the 08:05 loss may surface.

### Resources
Memory is the binding limit:
- 16 GB host, swap 2.8 of 4 GB used, scheduler budget 13 108 MB.
- One cargo compile reserves 9.6 GB.
- That limits us to one heavy build at a time; everything else is queued.

CPU is idle right now only because of the consent stall. Two Sonnet agents are working on fixes that need no compiles, in parallel with the stalled build.

### Clean long-term solutions (new)
1. **Keep build caches and the checkout out of TCC-protected folders on macOS.** Relocate `.cache/b` and the cargo home to `~/Library/Caches/semio`, or place the worktree outside `~/Documents`.
2. **Give `repo` a stable, code-signed identity**, so consent is granted once instead of per new `g/<hash>/repo` binary.
3. **Probe consent first.** Every door runs a consent probe, and every native step has stall detection, so blocked consent surfaces in seconds rather than hours.
4. **Self-heal locks.** When membership drift has a known cause (replica restore), the lock is regenerated before a build is queued, not after it has waited in the queue.
5. **Guard against replica mass deletion.** The daemon refuses to apply deletions of more than N % of a tracked subtree in one batch.

## Update 2026-12-08 ~02:25 CET

**Lost time.** From 2026-12-07 13:10 to 2026-12-08 02:20, every lane was blocked by a capacity self-deadlock: build12's nested admissions waited on a budget its own outer grants held. Section 6 of `📓️graph-service-outages.md` has the details.

**Fixed.**
- I killed build12. Within seconds, journeys `mount` r12 and check-mcp5 were admitted and running.
- A Sonnet agent is implementing the framework fix: nested leases plus a deadlock refusal with exit 75, schema-first with tests.

**Next.**
- Rerun build12 on its own after journeys and check-mcp5 finish.
- Then the MCP end-to-end checks, comp-run4 and the rest, as in the 12-07 update.

**Estimate.** Unchanged: 2–4 h of active work once the gates pass.

**Recommendation 19.** A watchdog in the scheduler. It should flag any job that has had about 0 % CPU and no new log line for more than 15 minutes while holding a grant, and act on it automatically: cancel it and resubmit. Today a dead job blocks the whole host silently.

## Update 2026-12-07 ~13:20 CET

Host: 10 cores, 16 GiB, swap 2.0 of 3 GiB, about 8 GB available. One 9651 MB compile slot.

### Lanes

| Lane | State |
|---|---|
| Framework Rust check (`semio-framework-kernel`, `semio-framework`) | ✅ 0 errors (check-fw5). Only warnings, mostly unused imports and variables. |
| MCP plugin runtime and workspace check | 🟡 check-mcp5 running. The Sonnet MCP agent finished its turn; I own this lane now. |
| Procedural component build (build12) | 🟡 Still in the `generation-verify` dependency stage after a long run. |
| Rust composition-laws tests | 🔁 comp-run3 failed with "scheduler lost the job runner; resubmit". Resubmitted as comp-run4. The retry script now treats this error as retryable. |
| Journeys `mount` gate | 🔁 r11 spent 68 803 s (about 19 h) capturing the source snapshot overnight. It then hit "Import refused": the sidecar `ready` module imported a doctor storage probe that a peer had moved. The peer has since fixed it, so r12 is running. |
| MCP end-to-end (validate, export, 9 examples) | ⏳ Waits on build12 plus a gateway restart. |

### Estimate

- If the 3 gates hold, about 2–4 h of focused work. That covers a passing journeys `mount`, the remaining journeys cases, MCP re-verification, comp-run4 failures, the Rust twins and closing the ticket.
- The main risk is not the code. It is the tooling: snapshot capture, peer half-edits and the scheduler or warden killing jobs.

### New problems since the last report

18. **Very slow source-snapshot capture.** Capture took about 19 h over 3 rounds, copying 1 564 files across 183 759 tracked files, probably while the host was idle or asleep overnight. In that time a gate does no work.
19. **The scheduler lost its job runner** and needed a manual resubmit. It is now retried automatically in `🐚️cargo-until-settled.sh`.
20. **Peer half-edits reach the import gate.** The sidecar imported a module that had already moved; the gate refused it and the run ended with exit 1 instead of a retryable 75.

### Resources

- One heavy compile at a time, by the memory rule. The warden killed r10 when three heavy jobs overlapped.
- Light lanes, such as the scripts and checks, run alongside it.
- Agents are used only when there is code to fix. Right now every lane waits on a compile or a gate, so a new agent would only add memory pressure.

### Recommendations (new)

15. **Incremental snapshots.** Capture should diff against the last sealed snapshot using the replica daemon's change journal, instead of re-hashing the whole tree in rounds. It should also report progress and support cancellation, per CLAUDE.md.
16. **"Import refused, replica settled" should exit 75 (live-tree churn)**, because a peer can fix it within minutes. Then the retry wrappers absorb it.
17. **A `repo gate` command** that wraps promote, service restart, prioritize and retry on 75 or 76 or runner loss. It would replace the ad-hoc `🐚️*-until-settled.sh` scripts that every agent rewrites.
18. **Process grants keyed by format.** Gateways from an older format (for example the old MCP pid 65200) should be restarted automatically on promotion, so they don't keep stale grants.

## Update 2026-12-06 ~15:05 CET

Host: 10 cores, 16 GiB, swap 2.9 of 4 GiB, disk 37 GiB free. The scheduler has one 9651 MB compile slot; 3 of my jobs are queued behind a peer compile.

### Since the last report

| Lane | State |
|---|---|
| TypeScript, admission, work-class, backfill, light-first, build-library and capacity suites | ✅ green (TS). Rust twins still queued. |
| Rust composition tests | 🟡 comp-test7 compiled further. 15 new stale callers remain in `generation3d-app-laws-editor-modes` (`UpdateGenerationValues.field_index`, an 11-argument signature, `Fn(&str)` filters). A new Sonnet agent is fixing them (comp-test8). |
| Graph service (blocked every `repo run`, including journeys and the procedural build) | ✅ fixed (see problem 15). |
| Journeys `mount` | 🟡 rerunning (r3) after the graph service fix. |
| Procedural guest component | 🟡 build4 failed (`sealed-text-undeclared:pinAbsent`, a consequence of the broken graph service). Rerunning as build5. |
| Gateway `check-fw` / `check-mcp` | 🟡 queued. check-fw was refused by the registry handoff during the launcher outage. |
| MCP validate/export/9 examples, browser rows (geometry, edit→re-evaluate, undo/redo, export) | ⏳ waiting on the procedural build and journeys mount. |

### Expected finish
- **Graph service:** now healthy. Journeys mount should report within about 30 min.
- **Procedural build5:** about 1–2 h (planning plus one compile slot). Then the gateway restart and MCP re-verification: +30 min.
- **Composition tests:** 1–3 fix rounds of about 1 h each.
- **Remaining journeys cases and deeper browser rows:** +1–2 h after mount passes.
- **Realistic close:** 4–6 h, if no new peer breakage lands.

### New problems faced and fixed
15. **Every graph service start failed with "Closed captured runtime entry command required".**
    - Cause: today the bun stdin loader of the source closure grew to 35249 bytes. The closure policy allows 65536 (`maximumLoaderBytes`), but the owned-execution entry contract (`🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json`) still capped the loader argument at 32768. Every `repo run` therefore died at `build:implementation-source`.
    - Fix: aligned the entry `maximumLoaderBytes` and the `arguments.items.maxLength` to 65536.
    - Guard: added `🔏️closure/🧪️tests/🎟️loader-bound/{🟦️.ts,🐍️.py}`. It asserts that the entry admits the closure bound and that both loaders keep 25 % headroom.
    - Results: 3/3 pass, the language-agnostic check is ok, and the entry suite is 3/3.
16. **`FRAMEWORK_FAULT_NOTICE_LABELS` length mismatch (111 against 112).** A peer was midway through editing it. It is fixed now; the journeys deps no longer fail on it.
17. **Five-hour silent stalls.** build4 and comp-test7 printed "still working" for about 5 h while the graph service was crash-looping under launchd. Nothing surfaced the launchd failure to the waiting clients until timeout.

### Anticipated
- More stale composition test callers. The generation3d editor commands API is moving under peers.
- Peer contract edits that break the launcher or graph service again (three times this session: namespace policy schema, fault labels, loader bound).
- Swap pressure if a second compile is admitted beside a browser.

### Resource use
- **Not saturated, by design.** The host has one compile slot. Two parallel compiles would push swap past 4 GiB and trigger warden pauses, which is the "never exhaust host memory" rule.
- **Agents:** 1 Sonnet agent on the composition callers. I coordinate and fix the infrastructure blockers inline. More agents would only add queue entries for the same slot.
- **Fleet offload:** still unusable (action upload timeout). This is the biggest unused resource.

### Additional long-term recommendations
15. **Contract bounds as one source of truth.** Two schemas carried the same limit (loader bytes) with different values. Shared bounds belong in one schema, which the other `$ref`s, plus a cross-contract test like `🎟️loader-bound`. A drift audit should flag numerically duplicated policy constants.
16. **Graph service failures must fail fast to clients.** When the launchd service crash-loops on the same internal error N times, waiting `repo run`s should fail at once with that error and not spin for hours.
17. **Peer contract changes need a canary.** Before promoting a sealed snapshot, the replica should start the graph service once against it. A snapshot that cannot start the service should not be promoted; this would have caught all three host-wide outages.

---

## Earlier snapshot (02:40 CET)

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

## Update 2026-12-08 ~20:45 CET

- **Journeys r26 got past every dependency build for the first time.** 14 dependency tasks succeeded, including os-shell typegen and the native dependencies. The journeys step then refused 13 guest modules (`flow`, `flow-extension-brep`, `flow-extension-math`, `procedural`, and others). They are either incompatible (70–84 host-guest contract files changed since their build) or unstaged. The in-run "rebuild changed components only" step hit live-tree churn (75) and ran out of snapshot retries. Next: `repo run @semio-tech/framework-os-dev:activate-generation3d-react-prototype`, then rerun mount.
- **comp-run23 was killed (143) during the last crate compile**, after exactly one hour. Its timing matches the low-disk auto-reclaim `repo cache gc --reclaim=31675383808`, which started at 3.3 GiB free. Retried as comp-run24, chained with the activation.
- **`repo` ignores `timeout` SIGTERM.** A `timeout 170 repo test-rust …` ran for 91 minutes until it was killed by hand. The `repo` front end should forward SIGTERM to its owned child tree and exit.
- Velocity proposal 15. **Low-disk reclaim must not kill compiles that are making progress.** When gc needs space, it should first evict cold lanes and target directories, and only stop a live cargo run as a last resort, with a recorded reason (`reclaimed under disk pressure`) instead of a bare 143.

## Status 2026-12-09 ~12:45 CET (answer to the progress question)

### Progress
- **Journeys `mount`:** every dependency build now passes (r26). The remaining blocker is the guest modules: 13 of them were built against an older host-guest contract or never staged, so they need `activate-generation3d-react-prototype`.
- **Overnight (08 Dec 20:45 → 09 Dec 12:30):** the chain stalled.
  - comp-run24 was refused immediately: the repo binary was stale against the capacity policy again (`stale-binary-contract`).
  - The activation hit live-tree churn (75) four times. On the fifth try it was refused by the graph budget: it reaches 1347 projects against the default of 1000.
  - The `repo run` process then **hung at 0 % CPU for about 13 h instead of exiting**. Only the user's status question surfaced it. My watchers only covered free disk, not liveness.
- **Fixed today:**
  - Repo reinstalled (generation `7ce85f8e…`).
  - Added the budget row `activate-generation3d-react-prototype: 1450 owners, observedAtRefusal 1347` to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`, next to the sibling cad, bim and puzzle rows. The budget suite passes (15/15).
  - Killed the hung run.
  - Added a 45-minute log-staleness watchdog next to the disk watcher.
- **Running now (bga86flxr):** composition-laws tests (comp-run25), then the activation, then journeys mount r27.

### Expected finish
- Composition-laws results: about 1 h.
- The activation is the big unknown. It builds wasm for flow, brep, math and procedural: 2–4 h if it isn't refused again.
- Journeys mount: about 1 h after that.
- The remaining journey cases (examples, inspection), MCP verification (`artifact_validate`/`artifact_export`/9 examples), the pending Rust tests (lanes, retirement, `policy_admitted`, launcher embedded declarations) and ticket close: another 3–5 h.
- **Realistic end-to-end: late tonight (9 Dec), provided no new contract drift lands from peers.**

### Problems faced (cumulative) and fixes
- TCC consent stall.
- Stale lockfile.
- Missing catalog env.
- lsof NFS warning.
- Disk exhaustion, twice: the second time the auto-reclaim gc killed a nearly finished compile (143).
- **Five repo-binary staleness refusals**, all fixed by reinstalling. A peer schema edit invalidates the installed binary several times a day.
- My own mistake: deleting referenced repo generations, which broke `repo` until restored.
- Broken imports: `set_snapshot` and the `detach` path.
- Graph-budget refusal.
- `repo` not honouring SIGTERM or `timeout`, and not exiting after a refusal.

### Anticipated
- More contract drift while peers edit `🎭️actor/🎟️retained-turn` (70–84 contract files changed). This can invalidate guest modules again between activation and journeys.
- More budget refusals for `dev-generation3d-*` targets.
- Disk pressure as wasm targets grow: the rust image is already 60 GB.

### Resource use (honest)
- **No.** Overnight the host was effectively idle for about 13 h behind one hung process.
- Today the bottleneck is deliberate serialization. One heavy compile at a time (the memory rule), and the `repo cargo` gate needs at least 8 GiB free. Parallel compiles have twice ended in disk exhaustion.
- Agents don't help with the serialized compile path itself. They help with triage and code fixes, and I'll spawn them as failures appear.
- Fleet offload remains unavailable (upload timeout), so the 50+ machines don't absorb compiles.

### Long-term velocity (new items; items 1–15 above still stand)
16. **Liveness is part of every refusal path.** A refused `repo run` must exit with a coded status within seconds. Add an internal watchdog to `repo`: a process with no progress events and no live child for N minutes reports itself and exits 75.
17. **Make installed binaries self-healing against contract drift.** When the checkout's x-contract or schema digest differs from the binary, rebuild or reinstall automatically under a host lock, instead of refusing. Five manual reinstalls in two days is the single biggest recurring stall here. (Self-heal code exists from the self-heal agent but is not yet compiled.)
18. **Budget rows derived, not hand-written.** Graph budgets for every `activate-*`/`dev-*` app target should be generated from one measured family rule, e.g. "app activation = 1450", so a new app target doesn't fail hours into a run.
19. **Pre-build guest-contract check in journeys.** Journeys should run the activation as a declared `dependsOn`, instead of discovering stale guests at the end and trying a churn-sensitive in-run rebuild.
20. **Agent-side:** every long chain gets a stall watchdog and a disk watchdog by default. This should be a `repo` primitive (`repo run --stall-timeout=45m`), not a per-agent bash loop.

## Update 2026-12-09 ~20:15 CET

- **activate-g3d-6 failed after 2 h:** `storage.original-native-owner-allocation-disagrees-with-quote`, raised in the Nx tooling storage planning.
- **Root cause, self-inflicted:** the earlier native-cache reset moved `.cache/b/n/m/storage-events.jsonl` away. But `.cache/b/n/m/nx.json` still names allocation `c1b0421d…` (`repository:nx-store`, 512 MiB). So the owner check found `expectedAllocation` with no row.
- **Fix:** restored only the store's own `reserved` and `committed` rows into the journal. The namespace child rows stay retired, since they were the schema-drifted ones.
- **Rerun:** activate-g3d-7, then journeys mount r30, running now.
- **Velocity item 21:** the failure took 2 h of graph planning before reaching the 1-second storage check. Storage custody preflight (marker ↔ journal agreement) should run before graph planning. A store whose marker names a missing allocation should be self-repaired by `cache-reset-nx` or refused within seconds.
