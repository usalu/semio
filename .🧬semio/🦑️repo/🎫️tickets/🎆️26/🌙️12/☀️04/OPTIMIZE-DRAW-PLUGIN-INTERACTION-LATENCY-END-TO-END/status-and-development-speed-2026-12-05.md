# Status and Development Speed (2026-12-05 evening)

## 1. Progress: performance work

| # | Change | Scope | Code | Verified |
|---|---|---|---|---|
| 1 | Scene producers batch up to `SCENE_BATCH_UNITS` (4096) units per original effect instead of one (`advance_original_scene`) | draw scene, raster, placement, export writers | done | mounted 15/15; paint 4/5 targeted (1 open: 16-byte release) |
| 2 | Plugin host runs consecutive guest crossings per pump within a 6 ms frame budget, crossing count recorded in `JobTurn` so replay stays deterministic; dead cold-relay code deleted | kernel, **all plugins** | done | relay host run a5 compiling; actor/wgpu runs pending |
| 3 | Typed-operation acknowledgement stays in the Preparation family (no turn end per job step); draw gesture job feeds pages, validates and dispatches in one step (`DRAWING_GESTURE_CONTRACT`, 5 units) | plugin SDK, **all plugins**; draw | done | draw editor gesture 4/4, viewer 16/16, write 16/16 |
| 4 | 124 hot framework, 2d, value, job and draw-scene crates at wasm opt-level 3 in prototype and release | build, **all plugins** | done | profile tests 20/20 |
| 5 | Render dirty gate: no scene rebuild or GPU submit on idle frames; cached vello scene per revision; viewer record cache | canvas framework, **all canvas plugins** | done | gate tests 6/6, wasm32 check green |
| 6 | Incremental scene plan: style-only edits (color, opacity) rebuild nothing; only changed layers re-plan; pointer-down no longer waits after a style edit | draw | done | mounted 15/15 (with the shell-reap fix) |
| 7 | Stroke: single Nonzero pass instead of a 4-level union tree, then a direct exact outline (rings plus exact fallback); round ellipse 2.89M → 0.65M work units (4.4×), identical region | 2d framework (Rust + TS), draw | done | 2d Rust 7/7, TS stroke 45/45, TS paint 31/31; Rust paint stroke run in progress |
| 8 | Picking sums winding over all rings (holes from direct outlines) | draw | done | passes in run 9 |

## 2. Fundamental issues found and fixed on the way (unrelated to draw itself)

- `semio-plugin-instance-app` exceeded its source boundary and blocked every draw build. Split out `semio-plugin-instance-close-maintenance`.
- Build gate snapshotted the source **before** queueing, so 30–90 min waits compiled stale code. It now snapshots after admission.
- The door imported part of its capture graph lazily after the wait, and a concurrent edit made Bun link mismatched generations (SyntaxError for every `repo cargo`). Fixed by warming the capture graph before queueing.
- `repo cache gc` crashed when a state directory was missing (ENOENT) exactly when the disk was full. Fixed.
- Stale test fixtures across the plugin host (refusal and count component: snapshot trait drift, missing `ArtifactPersistedOperation`/`OpBinaryReceiving`, wrong macro paths), `semio-plugin-tests-16` (98 errors), and the dead actor publication test bridge (deleted).
- Proof-catalog contract duplicated as a literal: one shared constant now.
- Leaked mounted-scene shells (regression from incremental publication), fixed. Test helper `return_reads` closed the store read incorrectly (pre-existing), fixed.
- Watchdog test compared ms with µs.

## 3. Expected finish

Remaining is verification only:
- relay host (a5), then the actor and wgpu runs;
- the 16-byte release root cause in one paint fixture;
- Rust paint stroke run 3;
- a final full scene and draw rerun;
- the instance-app warnings check;
- `plugin-tests-16` (including the typed-operation batching test).

With the current queue (one big Rust test run ≈ 1–2 h), expect **4–8 hours** to all-green, then ticket close. An end-to-end browser latency measurement needs a full draw component build (≈ 20–40 min warm, longer cold) plus a Playwright probe. That is the last step.

## 4. Anticipated risks

- Relay host tests may surface further fixture drift in the host test crates.
- The 16-byte release may turn out to be a real funding bug in a diagnostic path (refused `Arc<String>` birth).
- Memory pressure (16 GB machine; the fleet readiness build holds ≈ 5 GB) and disk at about 20 GiB below the soft watermark slow every run.
- Concurrent edits by other machines keep landing in shared crates (e.g. the packed-manifest work in the snapshot module).

## 5. Resource use (honest)

- Agents: 4 active (scene green, relay verification, direct outline, cache gc), and up to 7 implementation agents earlier.
- CPU is **not** the limit (load 3–8 on a multi-core machine). **Memory and the build gate are.** Every Rust test run needs 1.0–1.6 GB reserved and the guard runs at "critical" for long stretches, so throughput is about 2 concurrent compiles.
- Running more builds in parallel made things worse (warden suspensions, thrashing). I deliberately serialized to the three most important runs and kept other agents on non-compile work (code reading, TS ports, design).
- Mistakes on my side that cost time:
  - Wrapping `repo cache gc` in `timeout` (SIGTERM looked like an external cancel).
  - Killing runs by command-line pattern, which hit an agent's fresh run once.
  - Several stale-snapshot reruns before the late-snapshot fix.

## 6. Clean long-term solutions for development speed

Ordered by expected impact.

1. **Fleet-first compilation for agents.** Today 85–95% of units compile locally ("36 fetched, 11 offloaded, 243 compiled here"). Make remote execution and the unit cache the default path, with local compile as fallback, and seed the fleet cache from the archivist commits so that a warm unit exists for every crate at HEAD.
2. **Memory-aware single build daemon per host.** Replace "each agent runs `repo cargo`" with one long-lived build service that merges overlapping requests (same crates, same snapshot) into one cargo invocation. Many of today's runs rebuilt the same 600–1000 dependency crates concurrently.
3. **Test-only incremental targets.** Most runs here only needed one test module (`-p crate --lib gesture_jobs`) but rebuilt the full dev-dependency closure. Split huge test crates (`semio-plugin-tests-16`, host laws) into per-feature test crates with minimal dev-dependency closures, and add `repo test-rust <path::to::test>` that resolves the smallest crate and filter.
4. **Fixture drift detection in CI of every machine.** Test fixtures (refusal/count components, tests-16, actor publication bridge) silently rotted for weeks because they are not compiled by the default targets. Add a nightly fleet job "compile all test targets" (`cargo check --tests --workspace` per workspace) that opens tickets on breakage, so agents never inherit 300+ unrelated errors.
5. **Single source of truth for contracts.** Proof catalogs and factories duplicated the same `ToolExecutionContract` literal. Generate catalog rows from the factory (schema-first) so they cannot drift.
6. **Atomic replica writes and generation-consistent tool loading.** The SyntaxError and the stale lazy import came from loading build-tool modules while another machine rewrote them. Make the replica daemon write via temp-plus-rename, and have the door load its whole module graph from one snapshot generation (now partly done).
7. **Disk and memory hygiene as a daemon, not an afterthought.**
   - `repo cache gc` must never crash on missing state (fixed) and should run automatically before the hard watermark.
   - Ticket `🗑️generated` folders (3.4 GB in one ticket) should be size-capped and cleaned when a ticket closes.
8. **Fast native performance harness for plugins.** Measure draw interactions (color change, rectangle draw) in a native host test that counts crossings, scheduler turns and work units per interaction. That gives regression numbers in seconds instead of a 40-minute wasm build plus a browser probe. The per-change tests added in this ticket (turn counts, work budgets) are a first step; a single `repo bench plugin draw` scenario would make latency a tracked SLO.
9. **Agent conventions.**
   - Never wrap `repo` in `timeout`.
   - Always detach with nohup.
   - Use a dedicated log name per run.
   - Never pattern-kill other runs; cancel by scheduler ticket (`repo scheduler cancel`).
   - Add these to `AGENTS.md` (owner-maintained; not edited by this ticket).
