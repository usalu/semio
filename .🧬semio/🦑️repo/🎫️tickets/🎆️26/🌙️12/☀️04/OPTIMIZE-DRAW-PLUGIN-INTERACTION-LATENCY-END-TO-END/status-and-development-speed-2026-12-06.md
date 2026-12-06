# Status and Development Speed (2026-12-06, about 02:30)

Supersedes `status-and-development-speed-2026-12-05.md` (kept for history).

## 1. Progress since the last report

| Area | State |
|---|---|
| Scene batching, incremental plan, mounted publication | **Green**: scene, mounted 15/15, paint 42/42 (`scene-crates-green.md`) |
| Direct exact stroke outline (Rust + TS) | **Green**: 2d 7/7, paint stroke 7/7 (24 cases, exact region), TS 45/45 + 31/31. Ellipse 2.89M → 0.65M work units (4.4×) |
| Draw editor / viewer / export | **Green**: gesture 4/4, viewer 16/16, write 16/16 |
| Render dirty gate | **Green**: gate tests 6/6, wasm32 check |
| Guest build profile | **Green**: profile tests 20/20 |
| Crate split (`semio-plugin-instance-app`) | **Green**: check EXIT 0; warnings 95→29 and 25→4 |
| Cache gc fixes (ENOENT, existing-only open, kick accounting) | Tests 3/3 pass; typecheck still running |
| Relay crossing batching (kernel, all plugins) | Fixtures repaired; host run a7 compiling; actor and wgpu still to run |
| `plugin-tests-16` (typed-operation batching test) | Borrow fix applied; run 7 compiling |
| End-to-end browser latency | Agent building the draw dev server from the current tree; probes prepared |

## 2. Problems hit since the last report, and fixes

- **Trace job** funded its mask birth with a hand-rolled guard instead of `arc_ready`, so a refused birth freed 16 unfunded bytes. Old bug, fixed (`S/🔍️trace/🦀️.rs:86`).
- **Mounted publication leaked superseded shells**, a regression of the incremental plan. Fixed: the shell is reaped at publication.
- **Picking with hollow rings** (holes from direct outlines) counted a hit inside the hole. Fixed by summing winding over all rings.
- **Host test fixtures had rotted**: snapshot trait arity, missing `ArtifactPersistedOperation`/`OpBinaryReceiving`, and macro paths under `store::` instead of the kernel root. All fixed.
- **Wasm test fixture builds used `debuginfo=2`** (about 3.7 GB per compile) and the memory guard killed them. `wasm_component_in` now builds with `profile.dev.debug=0`.
- **`plugin-tests-16`**: the `stamp_interaction_ui!` macro borrowed the app through `DerefMut` six times. It now derefs once.
- **Leaked disk images** from gc reproductions (32 attached) blocked all builds; 10 detached. Disk at the hard watermark: gc ran to completion (23 → 24 GiB); the kick accounting is fixed.
- **Torn snapshots** while other machines edit the build tool (4 incidents) caused stale SyntaxErrors and unresolved imports. Reruns plus the earlier late-snapshot and warm-capture fixes cover them.
- **My mistakes**:
  - a `timeout` wrapper on gc;
  - pattern kills of other runs;
  - killing an agent's fresh run because macOS `ps` lacks `etimes`.

  All are now recorded in memory as agent rules.

## 3. Expected finish

Remaining work is verification and measurement only:
- relay host a7, then actor and wgpu (1–3 h each under current memory pressure);
- `plugin-tests-16` run 7;
- the gc typecheck;
- the end-to-end probe run (dev server build ≈ 30–60 min, probes ≈ 15 min).

**Estimate: 4–6 hours** to the end-to-end numbers and ticket close, provided no new fixture rot appears.

## 4. Anticipated risks

- More host test fixtures may still fail to compile against current APIs.
- The end-to-end probes may hit UI drift (selectors) or show an unexpected hotspot, for example relay scheduling on the browser path.
- Disk sits about 1 GiB below the soft watermark and memory guard pressure stays high (16 GB host plus the fleet readiness build at ≈ 5 GB).

## 5. Resource use

- **Agents active**: relay verification, end-to-end measurement, gc typecheck (finishing), plus 2 linked sessions (build merging; test-drift watch, done).
- **CPU is not the bottleneck** (load 4–8). **Memory and build admission are.** One big Rust test run reserves 1.4–3.7 GB, and the memory guard keeps about 2 runs going. I deliberately serialize the big runs and keep agents on non-compile work. More parallel builds measurably made things worse (suspensions, OOM kills).

## 6. Clean long-term solutions for development speed

Status of the items from the 12-05 report, plus new findings:

1. **Shareable unit cache keys (new, highest impact).** The build-merge session measured that identical compiles on different lanes **never** share a cache key (0 of 535 pairs). The keys contain the `RUSTC_WRAPPER` path and lane, workspace and snapshot roots. Canonicalize the remap and recorded name in the rustc wrapper so that units are shared across lanes, agents and machines. This is what makes the fleet cache pay off (fleet hits were only about 15% today). Proposed as its own session by the build-merge session.
2. **Merge overlapping builds per host**: done in session [Merge Overlapping Repo Cargo Builds Per Host]. Scheduler merge groups and `repo test-rust` (run a single test) are implemented and tested, and merging works in a real run. Measurement is still running.
3. **Test-target drift watch**: done in session [Detect Test-Target Drift Across Workspaces]. A `compile-health` fleet sidecar opens a ticket per broken test crate. Blocked by `repo cargo` failing inside a source snapshot; proposed card "Make Repo Cargo Run Inside a Source Snapshot".
4. **Prebuilt wasm test fixtures (new).** Host law tests compile their fixture components with `cargo build` inside the test, serialized behind one global mutex. Build fixtures once per revision as cached artifacts (or as a separate `repo` target the tests depend on), and keep debug info off (done).
5. **Atomic replica writes (still open).** Four torn-snapshot failures in one day. The replica daemon should write via temp-plus-rename, and the snapshot should only include files whose write completed.
6. **Disk and image hygiene daemon.** Detach leaked images automatically, and run gc before the hard watermark (gc fixes done today). Cap ticket `🗑️generated` folders.
7. **Native interaction benchmark.** A `repo bench plugin draw` scenario that counts crossings, turns and work units per interaction, so latency regressions show in seconds without a browser.
8. **Agent rules** (for the AGENTS.md owner):
   - no `timeout` around `repo`;
   - detach builds;
   - cancel only by scheduler ticket or own PID;
   - one big Rust run per agent at a time.
