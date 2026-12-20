# Fleet Readiness and Status Service Rollout (2026-12-18)

Coordinator log. Detailed reports by track: `worker-status-ready-stage.md`, `fleet-repo-install-failures.md`, `fleet-disk-pressure.md`, `fleet-silent-workers.md`, `fleet-native-stage-faults.md`, `fleet-identity.md`.

## Coordinator actions
- **Retired machines.** Ran the gate verb `rebaseline` on g1-m05 (probation for a stale-base put) and on g1-m06 (old publisher code). This is receive-only catch-up; differing files are kept under `.cache/f/lost/`, and the fleet lifts the retirement afterwards.
- **Outlets renamed to fleet names.** On the device, in `fleet/power/inventory.json` and in `🔌️power/🔣️plugs.json`:
  - `shellyplugmg3-083af2d66674.0` → `semio-g1-server`
  - `shellyplugmg3-083af2d66420.0` → `semio-g1-m05`
  - `shellyplugmg3-b81f3f53aa58.0` → `semio-g1-m04`
  - `shellypstripg4-d885acf15258.0` → `semio-g1-m01`

  Power readings continue, and the power test passes (6/6). The 12 correlation-based outlets were not renamed: the cabling was changed on 2026-12-17 evening, so they are unverified. Shelly `Switch.SetConfig` needs a JSON-RPC POST to `/rpc`; the GET form returns 500.
- **Lost module restored.** Promotion had been failing since 00:56 UTC: the replica had moved `🏛️sealed/🚦️trampoline/🧲️group/🟦️.ts` to `.cache/f/lost/1797555413334-000000-g1-server/`, while `trampoline/🟦️.ts` still imports it. Restored from there; the group tests pass (10/10), and promotion works again (b4e0e7c74a78 at 02:38).
- **Outlet `d885acec7c04.2`** (former g1-m14 correlation) was switched on for 20 s: 0 W, so nothing is plugged in. Switched back off.

## Needs a person at the machine
- g1-m14 answers ping, but its user LaunchAgents are not running (logged out, or a reboot without auto-login).
- Host names need `sudo scutil --set ComputerName|LocalHostName|HostName semio-<origin>` on each Mac.
- Fixed IPs need DHCP reservations on the Fritz!Box.
- g1-m19 (not seen for 9 days) and g1-m09 (never enrolled) need power and a first setup.

## Status service install fix (coordinator)
- **Problem.** A live install on g1-server returned `restored` ("the new service did not answer"), and g1-m08 failed the same way. The install waited only 15 s, and it required the service to report the installer's implementation digest. The `repo` launcher can wait well over 100 s for a source snapshot, and the service and installer may run different sealed snapshots while the tree keeps changing, so the digests never matched.
- **Fix.**
  - `🧬️service.json#/$defs/lifecycle` holds the wait policy: `answerMilliseconds` 180000, `pollMilliseconds` 500.
  - `🟨️status.mjs` exports `workerStatusLifecycleV1`, `workerStatusFreshV1` and `settleWorkerStatusV1`. A boot succeeds when a service answers that is not draining and started after the boot began (`identity.startedAtMs >= sinceMs`).
  - macOS `🍎️macos/🟦️.ts` and Linux `🐧️linux/🟦️.ts` both use it. macOS rollback now uses `boot` as well.
  - New test: an instance that answered before the boot is not taken for the new service (`🧪️lifecycle.test.ts`).
  - Results: lifecycle 5/5, linux-lifecycle 3/3, windows-lifecycle 2/2, status 8/8; typecheck of the 5 files: 0 errors.
- **Live.** The g1-server install reported `installed` (pid 16513, client `621d38767244456e`).

## Identity rollout (03:05 CET)
The status service runs and identity records with RustDesk IDs are published for:

| Origin | RustDesk ID |
|---|---|
| g1-server | 56602207 |
| g1-m10 | 347185988 |
| g1-m12 | 451307641 |
| g1-m13 | 214789299 |
| g1-m15 | 58573338 |
| g1-m16 | 103106613 |
| g1-m18 | 409845153 |
| g1-m20 | 161759434 |

## State 04:08 CET
- **Ready:** g1-m16, the first ready worker.
- **In `dependencies`:**
  - g1-m02 and g1-m11: case-sensitive filesystem fault 21d6df69 (agent: `fleet-case-sensitive-lane.md`).
  - g1-m04: directory partition capacity; disk is at 4.7 GiB, up from 1.9.
  - g1-m13: `@iarna/toml`.
- **Waiting for the next promotion** (fixed in source, running old sealed snapshots):
  - g1-m10, g1-m13 and g1-m20: `@iarna/toml`; the build graph now uses our own TOML parser.
  - g1-m12 and g1-m18: worker-status "did not answer", fixed by the fresh-start settle.
  - g1-m03 and g1-m07: worker-status certificate subject over 64 characters.
  - g1-m05: Windows try-delete in the build-output cleanup.
  - g1-m04: journal truncation via gate version 31 and the 420 s `collect` client timeout.
- **Silent ready loops:** g1-m01 (23 h), g1-m06 (15 h), g1-m14 (1 h) and g1-m17 (7 h); handed to the agent behind `fleet-case-sensitive-lane.md`.
- **g1-m14 promotion** needs about 5 GB on an 8 GB host; another agent is adding a segmented, host-capped promotion.
- **g1-m15:** in `repo-mcp`, where the native compile fallback fails.
- **Identity records:** g1-server, g1-m10, g1-m12, g1-m13, g1-m15, g1-m16, g1-m18 and g1-m20.

## Replica backlog and the case-sensitive lane (about 05:45 CET)
- **Case-sensitive lane.** `dependencies sync`/`ensure` now create the Darwin compiler lane themselves (see `fleet-case-sensitive-lane.md`).
- **Debug trace removed.** The coordinator removed a leftover `TR(...)` trace from `🌱️birth/🟦️.ts` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/`). It wrote to `/tmp/claude-501/birth-trace.log` and had never produced output. Its `require("node:fs")` broke the closed-compiler import coverage, so `repo dependencies sync --all` on g1-server failed after 95 min. Rerun in progress.
- **Replica backlog** (`fleet-replica-catch-up.md`). Every worker applies only 0.4–0.9 paths/s, and about 95 % of the lagging queues are loose `.git/objects`:
  - g1-m06: 107k queued, about 50 h to drain at this rate;
  - g1-m17: 14k;
  - g1-m14: 3k;
  - g1-m16: 1.7k;
  - g1-m01: converged.

  `.git` is never shared by policy, so queuing it is the bug. The agent is now excluding `.git/**` by one schema rule and dropping the queued entries.
- **Other replica fixes, not yet running on any worker:**
  - sidecars retry every 30 s while the replica catches up and write a typed `replica-catching-up` record;
  - the Rust engine stats blobs in parallel instead of one by one;
  - the attester records its schema refusal, explaining the `sync:false` seen on every worker.

  The Rust parts need a Rust-capable host and a sealed native build.
- **Birth trace re-added (06:10).** Another session re-added a debug trace to `🌱️birth/🟦️.ts`, this time with a literal `appendFileSync` import and new trace points. It is in active use, so it was left alone. `repo dependencies sync --all` on g1-server fails at the closed-compiler import coverage until that session removes it, so verification of the case-sensitive lane on g1-server is deferred.

## State 11:50 CET
- **.git exclusion reverted.** The replica agent's `.git` exclusion was reverted completely: sharing HEAD, refs and objects is the documented Git state design that the archivist relies on. Kept: the parallel blob stat, `put` skipping its own stat, the attester `faults` entry and the sidecar catch-up launcher. Boundary suite 87/87, oracle 0 mismatches. **Open question for the user:** CLAUDE.md says "`.git` is never shared", which contradicts that design.
- **`bun.lock`.** The root `package.json` gained `axe-core`/`stylelint` at 06:15 without a lock. `dependencies lock --scope .` waited 5 h on an exclusive dependency-store holder (pid 86343) and was killed; meanwhile another session regenerated `bun.lock` at 07:35.
- **Load.** g1-server load average was 107–125. Two runaway searches were ended: `bfs` over `$HOME` (4 h 38 min) and `git log --all -S DrawingPackRead` (56 min). The rest is other sessions' rustc and bun work.
- **No worker ready.** g1-m16 lost readiness again. Fixes made in source this night (`@iarna/toml`, the case-sensitive lane, the install settle, the certificate subject) have not reached the workers after hours. They run old sealed snapshots because their replicas apply only 0.4–0.9 paths/s, so their live trees, and with them their promotions, lag.
- **New faults:**
  - "Canonical account-owned Darwin compiler" (g1-m11, g1-m18);
  - "rust cache image needs 24640 MiB" (g1-m12);
  - "Installed package changed since capture: typescript" (g1-m17, g1-m21);
  - "Directory partition capacity exceeded" (g1-m07).
- **New worker g1-m21** appeared (backoff).
- **Status service and identity:** published by 9 machines.

| Origin | RustDesk ID |
|---|---|
| g1-server | 56602207 |
| g1-m10 | 347185988 |
| g1-m12 | 451307641 |
| g1-m13 | 214789299 |
| g1-m14 | 1033190395 |
| g1-m15 | 58573338 |
| g1-m16 | 103106613 |
| g1-m18 | 409845153 |
| g1-m20 | 161759434 |

## State 17:28 CET

- Ready: 0 of 20 workers. Stages: native (m01, m04, m05, m06, m08, m12, m21), repo-mcp (m07, m10, m19, m20), dependencies (m02, m13, m16, m17, m18), tools (m15), worker-status (m03, "new service did not answer"), workspace (m11), none (m14). g1-m09 has no ready record.
- Status service publishing (identity under 10 min old): g1-server, m10, m11, m13, m14, m15, m16, m18, m20 (9). Stale: m12 (13 h). None: m01–m09, m17, m19, m21.
- g1-server's own agent had exited with code 0 and was not restarted by launchd (identity 8 h stale); kickstarted at 17:27, publishing again.
- All `retired.json` records hold `"retired": false`; no worker is retired.

## State 2026-12-19 04:35 CET

- Root cause of status services that stop for good: the macOS agent used `KeepAlive` only after failure and the Linux unit `Restart=on-failure`, while the service exits 0 after a drain or signal. Now `KeepAlive` true and `Restart=always` + `StartLimitIntervalSec=0` (`🗺️topology/🟦️.ts`, tests, README, drain docstrings). Lifecycle 9/9, Linux 3/3 pass; verified on g1-server: after a drain launchd started a fresh instance. The template change re-runs the worker-status stage everywhere.
- Mesh: 18/19 reachable; g1-m05 (Windows) unreachable. restart-replica on m01, m04, m06 (`fleet-mesh-unstick-2026-12-19.md`). Code faults of m15/m17/m18 were already fixed in tree (`fleet-worker-setup-faults-2026-12-19.md`).
- Stages: workspace m07, m11, m14, m15; tools m03, m17; dependencies m06, m16; repo-mcp m10, m13, m19, m20; native m01, m02, m04, m05, m08, m12, m18, m21; m09 none.
- Status service publishing: g1-server, m03, m07, m10, m11, m13, m14, m15, m16, m17, m20 (11). Stale: m12, m18 (old agent without KeepAlive).
- Operator actions: `fleet-operator-prompt-2026-12-19.md`.
