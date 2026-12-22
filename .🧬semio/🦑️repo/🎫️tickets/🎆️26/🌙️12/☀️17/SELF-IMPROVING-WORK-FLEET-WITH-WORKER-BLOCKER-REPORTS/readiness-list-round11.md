# 🩺️ Readiness list after the hub came back (round 11, 12-21 ~13:20–13:35)

Read-only through the gate (`fleet mesh call … status|log`) and the fleet store on the hub, except the `collect` on m14. Each cause has its own blocker.

## m01: readiness loop not running → g1-server-1206 (blocking)

- `origins/g1-m01/ready.json` shows supervisor 61779, state `waiting`, stage native 1/5, last written 12-17 03:46Z (6275 min ago). On 12-17 03:42:52Z the supervisor ended its own stage with `cancel`. Its fault was: `Signal SIGTERM to -68792 refused (send-failed)`. No role has written since.
- Healer g1-m16 ran `restart-ready` at 12-21 01:41Z. It ended agent 28334, and agent 70412 started. `meshReadyStartedV1` found no ` ready scheduling:` line in the last 64 KB of the agent log, so the healer stored `roles-off` in `fleet/heal/loop/g1-m01.json`: operator only, asked again after 1440 min.
- The "roles off" verdict is an inference from a missing log line, not a reading of `SEMIO_READY=off`. Other things look the same: an agent from older code without the priority line, a role blocked before its marker, or a crash.
- The gate's view of the agent log is useless here. A reconnect line every 5 s ("Scheduler answered 503") fills the 32 KB tail. The one other line in it says the agent's hand-over has been pending for 244 min and the new process never listens.
- The daemon is alive (boot 56, converged with the fleet). Disk is 21.3 GB free, below the 25.7 GB floor.
- Proposed fix: the agent writes a typed role-start record (started / switched off with the switch / failed with the reason). The healer and the gate read that record instead of a log tail. The reconnect lines get a rate limit.
- Next step (a write action): run `restart-ready` on m01 once the hub's sidecars are steady. If no role starts, read the agent's service environment on the machine.

## m11 and m18: worker-status service fails → g1-server-1205 (blocking, one shared cause, fix prepared)

- Both logs show the same error. The new service exits with code 2: the agent log says `Unknown command "/usr/local/bin/repo"`, and `status.sock` is never bound. The stage then puts the previous service back (`restored`) and fails again (runs=26 and 27).
- Cause:
  - The topology renders the service's program arguments as `hostProgramV1([REPO, script, "serve", …])`, which is `[consent host, /usr/local/bin/repo, script, serve, …]`.
  - `withWorkerStatusProgramV1` then replaces the **first** argument, which is the consent host, with the chosen repo program.
  - The result is `[launcher repo, /usr/local/bin/repo, script, …]`. It also drops the consent host.
- I reproduced it with the live functions: `worker-status/repro.ts`.
- The fix, `scratchpad/worker-status-program/` (one batch, 3 files, no Rust):
  - It replaces the first argument equal to the declared link `WORKER_STATUS_LINK_V1` inside the program arguments and keeps everything in front of it.
  - New vectors cover a host program in front, the link appearing outside the program arguments, and a program path containing `$`.
  - The Python oracle is rewritten the same way.
  - `🧪️lifecycle.test.ts`: before 8 pass / 5 fail, after 11 / 2. The live test was already red because of this bug. Both remaining failures fail before the change too:
    - `during-silence`;
    - a refusal text cut at 160 characters, which hides the long scratch path.
  - The strict parse check is ok.
- It lands in the window, after the 39 batches. It shares no file with the other sets.

## m12 and m20: green unrestorable → g1-server-1207 (blocking; this is window item 1)

- Both workers rejected green generations `41db3ec74b40` and `2886ec299c05` (published by g1-server, binary fb1d489bee6b) with "payload does not satisfy the machine signing requirement" (`verifyArtifact`). With no usable generation and a live tree that could not be promoted, the install ends `unrestorable`.
- Why the live tree could not be promoted:
  - m12: the tooling publication did not get 2048 MB of memory in 300 s. It is still waiting for memory: 13892 s, behind the worker-status serve.
  - m20 (at 09:28): `embedding/🟦️.ts` imported `readRegularSourceV1` before `offload/paths` exported it. The export is in the live tree now, and m20's current attempt is promoting its kernels again.
- The missing promoted, trusted green generation is **item 1 of the window**: adoption of the promoted green generation under the narrow server trust rule.

## m14: disk → collect done; g1-server-1208 for the failed class

- Collect request 906d65b0ace5 (227 s) freed **1.98 GB**:
  - overlays: 992 MB (`st-agent-8eb32b`, aged);
  - cache images: 990 MB, taking host free space from 21.18 to 22.17 GB.
- The other classes freed 0. Leaked processes kept 8 trees of about 5 GB (kind-kept).
- The `unit-cache` class failed: "Native Cargo collection failed with exit code 1" while `build:implementation-source` was running.
- m14 then got past repo-mcp. It now works in stage worker-status, which will hit g1-server-1205 until the fix lands.

## Scheduler and offload proof

- The scheduler has answered since 12:24Z (14 workers registered, gRPC ok).
- Fully ready right now: only m02 and m16. m13 and m15 are degraded.
- The proof waits for a third worker that is ready without a refresh.

## Correction m01 (12:36Z) and set 40 timing

- I ran `restart-ready` on m01 at 12:33:43Z. The gate reported "failed" because no agent lived 30 s after the old one ended, but the daemon started a new agent 1 min 43 s later (12:35:48Z). The new agent logs: `ready role switched off by SEMIO_READY=off in the service environment`. `SEMIO_GRAPH_SERVER` and `SEMIO_OWNER_POOL` are also off. **The healer's `roles-off` was correct.**
- No code writes these switches. m01 is the workstation, so they are most likely set on purpose. Switching them back on is the user's decision. Until then m01 cannot be the third worker of the offload proof.
- I added a correction note to g1-server-1206. Two parts remain:
  - The verdict comes from a log line. why-not-ready says "loop not running" where it should say "switched off".
  - The gate's 30 s confirmation is shorter than the daemon's sidecar restart, which took about 2 min.
  - Planned window batch: a typed role-state record written by the agent and read by the gate, the healer and why-not-ready, with a test.
- Set 40 takes effect without an install. The worker-status stage runs `👷️worker-status/📜️script.ts install` from the live tree on every attempt (m11: fallback null) and renders the plist again each time. The coordinator decided: land it early with `--one` once the sibling has confirmed. Base check against live at 12:36Z: 0 drift.
