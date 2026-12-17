# macOS Worker Service Inventory (2026-12-17)

Host: macOS 27.3 (26C62), arm64. `.cache/f/machine.json`: origin `g1-server`, group `g1`, store `/Users/Shared/semio-store`.
This Mac is the **g1 group server** (store, cache, scheduler and relay roles of `🗺️topology/🔣️.json`) for 19 declared workers.

## Installed launchd jobs

| Label | Domain / file | Program | Lifecycle |
|---|---|---|---|
| `tech.semio.fleet.replica` | `gui/501`, `~/Library/LaunchAgents` | `/bin/sh …/fleet/entry/boot.sh run` → `boot.mjs` → native `repo replica run --handover` | KeepAlive, Aqua only, last exit 137 (SIGKILL) |
| `tech.semio.fleet.relay` | `gui/501` | `/usr/local/bin/repo ./📜️script.ts relay --peers g2..g5` | KeepAlive, Aqua only |
| `tech.semio.fleet.compact` | `gui/501` | `repo ./📜️script.ts compact --collect-blobs` | calendar 03:30, last exit 1 |
| `tech.semio.fleet.mesh` | `gui/501` | `/bin/sh …/fleet/mesh/mesh.sh serve` → `mesh.mjs serve` → own `sshd` on `*:22977` | KeepAlive, no session limit |
| `tech.semio.fleet.peer-mounts` | system, `/Library/LaunchDaemons` | `mount_nfs` of g2..g5 peers every 60 s | platform dependency |

No `tech.semio.fleet.limits` LaunchDaemon is installed although the topology renders one.

## Processes and listeners

- Replica supervisor (pid 43910) owns: `health` (44207, child 47766), power sidecar (44208), healer (44209), build `agent` (36932 → 36941 → `ready` 44388).
- **Orphans outside any service lifecycle**: sidecar `scheduler` (10503) and `cache` (10504), parent pid 1, 13 h old; the scheduler child 13955 holds `192.168.178.70:8980` (scheduler) and `:8981` (worker).
- **Declared cache port 6094 is not listening** on this host although g1-server holds the `cache` role.
- Mesh `sshd` listens on `*:22977` under its own LaunchAgent, outside the replica supervisor.
- `repo dashboard daemon serve` (11544) runs under a `repo mcp` session; it is a desktop/agent client, not part of the worker service.

## Missing basis for "same as Windows"

The handoff asks to mirror the Windows Service Control Manager service, its tray app and the contracts `👷️worker-status/🧬️activity.json` and `🧬️transcript.json`.
None of these exist in this checkout: no `👷️worker-status` folder, no SCM service definition (Windows provisioning in `🗺️topology/🥾️provision/🔵️.ps1` still registers Scheduled Tasks only), no tray/notification-area code, and no ticket report describing them.
The Windows work exists on `g1-m05` but was never published (see below).

## Risk of a cutover on this host

Replacing the four LaunchAgents by one service on `g1-server` stops replica publication, relay, scheduler and mesh for every g1 worker during the cutover.
It also changes the launchd identity that holds the macOS Documents consent (README, "One identity"), so the first start of a new program asks for consent again and blocks unattended.
A LaunchAgent cannot start before sign-in; a LaunchDaemon cannot read `~/Documents` without consent and has no session to ask in (README measured on macOS 27). "Start before sign-in" therefore needs either the worktree moved out of `~/Documents` or a Full Disk Access grant for the launcher identity, both privileged host changes.

## Where the Windows implementation is (found 2026-12-17 04:40)

The Windows worker is `g1-m05` (`DESKTOP-6NSLEUO`, WLAN `192.168.178.65`, worktree `C:\semio`).
Its published tree view (`/Users/Shared/semio-store/v1/origins/g1-m05/view.txt`) lists these files as untracked and never published:

- `🤝️shared-worktree/👷️worker-status/`: `🧬️activity.json`, `🧬️topology.json`, `🧬️transcript.json`, `🧪️activity.json`, `🧪️topology.json`, `🧪️activity.test.ts`, `🧪️topology.test.ts`, `🟨️topology.mjs`, `🪟️windows/Program.cs`, `🪟️windows/Activity.cs`, `🪟️windows/Topology.cs`, `🪟️windows/Install.ps1`.
- This ticket: `cross-platform-worker-handoff.md`, `worker-observability-2026-12-16.md`, `worker-status-and-console-2026-12-16.md`, `foreground-trace.ps1`.

None of them reached the store: the head of `g1-m05` is segment 75 at HLC `1797418777865` (2026-12-16 about 12:00), and the segment contains no `worker-status` path.
Its replica is blocked with `blocked-long:publish-lag` (396 times, manifest no longer trusted). A directed restart by `heal-g1-m06` at 03:43 restarted the boot stage, but publication did not resume.
Its native readiness stage also fails: `Canonical hoisted generation-local Bun layout required`.

Reachability from g1-server: ICMP is filtered and TCP 135 is open, so the host is up. TCP 22 (OpenSSH), 22977 (mesh, `service: unsupported` on Windows), 5985 (WinRM), 445 and 3389 are closed. This account has no SSH key for it.
No read path to the Windows files exists without one action on `g1-m05`.

## Consequence

Creating `👷️worker-status/🧬️*.json` here would put a second, different version on the same paths. When `g1-m05` resumes publishing, last-writer-wins would discard one of the two.
A macOS implementation can go safely only under `👷️worker-status/🍎️macos/` and `🗺️topology` until the shared contracts arrive.

## Update 2026-12-17

The g1-m05 bundle arrived as a verified ZIP on the G1 share and is now in the checkout. The worker status service and the menu bar client are installed on this host; the consolidated LaunchDaemon cutover described above is still held. See [macos-worker-status-2026-12-17.md](./macos-worker-status-2026-12-17.md).
