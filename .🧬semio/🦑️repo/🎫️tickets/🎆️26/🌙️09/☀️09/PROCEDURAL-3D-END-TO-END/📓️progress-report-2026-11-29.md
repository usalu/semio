# 🧭 Progress Report 2026-11-29 23:10

## Acceptance Matrix

| Row | React | WGPU |
|---|---|---|
| Boots | Generate paints; edit preview stalls at 0 meshes | Not served: Flow build keeps dying |
| Every window renders | Blocked by requester stall | Blocked |
| Examples load and switch with live preview | Refused after a ~240 s requester fault | Blocked |
| Hover and selection | Not reached | Blocked |
| Edit, undo and redo | Not reached | Blocked |
| Generate and Viewer modes | Generate works; Viewer unconfirmed (run-c and the notes disagree) | Blocked |
| Native app laws | Do not compile: the test tree fell behind API moves | — |

## Expected Finish

There is no defensible time estimate. The critical path is:

1. Make the law test tree compile (agent working; laws-16 compiling): about 1–2 h.
2. Read the delivery census, then find and fix the 2 M-fuel idle loop or admission starvation: about 1–3 h.
3. Rebuild the requester: about 1.5 h at -j1.
4. Run the React journey and fix the red rows: about 1–3 h for each iteration.
5. In parallel, the WGPU lane: get Flow building reliably, then serve and probe.

Each requester iteration costs about 1.5 h of compile, so most of the remaining time is compile cycles. Realistically that is at least 6–10 h if no new upstream breakage lands. In practice, about every 2 h so far, concurrent work by other agents has broken something we depend on.

## Problems Faced and Fixed

| Problem | Fix |
|---|---|
| Disk at 98% | Deleted stale targets and logs; `repo cache gc` |
| Graph planner stalls (exit-75 restart loop, duplicate generations) | Fixed in source (`👁️observation`, `🏡️resident` schema) |
| Every `repo cargo` failed (`bindings.json` lstat) | The `repo` on PATH was a stale Nov 15 launcher binary; repointed it to the fresh launcher |
| The warden SIGTERMs procedural and flow final links (4.5 GB > 4 GB ceiling) | Added carving entries to the admission schema, with tests |
| Preview-eval crate over its source boundary | Being split by the laws agent |
| Stale `🌎️hub/Cargo.lock` under `--locked` | Refreshed offline; the WGPU agent is fixing it at the root |
| On macOS, Option+letter chords never fired (`event.key` = `√`) | Matched on `event.code` in TS and Rust; added a fixture |
| Role switch silently no-ops | Now raises a localized `role-switch-unavailable` refusal (en/de) |
| Extension install refused dirs that carry a publication marker | Worked around it by moving the markers; not fixed at the root yet |

## Open Problems

- The requester idle loop: each idle more-work turn burns 2 M fuel (about 4.7 s) and starves lifecycle admission. The leading hypothesis is that `drive_initializer`'s idle ceiling expires while `drive_typed_operation_worker`'s pump is starved. This is not proven yet.
- The Flow native build dies silently or by SIGTERM. Root cause unknown; the WGPU agent is on it.
- The law test tree does not compile: 82 + 5 errors.

## Anticipated

- More upstream API moves breaking the law tree or the lock file while we iterate.
- The idle-turn fix may need a scheduler-level change (worker-pool pump fairness), not only wake gating.
- The extension install marker refusal will need a proper fix.

## Resource Use

- **Agents:** 2 Sonnet agents are active, one on the laws and census, one owning the WGPU lane. Haiku agents run audits as needed. More parallel agents would not help: every remaining step is serialized on Rust compiles of the same crates.
- **CPU:** load is about 6.9 of 10 cores. Most of it comes from other sessions' compiles, which also hold shared capacity.
- **Memory:** 16 GiB with swap at 2.4 GB. This is the real limiter. Two concurrent large wasm links (4.5 GB each) trigger warden kills, so heavy compiles stay one at a time by design.
- **Verdict:** saturated on the one real bottleneck, which is compile memory. It is not idle, but the throughput ceiling is the host.

## Clean Long-Term Speedups

1. **Remote or shared compile cache that works across the fleet.** The 1.5 h requester build is recompiled locally on every source change. Distributed execution should do the build somewhere else, and content-addressed artifacts should be shared, so that a change to one crate relinks in minutes. This is the largest lever.
2. **Split the requester component.** One 226 MB wasm component with a 4.5 GB final link is the root of the memory pressure, the kills and the 1.5 h cycle. Use per-domain components behind the extension interface (BRep and Math already are separate), so that each link stays below 1 GB and builds in parallel.
3. **Dev-profile fast lane.** For journey iteration, use no LTO, a high codegen-units value and an incremental wasm build, plus a hot-swap of the requester module in the host without reinstalling. Ship the optimized build only for release.
4. **Laws compile with the API (no stale test tree).** Put law targets in the same affected set as the crate they exercise, and fail fast when the crate's public API changes without the tests. An API-move refactor must then update the laws in the same change, so the next agent does not inherit 82 errors.
5. **Lock-file ownership.** Make the lock a derived artifact the repo regenerates atomically when manifests change, through a single writer. Each agent should not refresh it while others race it.
6. **Launcher self-update check.** `repo` should refuse to run when its binary is older than the launcher source generation and reinstall itself, so that a stale-PATH failure cannot recur.
7. **Name sections in prototype builds.** Keep function names in the prototype requester so browser CPU profiles can name hot code. That would have located the 2 M-fuel loop in minutes instead of hours.
8. **Native reproduction first.** Every browser-only symptom gets a native law replay of the same turn, fuel and delivery sequence: a fixture of recorded deliveries. Diagnosis then takes a 1-minute test instead of a 1.5 h rebuild plus a browser probe.
9. **Source-boundary budget alarm.** Warn at 90% of the 262144-byte crate limit in the affected check, so crates get split proactively rather than when a test run fails.
10. **Fleet coordination signals.** Publish "I am changing API X" leases in the shared worktree, so dependent agents see in-flight refactors before they build on a moving target.
