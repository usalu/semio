# 📍 Status 2026-12-15 14:45

## Progress toward "puzzle plugin end to end"

| Stage | State |
|---|---|
| Browser core `@semio-tech/puzzle-plugin:wasm` | ✅ built end to end for the first time (run 15, 101 min compile + wasm-bindgen) |
| 2D activation `activate-puzzle2d-react-prototype` | ⏳ run 3 stuck 60+ min in graph planning (run 1 killed by warden, run 2 false success) |
| 3D / 5D activation | ⬜ after 2D |
| Serve on 6012–6014, six time-travel lifecycles (2D/3D/5D × en/de) | ⬜ |
| 2D engine tests | 108/111 lib, unit-2 27/27; open: delete-edged-handle (close frame) |
| 3D engine tests | emission passes turns 0–66 (was 0–65); open: turn 67 publication heap gap, nakagin stall |
| 5D engine tests | host-admission 67/68; v1-unit 94/122 (27 now "semantic closure not started") |
| Fleet rejoin of g1-m04 | ⬜ deferred until the proof; still retired on the store |

## Fixed today

| Problem | Root cause | Fix | Verified |
|---|---|---|---|
| wasm-bindgen "broker silent for 180s" after a 95 min compile (twice) | broker passed `AbortSignal.any(...)` instead of `control.signal`; lease layer threw; error swallowed, socket left silent | `acquirePostLinkLeaseV1`, heartbeat while waiting, failed lease closes socket (`abrk21-broker-silent.md`) | 11/11 tests, real build green |
| Every wasm build recompiles all 1331 units | `CARGO_TARGET_DIR` was a fresh `mkdtemp` deleted after each run | persistent keyed target dir, per-run package capture (`areuse22-wasm-reuse.md`) | 3/3 tests; reuse proven on next build |
| Warden kills in-grant jobs (496 of 3397 MB) | stale swap occupancy + PSI from unrelated compiles read as danger; victim order could end in-grant scripts | `memoryAmpleAvailableBasisPoints`, over-grant/ungranted victims first (`awdn23-warden-pressure.md`) | Python oracle ✅; TS tests starved of capacity |
| `SEMIO_REPO_SEAL=promote repo run …` exits 0 without running | promote path only dispatched test commands | `sealedPromoteDispatchV1`, background refresh flag (`aseal24-promote-noop.md`) | tests starved of capacity |
| Constant 2520 B unposted heap in 2D/3D/5D | formatted error string built on every `.ok()` probe in `original_mutation_factory` | static `ValueError::literal` | 3D turns 0–66 green |
| 5D "original receiving frame requires its original recovery loan" | `owner_close_demands` refused instead of returning the pending demand | returns pending demand | refusal gone |
| Flow-host-session source boundary breach | crate over 256 KiB | split into preview-status + receiving crates (`asplit20-flow-session-split.md`) | check host + wasm32 |
| Runtime tmpfs full → "disk full" | plan/seal caches unbounded | runtime cache retention (`art18-runtime-cache.md`) | 4 tests |
| Stale waiters | 5 orphan `until` loops of finished agents | stopped | — |

## In flight

- `aclose25` — close-before-recovery protocol (5D 27 failures + 2D delete), rerun 2D/5D emission.
- `apub26` — 3D publication turn-67 heap gap (~1 MB unposted in `addBrushObject` Publishing).
- `anak27` — nakagin stall: witness counted only checkpoint moves; now counts funded work (code + fixture test written, queued).

## Expected finish

Honest estimate, assuming no new defect class: engine fixes 2–4 h (each cargo test cycle is 20–60 min on this host and they serialize on one target dir), activations + serve + six lifecycles 2–3 h after that, fleet rejoin ~1 h plus the human undo on g1-server. Realistic: late tonight to tomorrow morning. Each step so far has uncovered a new infrastructure defect, so this is a lower bound.

## Resource use

12 cores, 15.8 GB RAM, load 11–18: CPU is saturated. Memory is the binding constraint: one wasm/test compile needs 4–5 GB, graph planning holds 5 GB, so at most two heavy jobs fit. Three Sonnet agents run fixes in parallel; their cargo runs queue on the shared target lock. More agents would only lengthen the queue and invite warden kills. Small TS test runs are currently starved by FIFO head-of-line blocking behind 4.5–5 GB requests.

## Anticipated problems

- The 2D activation's graph planning (60+ min, 5 GB) may be the next infrastructure defect.
- 3D/5D activation will rebuild the browser core once more (persistent target only helps from the second run).
- Fleet rejoin: 211 files outside the module still differ from the fleet digest; needs a human `repo replica retire g1-m04 --undo` on g1-server.

## Clean long-term speedups (recommendations)

1. **Fleet-shared compile cache that actually shares.** "483 not shared" on every unit: make wasm/prototype units content-addressed and restorable from the fleet store so no machine compiles what another already compiled.
2. **Persistent per-profile target dirs everywhere** (today's fix only for wasm-build) and never `mkdtemp` a cargo target.
3. **Capacity gate without head-of-line blocking:** small (≤512 MB) jobs backfill while a large request waits; graph planning yields its reservation when idle ("quiet"/"idle" grants already detected but still charged).
4. **Warden decides on current demand** (MemAvailable/PSI full/swap-in rate), never on swap occupancy; victims only over-grant or ungranted work. Today's fix is step one.
5. **Every silent path is a verdict:** broker, promote, lease — a command that did nothing must exit non-zero. Add a repo-wide "no silent success" conformance test.
6. **Incremental graph planning:** planning one target should not take an hour; cache the graph slice by input digest and share it across the fleet.
7. **Smaller crates by default:** the 256 KiB boundary rule plus split crates cut rebuild fan-out; apply it to the store/mutation crates that every test recompiles.
8. **Fast unit test tier:** heap-accounting and protocol laws as pure framework unit tests with JSON fixtures (as anak27 did), so most fixes are proven in seconds without compiling a whole plugin.
9. **Agent hygiene built into the tooling:** one test runner per target dir with a queue status file; no ad-hoc `until … sleep` waiters (they outlive their agents).

## Update 22:48

| Area | State |
|---|---|
| Fleet merge-back (42 conflicts) | resolved, promoted |
| disk-recovery, cache-gc, land stage-run, snapshot used/advance | green |
| Inode exhaustion (ENOSPC on lane clones) | root fix promoted: `dependencies` in soft/inode GC areas, inode admission before clones (ainode37-inode-gc.md) |
| Graph admission `closure` selection missing in graph schema | fixed + promoted (aadm39-graph-admission.md) |
| Port import depth (source-cut-port) | fixed |
| Half-landed fleet edits (`hostBackingPressureMegabytesV1`, catalog fallback) | catalog functions added; decision function in progress (ahalf40) |
| 3D editor compile (114-file topology view) | **exit 0** |
| 5D close-before-recovery | fix written (aclose25-close-recovery.md), uncompiled, queued |
| 25 repo test failures after port | triage running (atri38) |
| 2D activation run 6 | graph slice read keeps restarting as the shared tree changes |

Blockers: memory gate (floor 3169 MB + swap charge) admits one 3.8 GB cargo job at a time while the graph slice worker holds ~3.5 GB; /home inodes oscillate 91–98 % because four ~367k-entry snapshot lanes coexist.
