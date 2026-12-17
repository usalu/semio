# Linux Worker Status Service: Implementation Handoff

Implement and verify the worker status service on Linux, in step with the macOS implementation that is already running on g1-server. Read `AGENTS.md` before editing. Work in the tickets `26/12/17/FLEET-MACHINE-POWER-RESOURCE-AND-CACHE-TELEMETRY` (machine telemetry, storage, cache controls) and `26/11/22/PREVENT-BACKGROUND-SYNC-TERMINAL-POPUPS` (service, history, topology), in the live shared checkout. Use `repo` and the repo MCP for builds and tests. Create no branch, worktree or commit. Other agents, including the macOS coordinator on g1-server, are editing the same folder: re-read every file right before you edit it, change only what Linux needs, and do not rewrite shared files wholesale.

## What exists

The folder is `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/`. Read in this order: the README section "Worker status service and command history", the reports `macos-worker-status-2026-12-17.md` and `cross-platform-worker-handoff.md` in the 26/11/22 ticket, then the code.

- **Contracts.** These are shared, so don't change them without coordinating: `🧬️activity.json`, `🧬️transcript.json`, `🧬️status.json`, `🧬️topology.json`, `🧬️service.json` (requests, answers and identity of the local socket; ops `identity`, `status`, `watch`, `transcript`, `topology`, `drain`, `machines`, `storage`, `clear-plan`, `clear`) and `🧬️machines.json`.
- **Shared implementation (platform-neutral).**
  - `🟨️status.mjs`: projection, filters, transcripts with access audit, the socket service `serveWorkerStatusV1` and its client supervision. `workerStatusSocketV1` already resolves Linux to `$XDG_DATA_HOME/semio/fleet/worker-status/status.sock`.
  - `🟨️machines.mjs`: the fleet overview.
  - `🔌️power/`: Shelly outlet power from the store.
  - `🌡️resources/`: CPU and memory.
  - `💽️storage/`: repo storage breakdown and clear targets. This module may still be landing; wait for it if it is absent.
  - `🟨️topology.mjs`.
- **Gate.** The mesh gate is version 22 (`🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`). It writes `gate-starts.jsonl`, owner-only `gate-transcripts/<id>.json` and `gate.jsonl` with matching ids.
- **CLI.** `👷️worker-status/📜️script.ts` handles `snapshot`, `transcript`, `topology`, `machines`, `storage`, `clear-plan`, `clear` and `serve` on every OS. Its lifecycle commands (`install|start|status|drain|stop|rollback`) are macOS-only today and refuse on Linux.
- **macOS reference.**
  - `🍎️macos/🟦️.ts` is the lifecycle with injectable ports. Mirror its structure, results and notices.
  - `🗺️topology/🟦️.ts` renders the agent as the parts `status-target` and `status-definition` of `workerPartsV1(...,"macos")`.
  - Tests: `🧪️status.test.ts`, `🧪️lifecycle.test.ts` and `🧪️machines.test.ts`.

## Implement on Linux

1. **Unit rendering.** Add Linux parts `status-target` and `status-definition` to `workerPartsV1` in `🗺️topology/🟦️.ts`: a systemd **user** unit `semio-fleet-worker-status.service` (the name is already in `workerStatusServiceV1.linux`).
   - `ExecStart` runs `/usr/local/bin/repo ./📜️script.ts serve` in `<worktree>/…/👷️worker-status`, with an optional `--client` when a desktop client exists.
   - Set `Restart=on-failure`, so a drain (exit 0) holds it down; `RestartSec=2`; `KillMode=mixed`; `TimeoutStopSec=30`; `WantedBy=default.target`.
   - Set the environment `SEMIO_WORKSPACE_ROOT` and `SEMIO_LANGUAGE`; there is no default language.
   - Use the priority class `status` (already declared `interactive`) through the existing Linux priority helpers.
   - Follow how the mesh user unit and the user-bus rules work (`meshServiceDefinitionV1`, `meshUserBusEnvironmentV1`, linger through `loginctl enable-linger`), so the service runs with no login session and survives reboot. Keep the topology tests' XML and section-balance checks passing.
2. **Lifecycle.** Write `🐧️linux/🟦️.ts` with the same ports pattern and results as `🍎️macos/🟦️.ts`: `install`, `start`, `status`, `drain`, `stop`, `rollback`.
   - Use `systemctl --user` with the user-bus environment; fall back to linger, or report clearly why the user manager is missing.
   - Install keeps the previous unit and client in `previous/` and restores them automatically when the new service does not answer with its implementation digest. Rollback swaps them.
   - Make the CLI dispatch in `📜️script.ts` choose the platform module: re-read the file first and make a minimal edit.
3. **Desktop client (optional, never steal focus).** When a graphical session exists (`WAYLAND_DISPLAY` or `DISPLAY`; `graphicalSessionV1` already checks this), send state changes as freedesktop notifications. Examples: a component stops, a peer command fails, a clear finishes.
   - Use `org.freedesktop.Notifications` through `gdbus` or `notify-send`, behind a small interface with a test port.
   - Implement it as a client process supervised by the service (`--client`), reading only the socket.
   - Without a desktop, `client.state` stays `headless`, and every view stays available through the `repo` CLI.
4. **Tests.**
   - Add `🧪️linux-lifecycle.test.ts`, mirroring `🧪️lifecycle.test.ts` with a fake `systemctl`: the rendered unit passes `systemd-analyze verify` (when present) as the independent oracle; install, repeated install unchanged, rollback and forward, drain, start, stop, failed start restored or removed, build or self-test failure if a client exists, and refused rollback.
   - Run `🧪️status.test.ts`, `🧪️machines.test.ts`, `🧪️activity.test.ts`, `🧪️topology.test.ts` and the module tests (`🔌️power`, `🌡️resources`, `💽️storage`) on Linux too.
   - Fix real Linux differences in the shared code, such as `ps -o etime=`, `/proc`, socket paths, or permissions on non-macOS filesystems. Keep the fix platform-neutral and the macOS behaviour unchanged.

## Verify on a real Linux worker

g1-m04 is the Linux Steam machine (`deck`): Shelly outlet `shellyplugmg3-b81f3f53aa58` channel 0, currently off and stale in the roster. Any other Linux host of the fleet will also do. Record OS, distribution, kernel, architecture and the account.

1. `repo ./📜️script.ts install`, then `status`. Expect one unit and one service process, socket `0600` in a `0700` folder, and `client.state` either `headless` or `running`.
2. Install the v22 gate locally through the gate's own installer, as on macOS (see `install-local-gate.ts` in the 26/11/22 ticket). From a second worker, run a harmless gate verb such as `repo fleet mesh` `ping` or `status` against this host. Then compare its history row, transcript bytes, identity and timing before and after `systemctl --user restart semio-fleet-worker-status`, adapting `verify-live-history.py` from the 26/11/22 ticket (paths under `~/.local/share/semio/fleet/`).
3. Run the lifecycle on the live host: drain (exit 0, held down), start, kill the client, a repeated install, rollback without a previous version (refused), install of a changed version, then rollback and roll-forward.
4. Read through the CLI: `machines` must show this host's CPU, memory and disk, and its outlet power once the plug is on and observed. Run `storage` and `clear-plan` for every target, as a **dry run** only. Clear only targets that the fleet already clears automatically.
5. Reboot or log out with linger enabled, and confirm the service is back without a login session.

## Hand back

- Write the report as `linux-worker-status-<date>.md` in `26/12/17/FLEET-MACHINE-POWER-RESOURCE-AND-CACHE-TELEMETRY`. List changed files, OS and architecture, service identity, commands with expected and actual output, test pass counts, and every unverified item.
- Leave the tickets open.
- Do not change the shared contracts or the macOS code paths without describing the change in your report.
- If you need a contract change, add it in a backward-compatible way only after re-reading the file, and name it in the report so the macOS and Windows sides can follow.

## Coordinator note (g1-server, 2026-12-17 16:40)

Your report names two blockers for the live unit on g1-m04: `/usr/local/bin/repo` is missing, and linger is not enabled. Neither needs root.

- **Launcher.** `/usr/local/bin/repo` exists only because macOS ties its folder consent to one launcher path. Linux has no such consent, so render the Linux `status-definition` with the account's own launcher: `$XDG_DATA_HOME/semio/launcher/bin/repo`, which defaults to `~/.local/share/semio/launcher/bin/repo`, or the resolved `~/.local/bin/repo` that the replica's Linux launch scripts already use. Keep `/usr/local/bin/repo` for macOS only.
- **Linger.** Enable it with `loginctl enable-linger "$USER"`, which polkit allows for one's own account on SteamOS. Without linger, fall back to the detached serve loop exactly as `meshInstallServiceV1` does.

Then run the live acceptance from the brief (install, status, drain, start, restart with a byte-exact transcript, rollback) and append the results to `linux-worker-status-2026-12-17.md`.
