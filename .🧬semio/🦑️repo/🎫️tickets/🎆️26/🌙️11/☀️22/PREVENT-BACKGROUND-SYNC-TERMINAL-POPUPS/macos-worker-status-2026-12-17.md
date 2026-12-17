# macOS Worker Status Service and Command History

**Status.** The worker status service and menu bar client are implemented, installed and verified on g1-server. The consolidated worker LaunchDaemon cutover is still pending, and so are Linux and the Windows service form. The ticket stays open.

**Host.** g1-server, macOS 27.3 (26C62), arm64, account `ueli` (uid 501), worktree `/Users/ueli/Documents/semio`, store `/Users/Shared/semio-store`, group g1.

## Basis

The g1-m05 handoff ZIP (`worker-status-7b807f52….zip`, 18 files) matched its manifest sha-256 for every file. Its files were placed verbatim under `👷️worker-status/` and into this ticket. No file was overwritten.

The bundle did not contain the shared gate change its `🧪️activity.test.ts` needs. The checkout's gate was version 21 and had no start or transcript records, and g1-m05 had made its change against gate source 9. The gate change was therefore implemented here against the bundle's contracts, unchanged: `🧬️activity.json` and `🧬️transcript.json`.

## What exists now

| Piece | Where |
|---|---|
| Gate lifecycle records (gate version 22): start row for admitted verbs, then an owner-only transcript, then an outcome row with the same `id`, timing, exit code and `capture`; transcript store bounded to the newest 2000 | `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` (`meshWriteTranscriptV1`, `meshGateV1`), `🟨️.d.mts` |
| Shared status implementation: activity projection (same rules as `Activity.cs`), journal tails, filters (origin, verb, outcome, time, text in the output), status snapshot, owner-only socket service (`identity`, `status`, `watch`, `transcript` with access audit, `topology`, `drain`), client supervision | `👷️worker-status/🟨️status.mjs`, `🟨️status.d.mts`, `🟨️topology.d.mts` |
| New contracts and fixture | `👷️worker-status/🧬️status.json`, `🧬️service.json`, `🧪️status.json` |
| macOS menu bar client: AppKit only, `LSUIElement`; status item, keyboard-accessible window with history (search, outcome filter, transcript view, explicit export) and topology (refresh, cancel, scope); en/de with no default; never reads the worktree | `👷️worker-status/🍎️macos/WorkerStatus.swift` |
| macOS lifecycle: build into `build/<digest>`, fixture self-test, install with automatic restore, start, status, drain, stop, rollback (swap) | `👷️worker-status/🍎️macos/🟦️.ts`, `👷️worker-status/📜️script.ts` |
| LaunchAgent `tech.semio.fleet.worker-status` rendered from the topology (part `status-definition`; graphical session only; restarted only after a failure; runs `/usr/local/bin/repo`, the identity that holds the Documents consent) | `🗺️topology/🟦️.ts` |
| Scheduling class `status: interactive` | `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🧬️schema/🔣️.json` and its test |
| Runbook section "Worker status service and command history" | `🤝️shared-worktree/README.md` |

**Why the client is a child of the service.** macOS attributes a file access to the responsible process. The service runs as the `repo` launcher, which holds the Documents consent. The client reads only the socket, so it never needs a consent of its own and never prompts. There is one launchd job per account: launchd keeps the service alive, and the service keeps the client alive.

## Verification

### Tests (`repo test-file`, Ajv as independent validator)

| File | Result |
|---|---|
| `👷️worker-status/🧪️activity.test.ts` (bundle; failed before the gate change) | 1/1 pass |
| `👷️worker-status/🧪️topology.test.ts` (bundle) | 2/2 pass |
| `👷️worker-status/🧪️status.test.ts`: Windows activity fixture through the shared projection; status fixture and transcript bytes; journal tail with a cut line, partial write, broken line and retried outcome; gate rows with `0600`/`0700` transcripts and filters; request rules equal to the schema; service identity, status, transcript audit, bad request, topology without a store, watch cancelled by close, drain; client restart with back-off, quit, headless, missing; unreadable journal | 8/8 pass |
| `👷️worker-status/🧪️lifecycle.test.ts`: agent property list (`plutil`), install, repeated install unchanged, rollback and roll-forward, drain, start, stop, failed start restored or removed, build failure, self-test failure, refused rollback | 4/4 pass |
| `🗺️topology/🧪️tests/🟦️.ts` | 73 pass, 7 fail. All failures are in preflight, from a concurrent `watchdog` check added by another session. The worker-parts and XML well-formedness tests that cover the new part pass. |
| `🕸️mesh/🧪️tests/🟦️.ts` | 40 pass, 7 fail. All failures are in `collect`/`🚨️emergency` (a lease policy field crashing, and the image-retirement budget fixture), files another session edited at 12:24. The gate versioning and journal tests pass. |
| priority test | not run: its suite needs `bazel`, which is not provisioned on this host |
| `repo typecheck` (10 touched files, no importers) | 0 errors, no declaration drift. With importers, the run hit the 600 s limit in the library project. |
| Swift client `--self-test 🧪️status.json` | exit 0; with `SEMIO_LANGUAGE=fr` exit 2 (refused) |

### Live, g1-server

| Command | Expected | Actual |
|---|---|---|
| `repo ./📜️script.ts snapshot --limit 3` | live components and history without the service | replica, build agent and mesh `running`; 8287 historical commands |
| `repo ./📜️script.ts install` | build, prove, install, answer | `installed`: service pid 13168, client pid 13173, implementation `e2f15a3ffa370aad` |
| `ps` | service under the launcher, client its child | service run by `/usr/local/bin/repo` (bun), parent 1; client parent = service |
| socket | owner only | `srw-------` in a `drwx------` folder |
| `install` again | `unchanged` | `unchanged` |
| `kill -9` of the client | restarted | client pid 13415, `restarts: 1` |
| `drain` | exit 0, held down | `last exit code = 0`, `not running`, no client |
| `start` | answers | pid 13588 |
| `rollback` without a previous pair | refused | refused |
| `install` of a changed client (`620349c5…`) | previous pair kept | `installed`, `previous: true` |
| `rollback`, `rollback` | back to `510dded1…`, forward to `620349c5…` | both `rolled-back`, client running each time |
| single instance | one job, one service, one client | 1 / 1 / 1 (`ps`) |
| other fleet jobs | untouched | `mesh`, `relay`, `replica`, `compact` keep their pids and exit codes |
| local gate install (`install-local-gate.ts`, the gate's own installer) | 21 → 22 | `{"before":21,"changed":true,"after":22}` |
| real second worker | a start, outcome and transcript for a peer command | g1-m13 `ping`: id `0317920fe389d85a6e34ba5bc8d5100d`, 5 ms, exit 0, `capture: present`; 7 captured within minutes |
| `verify-live-history.py` (independent plain-socket client) before and after `kickstart -k` | identical identity, timing and bytes | all six checks true both times; 441 stdout bytes equal to the file; service pid 14485 → 15257, client 14488 → 15262 |
| topology over the service | scope and counts | 0.02 s, observer g1-server, group g1, store available, not partial, 5 groups, 21 workers; reach causes `reachable`, `stale-entry`, `not-in-roster` and unknown |
| front app during install, restart, fresh-bundle launch, rollback | unchanged | Unchanged in every sampled launch. Once, right after the very first install, `lsappinfo front` showed "Semio Worker Status"; this was not reproducible. A launch guard now deactivates the client when it is active without a user request. |

**Topology scope.** g1 only, observed from g1-server's store. Other groups are listed as declared groups and are not observed.

## Not verified or pending

- **Visuals.** The menu bar icon, window layout, keyboard navigation and VoiceOver labels were not inspected (no screenshot taken). The client builds, runs, answers and passes its self-test.
- **Focus.** The first-launch foreground observation was not reproduced. The guard is in place, but a sign-in or reboot launch has not been observed.
- **Sign-out and reboot.** The agent's start at sign-in (`RunAtLoad`, graphical session) was not exercised. It is a LaunchAgent and does not run before sign-in.
- **Consolidated worker service (held for the approved window).** One LaunchDaemon running as the worker account with Full Disk Access, owning replica, relay, mesh, compact and the orphaned scheduler and cache. Nothing was changed; see `macos-worker-service-inventory.md`. When it lands, it hosts the same local interface, and this agent shrinks to the client.
- **Gate v22 fleet rollout.** Installed only on g1-server through the gate's installer. Other workers receive it through the normal promotion; peers still record id-less history until then.
- **History coverage.** Only the mesh gate is covered. `repo fleet run` operations and the build scheduler's workers are not yet connected. Transcripts are single JSON strings (UTF-8): arbitrary binary output, chunked streaming of large output and per-chunk offsets are not represented by the bundle's `🧬️transcript.json` and need a schema revision coordinated with the Windows work.
- **Other platforms.** The Windows client still reads the gate files directly instead of the socket (named pipe defined, not served on Windows). The Linux systemd user unit and notifications are not written. Headless `snapshot`, `transcript` and `topology` work everywhere.
- **Coordinator action for g1-m05.** `repo replica retire g1-m05 --undo` was not run. It is the coordinator's (this host's) decision and needs its own approval; publication must be verified after receive-only catch-up.

## Changed files

Created:
- `👷️worker-status/`: `🧬️status.json`, `🧬️service.json`, `🧪️status.json`, `🧪️status.test.ts`, `🧪️lifecycle.test.ts`, `🟨️status.mjs`, `🟨️status.d.mts`, `🟨️topology.d.mts`, `📜️script.ts`, `🍎️macos/WorkerStatus.swift`, `🍎️macos/🟦️.ts`
- Placed verbatim from the bundle: `👷️worker-status/` `🧬️activity.json`, `🧬️topology.json`, `🧬️transcript.json`, `🧪️activity.json`, `🧪️topology.json`, `🧪️activity.test.ts`, `🧪️topology.test.ts`, `🟨️topology.mjs`, `🪟️windows/{Activity,Program,Services,Topology}.cs`, `🪟️windows/Install.ps1`, plus this ticket's `cross-platform-worker-handoff.md`, `g1-m05-worker-restoration-2026-12-17.md`, `terminal-and-topology-recovery-2026-12-17.md`, `worker-observability-2026-12-16.md` and `worker-status-and-console-2026-12-16.md`
- Ticket: `install-local-gate.ts`, `verify-live-history.py`, this report

Modified:
- `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` (gate records, version 22)
- `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.d.mts` (new declarations, plus the previously undeclared `meshInstallLocalGateV1`)
- `🗺️topology/🟦️.ts` (status parts, session parameter of `agentOf`)
- `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🧬️schema/🔣️.json` and `🧪️tests/🪜️priority/🟦️.ts`
- `🤝️shared-worktree/README.md`

Host state outside the worktree:
- `~/Library/LaunchAgents/tech.semio.fleet.worker-status.plist`
- `~/Library/Application Support/semio/fleet/worker-status/` (client, `build/`, `previous/`, socket, `access.jsonl`)
- `~/Library/Logs/semio-fleet-worker-status.log`
- mesh gate 22 in `~/Library/Application Support/semio/fleet/mesh/`

Removal: `repo ./📜️script.ts stop` in `👷️worker-status`, then delete the plist and the folder.
