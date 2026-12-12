# Status and Speed, 2026-12-09 (about 12:45)

## Progress by workstream

| Workstream | State | Remaining |
|---|---|---|
| Extensions (metal, wood, concrete, robotic) | Catalogs are filled in. Robotic (13 machines) and concrete (20) are tested at 12/13, and the 1 failure is the expected stale-descriptor check. Their descriptors are regenerated. | Metal is building now, then wood. After that: remove the dump hook, run each of the 4 crates for a final confirmation, write the results. |
| Native process tests | `process3d_responsive` (3) and `process3d_panels_inspection` (17) are green. | stock_edit, presence and tutorial are queued as a detached chain. |
| i18n / German error notices | The editor builds clean with its tests, `--lib` gives 47/47, and the framework value crates build. Every refusal code has a declared localized notice. | Framework wire tests are running. Then the 55-file conversion, a check, and the browser scenarios (history-capability, diagnostics, de). |
| Preview latency | Down from 821 ms to 22.6 ms (done earlier). | The maintenance-ladder registry needs measured numbers. The `run-laws2/3` sequence is queued. |
| Hover lane (EphemeralWrite) | Code is in, and the oracle is re-enabled everywhere. | Latency run 10 is detached. Then ceilings, tests and the report. |
| Receiving scope in long sessions | Fixes compile. The 2 h 45 min hang is found: a stale test drove close outside a retirement turn. The loops are bounded. | Run 45 is queued. It covers the handoff law, the 1664-byte allocation gap, the full runtime-ops suite, MEASURE and the cad crates. |
| Hub at :8787 plus two-human journeys | Every build stage has passed at least once: 3 wasm, 17/20 tasks, typegen. | Run r is top priority in the queue. It needs `build-dev` to serve, and then the journeys run (edit, reconnect, cross-undo in en and de). |
| Typecheck / Rust workspaces | The framework workspace is green. `retirement_seed` is aligned. The ownership test and the 50 declaration drifts are fixed. | ✏️s, 🌎️hub, teaching and root are checked one after another. |

**Estimate.** The remaining code work is small. Wall time is dominated by the queue: each Rust build or test takes 20 to 40 minutes of compiling plus 10 to 60 minutes of memory wait. I expect all workstreams to be green and the ticket closed in about **5 to 8 hours**. The Hub journeys are the longest chain: a Hub build of about 2.5 h, then a browser run. If another infrastructure defect appears, that window moves.

## Problems found and fixed today (root causes, not workarounds)

1. **Disk:** five fixes.
   - Superseded cargo units were never pruned.
   - A pruning fix then deleted live build dirs. Now nothing held is ever pruned.
   - Lane births gave up after 30 minutes; they now wait without a limit.
   - Lanes were born undersized; now no birth goes below the learned need.
   - Product lanes learned nothing, and growth was capped at 75%; there is now a fit check before every build.
2. **Unreturnable disk:** a 40 GiB image can't return blocks; the limit was measured at 32 GiB. Now:
   - Image generations, so it can retire while builds run.
   - Futile-reclaim backoff.
   - Reclaims that widen after a futile run.
   - Reaping of set-aside directories. I also deleted 3 GiB of orphaned leftovers from 4 days ago by hand.
3. **Snapshots:** same-size edits in dependency manifests were missed. Now the manifest closure is verified, and the end-of-command verdict feeds the next acquire.
4. **Memory queue jam:** the lane budget charged declared memory while the host charged observed memory. A wrong "earlier request has priority" message hid the jam. Both ledgers now use one charge view.
5. **Silent waits:** lane-pool waits are now visible in `repo leases status`, with holder and age, in en and de.
6. **Generation path regression:** the nx authored-path check compared against `r.g1`. This killed Hub run p after 2 hours. It now compares against the stable base, and an audit of every path consumer is running.
7. **Host-capacity suite:**
   - 30 stale tests reconciled.
   - The oracles now use the pinned Python. 1249 test files were converted and the silent `python3` fallback was removed.
   - Order-dependent tests fixed.
8. **Cross-agent breakage:** a missing derive dependency, a half-landed `retirement_seed` type change, and a kit signature change. Each was fixed at its source.
9. **Process:**
   - An agent's `pkill -f "capacity run"` killed everyone's builds.
   - Bash tool timeouts (exit 144) SIGTERMed queued runs.
   - Rule now: detach long runs with nohup, kill only your own pids. It is saved to memory for future briefs.

## Anticipated risks

- The Hub `build-dev` copy into `dist/build-dev` has not run to completion yet. The staging fix is unproven live.
- Generation 0 of the rust image is retired in the ledger but still mounted, so about 12 GiB of host disk is not yet returned.
- The other path consumers may have the same generation mismatch. The audit is running.
- Host disk sits near the soft watermark (about 22 GiB).

## Resource use

- **Memory (16 GB):** saturated all day. That is the binding limit, typically 3 to 4 concurrent 2 to 4 GB jobs and 5 to 7 waiting.
- **CPU:** 10 cores, load 6 to 9.
- **Agents:** 9 Sonnet agents, one per workstream. Adding more would not speed anything up: every extra agent only lengthens the memory queue. I've been raising throughput by fixing the gate and disk defects, lowering per-job memory, and prioritizing the critical path (the Hub).

## Clean long-term speed-ups (recommended, in impact order)

1. **Persistent warm compile service per workspace.** Today each `repo cargo` call re-reads the 180k-file project graph (5 to 70 min) and spins up a fresh cargo. A long-lived graph and build daemon, updated by file events, would cut 30 to 60% of wall time.
2. **Shared incremental artifact store keyed by content hash.** Make compiled units shareable across lanes and agents, like sccache but in-repo. Today four lanes compile the same framework crates four times.
3. **Merge the Rust workspaces where possible.** framework, ✏️s, hub and each extension are separate workspaces, with separate locks, separate builds of the same deps and no combined `-p` runs. One workspace, or a few, means one build graph, one lock and shared units.
4. **Memory-aware test sharding.** Declare per-test-binary peak memory in a schema and let the scheduler pack jobs by measured peak, not a flat 4 GB. Observed use is often 1 to 2 GB, so about 2× concurrency.
5. **Atomic multi-crate changes.** Gate API changes behind a workspace-wide `check` before they land in the shared tree, for example with a pre-land check in `repo`. Half-landed changes cost about 4 agent-hours today.
6. **A first-class run handle for agents.** `repo run --detach` would return a run id and a durable log, with `repo runs wait <id>` and `repo runs kill <id>` (own runs only). This removes timeout kills, pattern kills and ad-hoc watchers.
7. **Live dashboard as structured data.** `repo capacity status --json` plus a per-run phase stream (graph read, queue, compile n/m, test), so coordinators stop polling logs.
8. **Smaller default disk images, at most 32 GiB, with per-build learned sizing from day one.** Now implemented. Keep it enforced by schema.
9. **Faster graph reads:** make the slice handover memo durable across runs, and cache owner checkpoints. Today 0 checkpoints are restored on most runs.
