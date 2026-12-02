# 🛰️ Progress Report 2026-11-30 12:35

## Acceptance Matrix

| Row | React | WGPU |
|---|---|---|
| Boots | Generate paints. The edit preview stalls at 0 meshes; fix 1 of 2 is in source | Red: Flow is staged evidence-only and the product refuses it (no receipt). The staged module was then lost when `🗑️generated` was wiped at about 11:47 |
| Windows / examples / hover / edit, undo and redo / Generate and Viewer modes | Blocked by the stall | Blocked by boot |
| Native app laws | 24 of 56 passing before the fixes; the fixes are not yet compiled | — |

## Critical Path and Estimate

1. **`repo cargo` works again end to end.** The tooling agent is on the 4th consecutive build-tool bug today. About 0.5–1 h.
2. **Baseline law.** Run it, read the hop trace, fix stall 2 (capacity ceiling exhausted by a spin), and read the census and bounds. About 2–3 h, counting about 30–60 min of compile per run.
3. **Mesh, BRep and ownership laws.** The fixes are written but unbuilt; verify them and fix the three remaining failures. About 2–3 h, partly in parallel with step 2.
4. **Requester rebuild.** About 1.5 h, then the React journey. About 1–2 h for each fix iteration.
5. **WGPU.** Rebuild Flow from a sealed or frozen snapshot so it gets a receipt (about 2 h), stage and serve it, then work through the rows.

Realistic finish: 10–16 h from now. That assumes no further upstream breakage, and on average it has broken every 2–3 h. I can't promise any particular time.

## Fixed Since Yesterday's Report

| Problem | Fix |
|---|---|
| The law test tree had 87 compile errors | Repaired against the current API; the oversized preview-eval crate split to about 215 KB |
| Baseline capture refused every turn (idle 2 M-fuel spin) | Retention runs on every converged tick (`🧊️preview-geometry`, `⏱️tick-and-resolve`) |
| The store initializer starved by a never-idle run job | Reactor pool-pump fairness (`pool_pump_due`) plus a new law |
| Option+letter chords dead on macOS | Matched on `event.code` in TS and Rust |
| Silent role switch | Localized `role-switch-unavailable` refusal |
| Flow builds killed by the warden | Capacity-admitted builds, lock refresh, lean-LTO Flow, measured carving entries |
| Staging aborted on a manifest changed mid-build | Becomes evidence-only staging |
| `repo` on PATH was a stale launcher | Repointed to the fresh launcher |
| `fseventsd` grew to 6.1 GB, starving builds | The Vite watcher ignores `.cache`, `target`, generated and ticket folders; static serves use `watch:null`. It dropped to 1.5 GB |
| Snapshot reset read machine state from the symlinked mirror | Machine state now comes from the live `.cache` |
| `🔌️plugins` linked into the frozen snapshot | It is now materialized, and stale links are thawed |
| Capacity door refused a sufficient grant | The real cause was `not-retained`; fixed, and the message names the failed check |
| Snapshot dropped `🤖️generated` inputs | Included |
| Disk at 2.5 GB free | Cleaned up and ran gc; now 66 GB free |
| Flow, procedural and law-binary link peaks over the ceilings | Measured carving entries |

## Open or Anticipated

- Stall 2: the law context exhausts its 256 MiB retained ceiling through a spin. A `flowEvalTick` sees terminal but still owes an extension answer.
- `Complete original Cargo unit graph required` in planning. The likely cause is that a crate with only test targets gets an empty graph.
- More concurrent upstream edits breaking compiles mid-build. That happened 5+ times today, through the catalogue, lock files, manifests and snapshot tooling.
- The `🗑️generated` wipe destroyed the staged WGPU artifacts and the 6.4 GB warm Flow lane. Heavy artifacts will move to `.cache/g3d-native`.

## Resources

- **Agents:** 2 Sonnet agents are active (tooling, baseline law) plus coordination. The mesh agent stopped at 520 k context and is waiting for working builds before a fresh agent picks it up. Haiku and Sonnet agents were used for audits and side fixes (viewer, fseventsd).
- **CPU:** load is about 16 on 10 cores, mostly other sessions.
- **Memory:** 37% free. Memory is the binding constraint: one heavy cargo job at a time, gated on `memory_pressure`.
- **Not idle, but not parallel.** Every remaining step needs a compile, and the host can't run more than one or two large ones. More agents would only queue behind the capacity door. The real accelerators are the structural fixes below.

## Clean Long-Term Speedups (ranked)

1. **Frozen, hermetic build snapshots as the only build input.** Concurrent edits broke builds and staging over and over. Today's snapshot work is the right direction: finish it, cover generated inputs, never link sources into the live tree, and make receipts always complete.
2. **Fleet-distributed compile with a shared content-addressed cache.** A requester relink should take minutes, not 1.5 h, and memory-heavy links belong on bigger machines.
3. **Split the monolithic wasm components** (requester 226 MB, Flow 338 MB core) into per-domain components below 1 GB link peaks.
4. **Dev fast lane.** No-LTO incremental wasm, hot-swap of the requester module in the running host, and name sections kept for profiling.
5. **Laws move with APIs.** An API change must compile its law targets in the same affected set, so no agent inherits 87 errors.
6. **Tooling self-checks.** The launcher refuses to run stale, the capacity door names the failed check (done), and config, schema and code names are validated (e.g. `fullVerifySeconds` vs `fullVerifyMinutes`).
7. **Protected artifact lanes.** Heavy artifacts live in `.cache` lanes with owners, never in ticket `🗑️generated` folders that cleanup may wipe.
8. **Host hygiene by default.** Dev servers never watch `.cache` (done), and the capacity door accounts for daemons such as `fseventsd`.
9. **Native replay of browser turns.** Recorded delivery fixtures reproduce a browser stall in a 1-minute native law.
10. **Source-boundary early warning** at 90% of the per-crate limit.
