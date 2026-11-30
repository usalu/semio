# 📈️ Progress Report (2026-11-29 23:15)

## Progress

| Step of the end-to-end path | State |
| --- | --- |
| Boot, initialize, discovery (28 tools, resources, prompts) | ✅ live in this Claude Code session |
| Plugin catalog (label matrix descriptors load: note 42 capabilities, 76 inferences) | ✅ after the publication rebuild swapped in behind the client |
| `context_resolve`, `capabilities_search`, `inference_list` from the real client | ✅ |
| Discovery bound under contention (tools appear even while staging blocks) | ✅ fixed, gateway 68/68 |
| `artifact_create s.stdio.txt` (on-demand component model build) | 🔧 the build now really runs, holds a capacity grant and reports its real cause. Probe 13 is running with the custody-retry fix. |
| `artifact_create s.note.note` with a fresh guest | 🔧 broker grant fix landed. The 3.5 h build ended without output and its log was pruned by an unknown party, so a rerun is queued behind probe 13. |
| Full flow (actions, transactions, history, jobs, export, inference) | ⏳ after stdio and note create |
| `remodel` descriptor | ⏸️ deferred (describe waited 2 h on the graph service). Its source is correct. |

## Fixed this evening

- **Gateway discovery hang.** The 20 s bound was lost once a request was forwarded to a silent native child, so Claude Code showed zero tools ([🔎️gateway-discovery-hold.md](🔎️gateway-discovery-hold.md)).
- **On-demand model build ([🔎️component-model-on-demand.md](🔎️component-model-on-demand.md)):**
  - One failed build permanently closed the launcher's process admission.
  - The gateway dedup never cleared after a finished build, so it said "preparing" with no build running.
  - Failure reasons kept only their first line.
  - Launcher builds held no capacity grant, so the warden SIGTERMed them as "unadmitted".
- **Compiler broker.** It read the parent memory grant once and refused a 5.4 GB unit while the live grant was already 7.2 GB ([🔎️fresh-note-guest.md](🔎️fresh-note-guest.md)).
- **Preparation custody.** An edit anywhere in a recipe's import closure failed 40+ min builds at the end. Now only that recipe reruns, bounded and with progress, and stale output is never published ([🔎️preparation-custody-churn.md](🔎️preparation-custody-churn.md)).
- **Cargo workspace tests.**
  - A pre-existing extra root-manifest parse.
  - A cancelled update now surfaces its original reason instead of closing the shared Original.
  - A stale test expectation. All 13/20/4/2 pass ([🔎️cargo-workspace-test-failures.md](🔎️cargo-workspace-test-failures.md)).
- **`semio-framework-3d-brep-boolean`.** It was over its source boundary again (4087/4000). Split into `-arrangement`, now at 70 % ([🔎️brep-boolean-split-2.md](🔎️brep-boolean-split-2.md)).
- **sqlite guest-input-slot.** The close grant was underfunded for the canceled-body retirement. Schema and fixture are updated: lib 11/11, TS 6/6 ([🔎️sqlite-input-slot-retirement.md](🔎️sqlite-input-slot-retirement.md)).
- **Housekeeping.** Five day-old stopped orphan processes killed, and the duplicate 3 h catalog regeneration of this session's stale gateway stopped.

## Problems faced

- **Memory-bound host.**
  - 16 GB, often < 100 MB free, swapping.
  - The warden holds every build, and the stdio model waited 23 min for 2 GB.
- **Graph slice reads are slow and serialized.**
  - 25–35 min per read, restarted by churn ("4 paths changed").
  - Only one generation reads at a time, so describe waited 2 h.
- **Live-worktree churn kills long builds.**
  - Other agents' in-flight edits: `crateKey is not defined`, a missing `🌐️part-records` module for a few minutes, custody changes, exit 75.
  - Source boundaries crossed again by other agents' additions.
- **Generated outputs vanish.** The ticket `🗑️generated` folder was pruned again by an unknown party (90 → 42 files, the note build log included).
- **This session's gateway runs pre-fix code.** The fixes reach the live client only after the semio server restarts. Verification therefore runs through fresh probe servers.

## Expected finish

- stdio create: within ~1 h if probe 13's build survives (it now retries on custody changes).
- note create: the guest build takes ~2–3 h on this host after stdio; then the 210 s budget is measured with the fresh guest.
- Full flow and wrap-up: ~1–2 h after note.
- Realistically **2026-11-30 morning**. Each churn-induced build failure costs another cycle.

## Anticipated

- More source-boundary breaches and half-written edits from other agents during long builds.
- The note open may still exceed 210 s with the fresh guest. Then the next levers apply ([📈️status-and-speed.md](📈️status-and-speed.md), 10:45 update).
- The graph service generation handoff stalling again.

## Resource use

- **Agents.**
  - Opus coordinates.
  - Ten Sonnet agents ran on disjoint areas: gateway, models, capacity, custody, tests, crate split, sqlite, note.
  - Two Haiku agents ran the audit and the describe.
  - Fewer run at once now on purpose: every extra build only queues on memory.
- **CPU.** Load 5–9 on 10 cores. CPU is not the limit.
- **Memory.** This is the binding limit. Stale and duplicate builds were cut so the critical path gets the grant.
- **Fleet.** It works for tests: `repo test-file` ran on g1-m03, m07 and m11. Rust builds still run mostly locally.
- **Disk.** 41 GiB free.

## Long-term proposals for development speed

1. **Build snapshots, not the live tree.**
   - Long builds should run against an immutable content-addressed snapshot of their input closure, taken at admission.
   - Concurrent edits then never fail a running build. They only make the next build stale.
   - This removes custody churn, half-written-module failures and exit 75 as a class.
2. **One shared, incremental graph read.**
   - The graph slice should be maintained incrementally from file-change events by one resident service.
   - Today each command rereads it for 25–35 min, serialized, and restarts on churn.
3. **Capacity grants as a first-class contract.**
   - Every process that spawns builds (launchers, daemons, MCP servers) obtains its grant through one API, and the warden suspends instead of killing.
   - Grants are read live, never cached.
4. **Cross-agent build deduplication.**
   - Identical targets requested by several launchers or agents (the catalog `generate` ran twice for hours) should join one build.
5. **Source-boundary headroom alarms at edit time.**
   - Warn at 80 % per crate when a file is saved.
   - brep-boolean crossed twice in one day by small additions.
6. **Prebuilt component models per source hash.**
   - Publish guest wasm and native MCP binaries to the fleet cache.
   - A launcher then fetches in seconds instead of compiling for hours.
7. **Protected ticket outputs.**
   - `🗑️generated` belongs to its ticket. Cleanup tools must skip open tickets.
   - Build logs should also be retained centrally by run id.
8. **Hot-reload of the gateway.**
   - The stdio gateway should reload its own module and replay state like it swaps native servers.
   - Fixes then reach live clients without a restart.
9. **Truthful status everywhere.**
   - No "preparing" without a live job id.
   - Every refusal carries the job id and the full cause chain. This alone hid the model-build dead end for hours.
10. **A checked-in `os-mcp:e2e` target.**
    - The probe flows and the native environment as one `repo` target with fixtures.
    - Any agent can then prove the path with one command.
