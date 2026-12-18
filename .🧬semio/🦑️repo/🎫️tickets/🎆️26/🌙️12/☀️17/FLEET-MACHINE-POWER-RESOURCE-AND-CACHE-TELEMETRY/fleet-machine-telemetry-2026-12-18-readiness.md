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
