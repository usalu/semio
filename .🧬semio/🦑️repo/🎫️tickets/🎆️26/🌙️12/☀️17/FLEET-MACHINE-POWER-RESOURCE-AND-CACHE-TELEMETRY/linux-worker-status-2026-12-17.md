# Linux Worker Status Service — 2026-12-17

The headless Linux user service and all six lifecycle commands are implemented. The fake-systemctl lifecycle tests passed. On g1-m04, `machines`, `storage`, and all ten `clear-plan` calls returned results. The sandbox blocked systemd and cross-worker socket access, so the real service lifecycle and reboot acceptance remain open. Both tickets have status `open`.

## Host and service

- **Worker:** `g1-m04`, group `g1`, SteamOS 3.9.9 (Holo), Linux `7.2.15-valve1-nofrl2-1-neptune-72-g6733856ed39d`, `x86_64`, account `deck` (UID 1000), checkout `/home/deck/semio`.
- **Unit:** `semio-fleet-worker-status.service` in the account's systemd user unit directory, enabled under `default.target`. Install requests linger without a password prompt. The render pins `/usr/local/bin/repo ./📜️script.ts serve`, the checkout, and the selected language. It carries the `status` priority class, `Restart=on-failure`, `RestartSec=2`, `KillMode=mixed`, and `TimeoutStopSec=30`.
- **Identity:** No live unit PID or socket identity was available. The expected default socket is `/home/deck/.local/share/semio/fleet/worker-status/status.sock` with mode `0600` in a `0700` directory. The Linux client state is `headless`. The CLI reads remain available directly.
- **Host dependencies:** g1-m04 currently has the launcher at `~/.local/bin/repo`. `/usr/local/bin/repo` and the `deck` linger marker were absent. The prescribed launcher location needs provisioning before the live unit can start.

## Source changes and contracts

Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`:

- `🗺️topology/🟦️.ts`, `🗺️topology/🧪️tests/🟦️.ts` — Linux user-unit render and assertions, with a pinned-network fixture for the XML checks. The renderer avoids interface enumeration when given a pinned network.
- `👷️worker-status/🐧️linux/🟦️.ts`, `👷️worker-status/🧪️linux-lifecycle.test.ts` — systemd lifecycle, failed-install recovery, digest and systemd PID verification, rollback and roll-forward, and controlled drain. Linux uses the existing mesh user-bus helper.
- `👷️worker-status/📜️script.ts` — platform dispatch for lifecycle verbs.
- `👷️worker-status/💽️storage/🧪️storage.json`, `👷️worker-status/💽️storage/🧪️storage.test.ts` — reconcile fixture category rows with the published storage totals and assert the subtotals by kind.
- `👷️worker-status/🌡️resources/🧪️resources.test.ts` — make the live resource-ring oracle accept the Linux mount through `SEMIO_WORKER_STATUS_TEST_STORE`.
- `README.md` — Linux lifecycle and headless CLI runbook.

The Linux changes leave all worker-status wire schemas and the macOS lifecycle and renderer behavior unchanged. The optional freedesktop client was omitted. The status priority schema under `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🧬️schema/🔣️.json` combines the published `status: interactive` mapping with the concurrent `Class` and `Classes` definitions. The native directory barrel at `🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts` now re-exports its existing `nativeDirectoryRefreshAgeV1`, fixing a named-import startup failure in `repo`.

The local replica initially lacked the handoff and worker-status directory. The g1-server journal on `/mnt/semio-store` supplied hash-verified published contents. Recovered files were the status sources, schemas, fixtures, and tests, macOS reference files, the ticket handoffs and verifier inputs, and the required topology, mesh and priority updates. Existing files were fast-forwarded from a matching base. The one priority-schema divergence was combined as described above. No macOS deployment was performed. The recovered worktree gate was version 23, which passed the version-22 journal contract test. The installed v21 gate on g1-m04 was left at v21 because the live verification session could not be established.

The Linux transcript verifier is [verify-linux-history.py](verify-linux-history.py). It pins the command ID across the two reads, compares stdout and stderr independently against the stored transcript, and compares transcript SHA-256, history row, implementation identity, and timing across a changed service PID.

## Linux test results

`repo test-file` was attempted through MCP and the CLI. Fleet admission did not reach a worker. The CLI could not complete its workspace test route because source snapshots require a read-only host-cache location and Vitest configuration loading stopped. Tests below used the already-installed Bun 1.4.2 runtime. Ajv validated the shared fixtures, the live resources test compared a g1 metrics ring with an independent whole-file decoder, and the XML test used Python's XML parser.

| Suite | Result |
| --- | --- |
| Linux lifecycle | 3 pass, 38 assertions. Covers unavailable bus, install, reinstall, draining and drain timeout, start, stop, rollback refusal, rollback and roll-forward, older implementation on rollback, failed rollback recovery, failed install restore and first-install removal. |
| Shared status | 6 pass, 2 blocked by `listen(2)` returning `EPERM` on Unix sockets. |
| Activity / topology projection / machines | 1 / 2 / 3 pass. |
| Outlet power / resources / storage | 5 / 7 / 6 pass. The resource oracle ran against the live g1 store. |
| macOS lifecycle with fake platform ports | 4 pass. |
| Provisioning topology | 72 pass, 9 fail. The new Linux unit assertion and the existing XML and section check passed. The other failures are in live TCP reachability, empty-checkout provisioning, and preflight. |
| TypeScript | The native compiler passed the strict targeted check for the Linux adapter, CLI and lifecycle tests. The `repo typecheck` attempt was cancelled after repeated workspace snapshot promotion. |
| `systemd-analyze --user verify` | Ran against the rendered unit on systemd 261. Exit 1 while the verifier was setting `SO_PASSRIGHTS` and `SO_PASSCRED`. Independent systemd verification remains outstanding. |

## Real host observations

| Command | Expected | Actual |
| --- | --- | --- |
| `SEMIO_LANGUAGE=en repo ./📜️script.ts install` | Enable linger, load one unit, verify its implementation digest and PID | Exit 1. `loginctl` could not connect to the system bus, `Operation not permitted`. Unit installation did not proceed. |
| `SEMIO_LANGUAGE=en repo ./📜️script.ts status` | Report one service PID, one socket, `client.state: headless` | Exit 1 with `action: failed`, `loaded: false` and null identity. `systemctl --user` could not connect to the user bus. |
| `SEMIO_LANGUAGE=en repo ./📜️script.ts machines` | Return g1-m04 CPU, memory, disk and observed outlet power | Exit 0, observer `g1-m04`, `partial: false`, 21 machines and 23 outlets. g1-m04 reported 12 cores at 82.8% busy, 10,114,564,096 of 16,617,832,448 memory bytes used, 8,293,007,360 of 8,309,239,808 disk bytes free, and `shellyplugmg3-b81f3f53aa58` channel 0 on at 77.2 W. Values are the store's observations sampled at the command time. |
| `SEMIO_LANGUAGE=en repo ./📜️script.ts storage` | Return the storage census and complete target catalogue | Exit 0 with `storage` and ten `targets`. |
| `SEMIO_LANGUAGE=en repo ./📜️script.ts clear-plan <target>` | Return one dry plan per target | All ten returned exit 0. No `clear` command was run. |

| Dry-run target | Reported bytes | Exact |
| --- | ---: | --- |
| `run-logs` | 18,823,585,792 | yes |
| `entry-code` | 50,040,832 | yes |
| `rebuildable-caches` | 56,664,064 | yes |
| `build-views` | 0 | yes |
| `retained-births` | 65,400,406,016 | no |
| `build-images` | 0 | no |
| `worktree-cache` | 167,413,489,664 | no |
| `build-outputs` | 14,203,023,360 | yes |
| `dependency-generations` | 0 | yes |
| `repository-caches` | 0 | yes |

## Remaining live acceptance

The native SSH attempt to g1-server returned `socket: Operation not permitted`. `repo fleet run --on=g1-m04 --seconds=8 doctor` returned exit 2 because the fleet store did not answer through that command. The NFS mount remained readable. The following checks require a host session with the system and user buses and mesh connectivity:

1. Install the service with `SEMIO_LANGUAGE=en repo ./📜️script.ts install`, check `status`, and confirm one user unit, one matching PID, private socket permissions, and `headless` identity. Run the existing `install-local-gate.ts` from the November 22 ticket through `repo` to install the published gate.
2. From g1-server, run `SEMIO_LANGUAGE=en repo "$HOME/Library/Application Support/semio/fleet/mesh/mesh.mjs" call g1-m04 ping`. On g1-m04, take the command ID from `snapshot --peer g1-server --verb ping`. Run `python3 verify-linux-history.py "$id"` into a file under the ticket's generated directory, run `systemctl --user restart semio-fleet-worker-status.service`, then run `python3 verify-linux-history.py "$id" --before "$before"`. Expect the independent verifier to confirm the same transcript bytes, row, identity and timing across two service PIDs.
3. Run a live drain and confirm clean exit and no failure restart. Start it, repeat install, check no-previous rollback refusal, install a changed definition, roll back and forward, then exercise stop and start. Client-kill verification does not apply to a headless installation.
4. Check linger, reboot, and observe the enabled unit running before the `deck` login session exists. No reboot or logout was performed in this session.
