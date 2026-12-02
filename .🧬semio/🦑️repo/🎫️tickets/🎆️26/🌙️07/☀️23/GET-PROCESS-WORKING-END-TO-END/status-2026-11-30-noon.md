# Status 2026-11-30 12:45 (Process Plugin End to End)

Follow-up to `status-2026-11-30-morning.md`.

## Progress

### Browser acceptance n0810 (hub `9a1955d1`, 08:08), 15 of 19 scenarios reported
| scenario | result |
|---|---|
| panels, place, steps, transfer, history, viewer, machines-import, machines-concrete | **green** |
| docs | 2 failures, navbar picker product defect → **fixed** (TS shell, live via vite); rerun `p2` 27/27 green |
| machines-metal, machines-robotic, machines-all | tiny-volume threshold (harness) → fixed, regenerated, rerun pending |
| machines-update | U1 rule note on two lines (harness) → fixed, rerun pending |
| world | U-Cut-4 fixed (harness); F2, F4, H2, K2, D2 pointer/drag sequences under diagnosis (`harness-h1.md`) |
| historyedit | product console fault `runtime close cleanup ... zero-progress`, HE14, SS3a, VW0 → agent on it (`historyedit-n0810.md`) |
| interactions, cancel-load, load-trace, role-cycle | queued |

Gone compared with yesterday: `selection lost store-readback-lost / persist-skipped` (every scenario), `OwnershipLimit` on export after history edits, Increase action, free canvas point, panels virtualisation.

### Native
- Framework: depthless-quote refusal fixed (guard was dead code), result-capture slot moved into the caller's quote (audit-driven), interaction-selection laws green (`framework-laws-green.md`); construction crate rerun and process3d history archive door pending.
- Kernel: all 5 audit items re-tightened, 30/31 brep packages green, coplanar faces merged, validation scoped (units 16265 → 6170 on compound-cut); remaining ~10x unit cost vs HEAD under work (`kernel-unit-cost.md`); 1 foreign red test (loft) belongs to another worker.
- Process3d: OBJ/STL mesh stock laws green in a split test target at 4096 MB (`mesh-stock-preview.md`); 3 red workpiece_window tests (store slot leak, interactive-job.unknown-key) under work (`workpiece-window-red.md`).
- TS acceptance `r0915`: failed because of a regression in the repo service slice pool (see Problems 6), being fixed.

## Expected finish
Remaining: historyedit + workpiece-window product fixes, world pointer verdicts, kernel unit cost, slice-pool regression → one final hub rebuild (~70 min once admitted) → final acceptance: browser ~3.5 h, native rust ~2 h (parallel, capacity-bound). Realistic: **~7-9 h**, dominated by capacity-queue latency on this 16 GB host, not by agent work.

## Problems faced and fixed today
1. **Disk full** (ENOSPC) killed the hub build and 3 agents: freed 40+ GB (`repo cache gc`, stale ticket outputs).
2. **Capacity gate deadlock**: an aged head that can never fit blocked all backfill forever. Fixed with oracle test (`capacity-unachievable-head.md`); grant format raised to 2 (`foreign-row` fingerprint).
3. **semio MCP catalog generate** at session start held 7.7 GB for 35 min unused: stopped.
4. **graph-plan starvation**: the repo service plan never converged while build-infra sources change on 50 replicated machines, reserved 6.6 GB, peaked 9 GB, blocked every admission for hours; killed 5x to get builds through. Fixed convergence by pinning build-infra inputs per plan (`graph-plan-pinning.md`, 61 tests green). Booking now follows the real footprint.
5. **TEMPDIAG `VPHASE` eprintln** from kernel diagnosis shipped into the hub and failed every browser scenario: removed, hub rebuilt; leftover `TRACE` prints removed.
6. **Regression of fix 4**: bounded re-admission makes `repo run` fail with `plan-grant` instead of waiting; urgent fix in progress, service restart afterwards.
7. **Memory guard kills test links** above declared ceilings (process3d workpiece link 5.5 GB): split the test target instead of raising the budget (audit-driven).
8. Second independent **test-change audit** (`test-change-audit-2.md`) caught 3 weakenings (funded grant, raised budget, oracle mismatch) and 2 leftover diagnostics; all sent back and corrected.
9. Product defects found and fixed: navbar example picker stale after action-form load; selection readback comparison; export after history edits; dead depthless-quote guard; result-capture slot missing from the construction quote.

## Anticipated
- More concurrent-edit breakage from other workers in shared areas (kernel arrangement, capacity schema, build infra).
- The graph plan's real peak (~6.5 GB, millions of strings from heavy owners) stays the dominant capacity cost until its working set is streamed (design decision pending).
- Recurring `ws semio-stream-mux` disconnects during browser runs (dev server); to be classified.

## Resource use
- Agents: 7 Sonnet workers in parallel (harness, framework, kernel cost, mesh/workpiece, capacity, graph-plan, historyedit) + 1 Haiku audit; peak 9.
- CPU is **not** the bottleneck (~60% idle); **memory is**: 16 GB host with Claude ~3.8 GB, fleet worker ~1.7 GB, graph plan ~6.5 GB, each Firefox ~2.5 GB, each test link 4-6 GB. The capacity queue serializes heavy jobs; I prioritize the hub build and acceptance, trim duplicate and old-hub runs, and resubmit oversized requests at fitting sizes.
- Fleet offload: available only for portable cargo units (`repo fleet status`: 2180 offloaded, 2133 fell back); the hub wasm build and browser runs are not offloadable today.

## Long-term speed recommendations
1. **Offload heavy, portable work to the fleet by default**: hub wasm build, cargo test links and headless browser scenarios on idle fleet machines; local machine only for interactive work. Today one 16 GB machine serializes everything.
2. **Bound the graph plan's working set**: stream observations and memo verification, publish owner records per owner (resume instead of restart), run heavy owners out of process in the plan's own grant. It is the single largest blocker of every `repo` command.
3. **Pin build-infra per plan generation** (done) and generalize: any long-running job should pin its inputs and defer concurrent changes instead of restarting.
4. **Capacity reservations from measurements, not policy caps**; split oversize test targets automatically when a unit exceeds its link ceiling (policy already names `split-tests`).
5. **Product diagnostics only via a ticket-local harness or a feature-gated tracing channel**; a lint that rejects `eprintln!`/`console.log` with TEMPDIAG/TRACE markers in product and test code would have saved a 1.5 h rebuild.
6. **Independent audit step** before accepting any green that came with test edits (cheap, caught real weakenings twice).
7. **Contract-level UI addressing** (data-action-id, accessible names) and virtualisation-aware helpers in the harness so shell reworks don't break e2e.
8. **Incremental hub build**: cache the wasm dependency graph across rebuilds (currently ~60-70 min full build for small product changes); hot-reload TS shell (already) and consider a native dev route for the Rust editor so most fixes don't need a wasm rebuild to be verified in the browser.
9. **One authoritative acceptance runner** with per-scenario reruns and a stable report schema (exists: `acceptance.sh`, `summarize-report.py`); make it a repo target so every agent uses the same entry.
