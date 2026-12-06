# BIM End-to-End Status and Development Speed (2026-12-05 17:45)

The previous report is [status-2026-12-05-1116](status-2026-12-05-1116-progress-and-speed.md).

## Progress

| Surface | State |
|---|---|
| Browser BIM | Verified on Dec 4 (Demo House: Plan, 3D, Section, Schedule). The server is stopped to free a dependency generation and needs a restart after the native run. |
| Stdio BIM | 6/6 acceptance tests passed (generation 204). |
| Native BIM model | Built and published twice today ("Published native bim prototype: 1 completed components", 15:5x). |
| Native renderer and desktop session | Not reached. Every renderer attempt so far was restarted by edits from other machines (see below). The current run is on whole-run restart 3 of 6 and is rebuilding the descriptor emitter. |
| Renderer host-plumbing `--lib` | Up from 23/41 to 34/41 passing. The agent is fixing the last 7 (4 failures remained in its latest filtered run). |

## Expected finish

The native desktop evidence is gated only on one uninterrupted pass of three stages:
- emitter: about 10–20 min with warm caches
- model: about 30–60 min (552+ units reused)
- renderer: about 60–100 min

Then comes the launch. If no whole-run restart occurs, that is about 2–3 h from now. Each restart costs 1–2 h.

The test agent's remaining 7 failures have root causes identified. Fixes plus one full run take about 1 h.

## Problems fixed since the last report

| # | Problem | Fix |
|---|---|---|
| 11 | Desktop boot failed with `missing explicit shell locale authority`. | Launch with `SEMIO_LOCKED_LOCALE=en` (an explicit lock, no default). |
| 12 | Another agent's half-done call to a nonexistent `drive_framework_reserved_registry_job_renewing` broke the compile. | Waited for the owner to revert it (avoided a conflicting write), then relaunched. |
| 13 | The root `Cargo.lock` was missing new host-capacity crates owned by another agent. | Left it to the owner. The build retries automatically when the lock changes. |
| 14 | Host-plumbing tests: close deadlock (a loans gate awaited a loan that only `close_step` returns), stalled pump on idle close steps, the test wake helper, browser output grant cap and float fixture. | Fixed in source by the agent. The suite went from 23 to 34 passing ([report](host-plumbing-dec4-fix.md)). |

## Anticipated blockers

- **Whole-run restarts.** `dev playground … native` restarts from scratch when the root `Cargo.toml` changes or the tool's own TypeScript changes ("Preparation implementation changed", "fresh snapshot N of 6"). After 6 restarts the run fails and I relaunch. This is the dominant cost right now.
- **Concurrent half-landed API edits.** These recur roughly hourly, and each breaks compilation until the owner finishes.
- **Memory.** The machine has 16 GB. The renderer link needs 5.3–5.7 GB, and memory-guard "danger" holds recur whenever a test compile or fleet job runs alongside.

## Resource use

- **Memory** is the hard ceiling, not agents or CPU.
- **Running:** one native build, one Sonnet test agent (single filtered runs, memory-gated), and fleet offload where offered (up to 16 remote units per pass).
- **Not running more:** additional heavy agents would only push swap (4–8.5 GB) and trigger more memory-guard holds.
- **Already used in parallel:** light work such as regression tests and audits ran on separate agents.

## Clean long-term speed improvements (additions to the earlier list)

1. **Incremental continuation instead of whole-run restarts.**
   - The playground driver should restart only the stage whose inputs changed. An unrelated `Cargo.toml` edit (a new crate elsewhere) should not throw away a renderer build two hours in.
   - Scope the restart trigger to the selected closure's manifests and lock entries.
2. **Pin the tool implementation for every long command, not only snapshot runs.**
   - Load the repo tool code once per invocation, as the snapshot route already does ("Tool code pinned for this run").
   - Edits by others then apply to the next command instead of restarting this one.
3. **A launch-only native route** (`--serve-existing`) that reuses the last published model and renderer pair with its receipts. The model is already published; only the launch is missing.
4. **A landing gate for cross-file API changes.**
   - Run a cheap `cargo check` for the changed crates' direct dependents before an edit is replicated.
   - This would have caught the missing `_renewing` function, `close-terminal` and the missing `Cargo.lock` entries before 50 machines saw them.
5. **Lockfile ownership.**
   - Have one tool path write workspace members and lock entries together, in a single atomic landing.
   - Today, manifests and lock land minutes apart and every concurrent build fails in between.
6. **Memory-aware co-scheduling.**
   - Admit a test compile only if it cannot push a running final link into a memory-guard hold.
   - Prefer offloading 5 GB links to fleet workers with headroom.
