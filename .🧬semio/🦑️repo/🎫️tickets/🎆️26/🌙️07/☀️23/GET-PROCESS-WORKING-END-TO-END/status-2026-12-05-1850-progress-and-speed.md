# Process End-to-End Progress and Development Speed · 2026-12-05 18:50 CET

## Where things stand

The host was rebooted about 14:30 (uptime 4 h 17 min). Since then the host is healthy: load ~5, 51 GiB free disk, 82 % free memory, no process stuck in uninterruptible state, no cache image mounted under `~/Documents`.

The cache-image relocation landed: the repo state lives in `~/Library/Caches/semio/state/3f08bbea` and `repo --version` runs at once. What is left is the dependency store. `node_modules` was a link to a generation that does not exist after the reboot. The link was removed, and then `repo dependencies sync --all` failed with "Confined bounded declared provider link required". An agent is fixing that at the root, so the sync heals itself after a state relocation.

The reboot also ended every background agent of this session. Their partial work is in the source tree and in the ticket reports, but no agent was running between the reboot and 18:50. **The machine was idle for about four hours.** That is the largest loss of the day, and it is a process gap, not a technical one (see the improvements below).

## Progress against the acceptance gates

| Gate | State |
| --- | --- |
| V11 publication | Done: five components published and activated |
| `rust:bridge` | Passed (direct cargo) |
| Demonstrator descriptor | Regenerated and fresh |
| Document-size limit | Code landed; host, plugin, viewer and kernel suites not run yet |
| Cold laws | Code landed (cache-first precompile, multiplier 48 → 16); not measured |
| Stdio STEP crate size | Back under its boundary (241,517 of 262,144 bytes) |
| STEP round trip keeps the cut | Root cause open; writer and export path read correct |
| Other rust gates (ext-*, catalog oracle, shared operations, process3d, hub, hub descriptor) | Not run since the fixes |
| ts gates (`process-js:test`, typecheck) | Not run since the fixes |
| semio-os-mcp | Corrupt signature detected; republish pending (the `semio` MCP server still fails to connect) |
| Process3D dev server | Editor verified in the browser earlier; needs one clean build after the reboot |
| V12 rebuild and browser acceptance (Firefox light/heavy, mounted Viewer, Chromium, cold) | Waits for every gate above |

## Expected finish

- Dependencies synced and `repo run` working: within about 30 minutes.
- Native and ts gates with fixes: about 2 to 3 hours. The rust gates are serialized by the one-7-GB-cargo rule, which sets the pace.
- STEP root cause: unknown until it is reproduced in a test; budget 2 hours in parallel with the gates.
- V12 rebuild plus the browser acceptance: about 2 hours after the gates are green.
- End to end: tonight or early tomorrow (2026-12-06), unless the host wedges again.

## Problems faced and what was fixed

| Problem | Fix |
| --- | --- |
| Every exec from cache images under `~/Documents` hung (macOS privacy protection) | State moves to `~/Library/Caches/semio/state/<hash>`; exec probe fails fast with an en/de message |
| Remounting live wedged the kernel's disk arbitration | Reboot; the relocation now happens before images mount |
| Graph host spinning for 2.6 h | Stale predecessor reaped after 60 s without progress; launchd boot guard |
| Broker livelock and head-of-line blocking | Fair backfill with a 300 s starvation window |
| semio-os-mcp killed at exec (exit 137) | Zeroed signature after ENOSPC detected; publication fsynced and verified before rename |
| Oversize documents crashed loading | Host limit derived from the store; typed refusal before load |
| Cold-law admission booked 13.8 GiB | Cache-first precompile, smaller multiplier |
| Firefox 161 start page broke the BiDi gates | Blank start page by preference |
| Disk dropped to 9 GiB | Pruned the native build directory |
| Runaway process at 820 % CPU | SIGSTOP then SIGKILL |

## Anticipated next problems

- The dependency sync may need to rebuild the toolchain image `t`. That is a few GiB and some minutes, not a blocker.
- The first cargo build after the reboot is cold. Expect the slowest gate run of the day.
- V12 needs a source holder that outlives its controllers, or the held snapshot is lost again as V11's was.
- The STEP cut may be lost on read (solid restore falls back to a unit box), not on write. The fix may touch the shared stdio STEP crate.

## Use of resources

Before the wedge, up to eight agents ran at once (gates, STEP, cold laws, document size, MCP, graph-slice memory, migration, ts gates). Memory and the one-cargo rule set the limit, not the number of agents. After the reboot, nothing ran for four hours. From now on: one Sonnet agent runs the serialized rust gates, one runs the ts gates, one works on STEP, and a Haiku agent runs the semio-os-mcp republish probe. That keeps CPU busy without breaking the one-7-GB-cargo rule.

## Clean long-term improvements for development speed

1. **Survive a reboot without a human.** Persist an agent work queue in the ticket (`queue.json`: gate, owner, state, last log). A `launchd` agent resumes it at login. Today a reboot loses all agent context and the machine sits idle.
2. **No executable state under protected folders.** Repo state always lives in `~/Library/Caches/semio` (macOS), `%LOCALAPPDATA%` (Windows) and `$XDG_CACHE_HOME` (Linux), whatever the checkout path. The exec probe runs in `repo doctor` and at launcher start.
3. **Self-healing dependency store.** When `node_modules` points to a missing generation, the launcher resyncs by itself. It should not print a manual recipe. CLAUDE.md demands zero-touch.
4. **One acceptance command with a machine-readable verdict.** `repo acceptance <plugin>` runs gates as a dependency graph, resumes from the last green gate, and writes one JSONL verdict per gate. Ticket scripts like `acceptance.sh` and `v11-gate-status.sh` become schema-owned targets.
5. **Capacity from measurement, not guesses.** Every gate records its peak RSS and wall time in the capacity ledger. Admission books from the learned peak, so the one-cargo rule becomes a computed limit instead of a fixed one.
6. **Shared remote build cache.** The shared work fleet (`/Volumes/semio-store`) should hold content-addressed cargo, wasm and bun outputs, so that a cold build after a reboot downloads instead of compiling.
7. **Smaller crates with fixture tests in their own targets.** This is already done for stdio STEP. A lint should fail any crate near its size boundary before it slows every rebuild.
8. **Watchdogs that act.** The stall watchdog, warden and graph-host liveness should kill and restart a stuck process with a typed reason, instead of leaving it to an agent to find hours later.
9. **Fail fast and visibly.** Every repo command prints a first line within one second, and has a deadline that ends in a typed error. Silent hangs cost the most agent time today.
10. **Agent briefs from templates.** A ticket-level brief template carries the memory rules (Firefox gating, cargo serialization, do not delete `🗑️generated`), so every new agent starts with them.
