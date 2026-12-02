# 📈️ Progress Report (2026-11-30 12:45)

Follows [📈️progress-2026-11-30-night.md](📈️progress-2026-11-30-night.md) and [📈️progress-2026-11-29-evening.md](📈️progress-2026-11-29-evening.md).

## Progress

| Step of the end-to-end path | State |
| --- | --- |
| Boot, initialize, discovery, plugin catalog, `context_resolve`, `capabilities_search`, `inference_list` | ✅ live in the real client |
| On-demand component model build in the launcher | ✅ rebuilt (fresh child process, own growable grant, launcher's build mode), unit tests green. Not yet proven by a real build. |
| `artifact_create s.stdio.txt` | 🔧 probe 17 waits for the project graph read |
| `artifact_create s.note.note` with a fresh guest | 🔧 note build 10 waits for the same graph read |
| Full flow (actions, transactions, history, jobs, export, inference) | ⏳ after stdio and note create |
| `remodel` descriptor | ⏸️ deferred |

**The single blocker today is the project graph slice read.** Every `repo run` needs it. On this host it has not completed once since about 03:25. Each attempt dies or restarts:

- **Stopped at its last step.** Publishing the sealed graph to the fleet grew to 9.8 GB at 3.5 h and was stopped, which threw the whole read away.
- **Crashed on a broken import.** Another agent's in-flight edit left an import path one level too deep (`📂️source-names/🟨️.mjs`), and the worker crashed three times in a row.
- **Restarted by edits.** Every edit to the graph implementation, by anyone, starts a new service generation.
- **Re-read everything.** Moving non-member root files (`.gitignore`, `Cargo.lock`, `offload-reachable.json`) forgot all 1413 owners.
- **Queued behind the warden.** The host warden holds the slice worker while memory is under pressure.

## Fixed since the night report

| Problem | Fix | Write-up |
| --- | --- | --- |
| A long-lived launcher refused every build after a policy edit ("changed since load; restart required") | Each on-demand model build runs in a fresh `repo run <package>:component:<mode>` child | [🔎️stale-profile-policy-launcher.md](🔎️stale-profile-policy-launcher.md) |
| Model and staging builds always ran in prototype mode | The launcher's own mode is passed to the binary, catalog and model targets. Tests pass: 11, 24, 68 and 8. | same |
| The child build got a fixed 2048 MiB grant, so 2.1–2.7 GB units were refused after 47 min | The child gets its own growable grant, the same as a direct `repo run` | [🔎️launcher-build-grant.md](🔎️launcher-build-grant.md) |
| 0 of 1089 units reused: the unit-cache key differed in `SDKROOT` | `SDKROOT` is normalized to the default SDK wherever keys are made, and its value is recorded for diagnostics | [🔎️sdkroot-unit-cache-miss.md](🔎️sdkroot-unit-cache-miss.md) |
| The sealed-graph fleet publish grew to 9.8 GB and discarded a sealed read | The publish is bounded at 85 % of the plan ceiling, and a skipped or failed publish keeps the local sealed graph and result | [🔎️sealed-graph-publish-memory.md](🔎️sealed-graph-publish-memory.md) |
| A broken roster schema import crashed every graph worker | The path is corrected (`../../`) and the import is verified | (this report) |
| The graph registry loop was unbounded, and each restart reset the round budget | One round budget covers the whole read; once it is spent, the read seals at the last completed pass. Tests pass: 12, 4, 32 and 12. | [🔎️graph-registry-loop-bound.md](🔎️graph-registry-loop-bound.md) |
| Moving a non-member root file forgot every owner | Moved paths are filtered by membership, and listings are compared by member entries. 5 test files pass; 8 could not run. | [🔎️graph-membership-invalidation.md](🔎️graph-membership-invalidation.md) |
| My own queue never started the note build, because its wait loop matched its own command line | Removed; builds are started directly | (night report) |

Audits: [🔎️graph-slice-read-stalls.md](🔎️graph-slice-read-stalls.md) and [🔎️graph-read-churn-convergence.md](🔎️graph-read-churn-convergence.md), [🔎️graph-global-invalidation.md](🔎️graph-global-invalidation.md).

## Running now

- **Graph read** (shared by the note build and probe 17): taken 515 of 836, about 11 min into the current generation.
- **Sonnet agent:** "Short test sandbox root required" blocks 8 graph test files on every machine. It is fixing that test infrastructure and running the files. It does not touch graph implementation code, to avoid another restart.
- **Watch:** a monitor follows probe 17's build outcomes.

## Expected finish

- **Graph read:** about 30–60 min if no implementation edit restarts it. I make no more graph edits until it seals.
- **stdio component build:** about 45 min without unit-cache reuse, less with the `SDKROOT` fix. Then `artifact_create` stdio.
- **Note guest build:** 1–2 h after the graph read, then the 210 s create-budget measurement.
- **Full flow and wrap-up:** about 1–2 h after that.
- **Realistic estimate: this evening (2026-11-30).**
  - The risk is edits to the graph implementation by other agents during the read: each one costs a restart, with the stored memo reused.
  - This estimate has already slipped from "midday" twice for that reason.

## Anticipated

- More restarts of the graph read from other agents' implementation edits.
- The first real child build may expose more issues: `cargo`, `platform` and `toolchain` key differences, or fleet compile behaviour.
- Note create may still exceed 210 s. The levers are in [🔎️fresh-note-guest.md](🔎️fresh-note-guest.md).
- Disk space is down to about 22 GiB free.
  - I deleted about 1.8 GB of my own stale binaries and logs.
  - The build cache (`.cache/b`) is the next candidate, but it is shared with other work.

## Resource use

- **Agents.**
  - Opus coordinates.
  - 7 Sonnet agents finished today (policy, mode, grant, `SDKROOT`, publish, registry bound, membership invalidation), and 1 is running (test sandbox).
  - 5 Haiku audits finished (target name, slice stalls, churn convergence, global invalidation, fresh note).
- **Why there aren't more parallel agents.** Code changes are cheap, but each one that touches the graph implementation restarts the one read everything waits for.
  - The bottleneck is serial: one graph read per host.
  - More agents in that area would slow the critical path down, not speed it up.
- **CPU:** load 5–7 on 10 cores. The graph read is mostly single-worker.
- **Memory:** the binding limit. The warden often holds the slice worker.
- **Fleet:** used for tests and some compile units.
  - It did not serve a sealed graph, so this host reads the graph alone.
  - Fleet serving of the sealed graph is the biggest available lever (proposal 2).

## Long-term proposals for development speed

These come in addition to the eleven proposals in the earlier reports, which still hold.

1. **The graph read must survive its own implementation edits.**
   - A new service generation should adopt the previous generation's completed owner facts whose inputs are unchanged.
   - It should not restart the inventory from attempt 1.
   - Implementation revisions should only invalidate the facts whose producing code changed.
2. **Fleet-served sealed graphs.**
   - One fleet machine with headroom reads and seals the graph for each tree revision.
   - Every other machine fetches the sealed graph instead of reading it.
   - This turns 25 min–3.5 h per machine into seconds.
3. **Snapshot reads.**
   - Read the graph and build against an immutable content-addressed snapshot taken at admission.
   - Churn in the live 50-machine tree then only makes the next read stale and never restarts a running one.
4. **Invalidation by membership everywhere.**
   - Non-member files and directory mtimes must never invalidate graph facts or build custody.
   - The same rule should hold for the build preparation custody.
5. **Bounded everything.**
   - Every loop in a long-running read or build (registry follow, repair rounds, inventory settle, publish) needs a shared budget and a documented "seal with later changes" outcome.
   - An unbounded loop over a live tree is a liveness bug.
6. **Long-lived servers never cache live sources.**
   - Schema or policy JSON loaded once must be either re-read by digest or the work must run in a fresh process.
   - Each "restart required" path should be found by a lint over server entry points.
7. **Hermetic, portable cache keys.**
   - Cache keys should hold environment values in canonical identities, such as an SDK version instead of a path.
   - Every miss should be explainable from the recorded values.
   - A key that differs by caller (Claude Code, MCP launcher, terminal) wastes whole builds.
8. **Fail-fast import health.**
   - A cheap pre-step should import-check every module the graph worker loads before starting a multi-hour read.
   - A half-written edit then costs seconds, not three crashes and a lost read.
9. **Test infrastructure that runs anywhere.**
   - Test sandboxes (short roots, temp dirs) should be provisioned by `repo test-file` itself on every OS, without manual environment.
   - 8 graph test files could not run on any machine today.
10. **Edit windows for shared infrastructure.**
    - Agents editing the graph or build implementation should batch their edits and announce them through the repo MCP.
    - Running reads could then pin the old implementation until they seal, instead of restarting on every save.
