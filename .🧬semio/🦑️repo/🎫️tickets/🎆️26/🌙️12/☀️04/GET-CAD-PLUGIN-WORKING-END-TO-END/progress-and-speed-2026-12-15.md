# 📊 Progress and Speed Report: 2026-12-15 14:25

This follows [progress-and-speed-2026-12-14.md](progress-and-speed-2026-12-14.md). The running log is in [session-2026-12-14.md](session-2026-12-14.md).

## Where We Are

| Gate | State |
|---|---|
| Hub acceptance dependencies (21 tasks, release fonts included) | ✅ pass (several runs) |
| Project graph read | ✅ converges now (was livelocked) |
| Hub release cargo build | ✅ pass (about 4.7 h cold, the same again today) |
| CAD component native build (1105 units) | ✅ pass (2350 s, 0 failures, yesterday's run) |
| Post-build step → local Hub start → authenticated CAD scenario | ⏳ not reached yet with all fixes in; the previous run hung here |
| `CAD_ROOT_E2E_COMPLETED_V1` marker | ⏳ pending |
| Browser acceptance (en+de, undo) | ⏳ deferred: one heavy run at a time on this 16 GB host |
| CAD extension suites, dev and in-source tests | ⏳ pending |

**Live run:** PID 94815, 6 h 15 min in, 2748 compiler artifacts. It is past the Hub build and is building framework packages ahead of the CAD component.

## Expected Finish

- **Hub acceptance:** about 1–1.5 h from now, if nothing new breaks. That is the component build (about 40 min), the post-build stage (now has progress output and deadlines) and the scenario (minutes).
- **Browser acceptance and remaining suites:** about 2–3 h after that.
- **Overall:** roughly 4 h total under the happy path. Every new failure so far has cost one cold run (2–7 h), because each one surfaces only after the long build.

## Problems Faced and Fixed (Since the Last Report)

Each fix is schema-first with JSON cases and an oracle. The ticket file named in each row has the details.

| # | Problem | Fix | Promoted |
|---|---|---|---|
| 1 | The component provenance pass refused: "Retained compiler closure exceeds finite file count". It counted roster rows (directories and absent paths), not retained files. | It counts distinct retained file digests. The refusal is bilingual and names the count against the limit. ([retained-closure-limit.md](retained-closure-limit.md)) | ✅ |
| 2 | The graph slice read livelocked: 474 handovers, restarting from 0 checkpoints. The recycle threshold was floored at a 1638 MB host share above smaller grants, so workers died before flushing. | The threshold is capped at 70 % of the admitted grant. ([graph-read-livelock.md](graph-read-livelock.md)) | ✅ |
| 3 | The fleet unit uploader pinned 24.9 GiB of CAS (cap 15.25) because it retried 401s from the retired identity forever. Disk fell below the hard reserve, 166 futile warden reclaims each reserved about 1 GB, and memory was starved. | A denied verdict ends the spool and releases the pin. Pins are bounded by the cap. The warden backs off at every level. I freed 13.9 GiB. ([unit-spool-leak.md](unit-spool-leak.md)) | ✅ |
| 4 | ELANEGROWTH: the rust image was filled by undeclared derived dirs, and gc only offered to retire the whole image. | New ledger areas (published-products, component-runs, component-builds). Admission reclaims them before it refuses. ([lane-growth-eviction.md](lane-growth-eviction.md)) | ✅ |
| 5 | ELANEGROWTH again: a superseded component build (5.4 GB) was protected by the 7-day age rule. | A `set.json` marker; the newest build per component set wins, and superseded builds are removed immediately. | ⏳ after this run |
| 6 | A false `ancestorHolds` refusal: a nested graph-plan was refused although 12.6 GB was possible. A shortage from unmanaged memory was treated as a self-deadlock. | The deadlock rule is purely structural (least need > possible). | ✅ |
| 7 | A silent 55 min hang after the component build: an idle await, no inspector. | The operation gate: nested operations run under the parent slot and never queue, and a queued one reports progress and refuses after 30 min. `withStageWaitV1` puts progress, cancellation and a 6 h refusal on the 5 post-build awaits. The root cause is not proven; the next stall will name its stage. ([post-native-build-hang.md](post-native-build-hang.md)) | ✅ |
| 8 | Operational: a 2.5 GB git fsmonitor; a graph service killed with a cancelled run; manual cleanup of stale rust-image dirs (about 8 GB). | Handled operationally. Items 3–5 remove the recurring cause. | n/a |

## What I Anticipate

- **The post-build stage:** if the hang recurs, the new stage-wait lines name it. Then it is a targeted fix plus one more cold run.
- **The scenario itself** (local Hub start, sign-in, catalog, WebSocket frames, reload): this is first-time execution under release. Expect at least one functional failure, but these are cheap to iterate because the build outputs are now cached.
- **Rust image pressure:** 12 GiB free against an 11.5 GiB lane need, with one 5.5 GB component build present. Fix 5 must be promoted before the next run.
- **Pre-existing failures I saw but did not own:**
  - the ancestor and pins legacy fixture;
  - `a delegated reclaim refusal is structured`;
  - missing exports `guardedCacheUnlinkV1` and `nativeImageConsumersV1`;
  - `repair-rounds` `createPartialSegmentWriterV1`.

  These are someone else's in-flight edits.

## Am I Using All Resources?

Partly, and the limit is structural, not effort.

- **Memory (16 GB) is the binding constraint.** Single crates need 2–5.6 GB of rustc RSS, and the host floor is 3.3 GB. So one heavy run at a time is the maximum; running two serialised them and was slower (measured yesterday). The CPU (10 cores) idles at load 2–3 while crates wait for memory.
- **The fleet (9 workers) is unusable:** this machine's identity `g1-m16` is retired on the group server (401). I left that unretirement to the user.
- **Agents:** fixes went to Sonnet agents in parallel with the running build (7 so far today). The main session only coordinates, promotes between runs, and does the operational cleanup.
- **The single serial pipeline is the cost driver:** each failure costs one cold run.

## Clean Long-Term Speed Solutions

1. **Fail fast before the long build (highest leverage).** Each acceptance should start with a cheap preflight: disk and lane headroom for every lane it will need, graph and service health, required artifacts (fonts), capacity feasibility. Today 4 of 6 failures (fonts, ELANEGROWTH twice, capacity) could have been predicted in under a minute, yet each surfaced after 2–7 h.
2. **A working remote build cache and fleet.**
   - The 4.7 h Hub release build is identical across machines and runs. It should be a cache hit.
   - Fix the identity and retirement lifecycle so retired machines re-enrol automatically, with credentials scoped and renewed.
   - Make single-flight reachable.
   - This turns hours into minutes.
3. **Split the Hub release build by need.** The CAD acceptance compiles the whole Hub workspace: GIS, IFC 4x3, every stdio plugin, about 2000 crates, some needing 4–5.6 GB of RSS. A test-scoped feature set or binary (only the CAD composition) would cut build time and peak memory several-fold.
4. **Reduce peak rustc memory.** Huge generated member crates (IFC 4x3, stdio members) should be split into smaller crates. Set `codegen-units` and `debuginfo=0` for test profiles. A shared `target` for host-independent units.
5. **Durable stage telemetry everywhere.** Every await above a few seconds should go through `withStageWaitV1`-style progress and deadlines, so a hang never needs forensics. Bun should start acceptance scripts with an inspector socket available on demand.
6. **Self-managing caches.** Every directory in every image should be declared in the ledger with age, budget and a supersede rule (done for three areas today). Admission reclaims before it refuses. The warden backs off futile work. A CI law should fail when undeclared bytes are found in an image.
7. **Treat resource refusals as plans, not errors.** Lane growth, capacity and graph read should first try the automatic remedy: reclaim, wait for reclaimable memory, shrink jobs. Refuse only when the remedy is impossible.
8. **Promotion safety.** Promotion restarts graph services, and killing a run killed the service it owned. The service should be detached from the run that started it, so promotions and cancellations never cascade into unrelated runs.
9. **Hardware:** a 32–64 GB build host, or the fleet, removes the one-heavy-job ceiling. CPU is idle about 70 % of the time today.
10. **Incremental acceptance iteration.** After a successful build, re-running only the scenario against the cached artifacts should take minutes. Today any change to promoted tooling invalidates the graph and forces a 30–60 min graph read plus revalidation.
