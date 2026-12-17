# macOS Host Audit: Fleet Worker Availability (read-only)

Scope: provisioning and worker setup on macOS under `🧰️framework/🛍️products/🦑️repo/🔨️modules/`, plus the live state of this host (g1-server). No source was edited and no git command was run.

Reference root: `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules`, abbreviated `M/` below.

## Findings by requirement

| # | Requirement | What the code does (file:line) | Status |
|---|---|---|---|
| 1 | Prevent sleep, `pmset sleep 0`, `disksleep 0`, `autorestart 1`, `womp` | `autorestart` is handled only in `M/🔋️power/🥾️restart/🟦️.ts:95` (`sudo -n pmset -a autorestart 1`) and the check at `:55-65`. Desktop allowlist includes "Mac mini" (`:52`). The sidecar that calls it is `M/🔋️power/🛰️sidecar.ts:10,63`, but nothing in the repo launches that sidecar (no plist, no sidecar list reference). `sudo -n` needs passwordless sudo, which the provisioner never creates. No `pmset sleep`, `disksleep`, `womp` or `caffeinate` call exists in `M/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh`. The only sleep check is Windows (`M/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts:258,301-304`). `caffeinate` appears only as a wrapper name in `M/📚️library/🏗️build/🩺️doctor/🟦️.ts:176`. | GAP: macOS sleep is not prevented by provisioning. `autorestart` code exists but is not wired. |
| 2 | Auto-login / LaunchAgent vs LaunchDaemon, KeepAlive, RunAtLoad | Replica and relay are per-user LaunchAgents in `gui/<uid>` with `KeepAlive`, `RunAtLoad`, `ThrottleInterval 5`, `ExitTimeOut 30` (`M/🤝️shared-worktree/🗺️topology/🟦️.ts:219,267,342`), and `LimitLoadToSessionType Aqua`. The README states a machine needs a logged-in session and "auto-login on the group server" (`M/🤝️shared-worktree/README.md:74`). No code sets `autoLoginUser` (only the README mentions it). Only the store mounts (`M/🤝️shared-worktree/🗺️topology/🟦️.ts:181`) and the server peer mounts are LaunchDaemons. The watchdog would be a LaunchDaemon (`M/🤝️shared-worktree/🗺️topology/🐕️watchdog/🟦️.ts:61`), but no provisioning step installs it. | GAP: after a reboot or logout without a GUI login, replica, relay, compact and mesh do not start. Auto-login is documented but not enforced. |
| 3 | Spotlight exclusion (`mdutil -i off`, `.metadata_never_index`, `nobrowse`) | Disk images and the store are covered: image markers `.fseventsd/no_log` and `.metadata_never_index` (`M/🤝️shared-worktree/🖼️fixed-images/🧬️schema/🔣️.json:19`, `M/🤝️shared-worktree/🖼️fixed-images/🟨️.mjs:10,19`), and the store seed keeps Spotlight out (`M/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts:24`). Mounts use `nobrowse` (`M/🤝️shared-worktree/🗺️topology/🟦️.ts:17,93,316`). The worktree and its `.cache` are not excluded by any code. Only a manually created `/Users/ueli/Documents/semio/.metadata_never_index` (empty, Dec 6) exists on this host. | PARTIAL: images and store covered; the worktree and build caches are not. |
| 4 | Time Machine exclusion (`tmutil addexclusion`) | No `tmutil` reference anywhere in the repo's provisioning or services. On this host `tmutil isexcluded /Users/ueli/Documents/semio` returns `[Included]`. | GAP: worktree and caches are backed up. |
| 5 | App Nap / background QoS (`taskpolicy`, `ProcessType`, `LSAppNapIsDisabled`) | `ProcessType` is set by class: replica and cache `Interactive`, relay `Standard`, compact `Background` with `LowPriorityIO` and `Nice 10` (`M/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🟦️.ts:30-33`, schema `Services` in `.../🪜️priority/🧬️schema/🔣️.json`). The replica plist has `ProcessType Interactive` (verified on this host). `taskpolicy` is not used. `LSAppNapIsDisabled` is not used and is not relevant to a non-app LaunchAgent. | OK for the services. The watchdog is also `Interactive` but is not installed. |
| 6 | fd / maxproc limits (`launchctl limit maxfiles`, `ulimit -n`, `SoftResourceLimits`) | Plists set `SoftResourceLimits NumberOfFiles 10240` and `HardResourceLimits 65536` (`M/🤝️shared-worktree/🗺️topology/🟦️.ts:213`). The replica raises `ulimit -n` to 65536 at start (`M/🤝️shared-worktree/🔁️replica/🥾️entry/🐚️.sh:6-7`). A remote-cache fd budget exists (`M/📚️library/🏗️build/🌐️remote-cache/📏️fd-budget/🟦️.ts`). No code sets a persistent `launchctl limit maxfiles` for macOS. Measured on g1-server: `launchctl limit maxfiles` = soft 256, hard unlimited; `kern.maxfilesperproc` 122880, `kern.maxfiles` 245760. | PARTIAL: per-service limits are set; interactive and non-plist jobs inherit the launchd soft limit of 256. |
| 7 | Swap / memory per worker | macOS has no swap or memory provisioning. The swap logic is Linux-only: `COLD_GRAPH_MEMORY_MB=16384` and `ensure_swap` (`M/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh:665-679`). Runtime controls exist: nx daemon admission from `totalmem` (`M/📚️library/⚡️caching/🕸️graph/🏁️startup/🚏️admission/🟦️.ts:25`), the pressure level read from `kern.memorystatus_vm_pressure_level` (`M/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧯️stall/🟦️.ts:118-128`), and the replica memory budget (README of shared-worktree, line 1039, 192 MB plus 0.6 MB per 1,000 paths). The watchdog only samples `vm_stat` and `vm.swapusage` as evidence (`M/🤝️shared-worktree/🗺️topology/🐕️watchdog/🐚️.sh:156-157`). Nothing caps total build concurrency per 16 GB worker. Measured on g1-server: 32 GB RAM, 0 swap. | GAP on macOS: no per-worker memory cap, no pressure-driven throttle in provisioning, and the 16 GB worker profile is not checked. |

## Additional gaps found

- **Watchdog not installed.** `tech.semio.fleet.watchdog` (`M/🤝️shared-worktree/🗺️topology/🐕️watchdog/🟦️.ts:61-63`) would force reboots after probe failures, but no provisioning or command path references its target plist. This means no automatic recovery from hangs on macOS. It is not a cause of the observed restarts.
- **Preflight does not check macOS sleep or autorestart.** `M/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts` checks sleep only on Windows.
- **Sleep on g1-server is prevented only by ad-hoc processes.** `pmset -g` shows `sleep 0 (sleep prevented by ... caffeinate, caffeinate)`, and `pgrep` shows `caffeinate -dims` (pid 4764). Nothing in the fleet code starts it, so this will not survive a reboot.
- **`mdutil -s` on the worktree** reports `unknown indexing state`. The Data volume reports `Indexing enabled`.

## Live host (g1-server) snapshot

| Item | Value |
|---|---|
| `pmset -g` | `sleep 0` (prevented by caffeinate), `disksleep 10`, `displaysleep 10`, `autorestart 1`, `womp 1`, `powernap 1` |
| Power source | AC Power |
| `mdutil -s` (worktree) | Unknown indexing state; Data volume indexing enabled |
| `launchctl limit maxfiles` | soft 256, hard unlimited |
| Shell `ulimit -n` | 1048576 |
| `kern.maxfilesperproc` / `kern.maxfiles` | 122880 / 245760 |
| RAM / swap | 32 GB / 0 MB |
| Time Machine | worktree `[Included]` |
| LaunchAgents with `tech.semio.fleet` | `replica`, `relay`, `compact`, `mesh` (all in `~/Library/LaunchAgents`) |
| LaunchDaemons with `tech.semio.fleet` | `peer-mounts` only (`/Library/LaunchDaemons`) |
| Replica plist keys | `KeepAlive true`, `RunAtLoad true`, `ProcessType Interactive`, `LimitLoadToSessionType Aqua`, `ThrottleInterval 5`, `ExitTimeOut 30`, `SoftResourceLimits NumberOfFiles 10240`, `HardResourceLimits NumberOfFiles 65536` |
| Compact plist keys | `ProcessType Background`, `LowPriorityIO true`, `Nice 10`, `LimitLoadToSessionType Aqua`, `StartCalendarInterval` |
| Relay plist keys | `KeepAlive true`, `RunAtLoad true`, `ProcessType Standard`, `LimitLoadToSessionType Aqua` |
| Mesh plist keys | `KeepAlive true`, `RunAtLoad true`, `ProcessType Interactive`, no session limit |

## Likely contributors to the five offline workers (evidence only)

1. **Login-dependent services.** A reboot or logout without a GUI session stops every replica, relay, compact and mesh job, because they are LaunchAgents with `Aqua`. Auto-login is required but not configured by code. This matches "logged out or restarted".
2. **No sleep prevention on macOS.** Provisioning never sets `sleep 0`, so a worker can sleep on AC and stop, which matches "asleep".
3. **Memory.** A 16 GB worker has no macOS memory cap, and a cold graph build needs about 7 to 8 GB (per the README in the repo tool). Concurrent builds can exhaust memory, which matches the memory-danger worker.

These are inferences from the code and host state, not confirmed root causes.

## Recommended fixes (not applied)

1. In `M/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh`, add a macOS step that runs `pmset -a sleep 0 disksleep 0 displaysleep 10 autorestart 1 womp 1` through sudo, and that verifies the result the way `M/🔋️power/🥾️restart/🟦️.ts` does.
2. Wire `ensureRestart` into a LaunchDaemon that runs as root or uses a sudoers rule that the provisioner creates. Alternatively, run `caffeinate -s` from the replica LaunchAgent as a child of the daemon.
3. Make auto-login an explicit, checked provisioning step, or move the replica and relay to LaunchDaemons with a user session only where the worktree access needs it.
4. Add `mdutil -i off` and `.metadata_never_index` to the worktree and `.cache`, and `tmutil addexclusion` for the worktree and caches, in the macOS provisioning step.
5. Install a persistent launchd limit (`launchctl limit maxfiles 65536 unlimited`) through a LaunchDaemon in provisioning.
6. Add a macOS memory guard: a per-worker build concurrency cap derived from `hw.memsize`, using the existing admission code in `M/📚️library/⚡️caching/🕸️graph/🏁️startup/🚏️admission/🟦️.ts`.
7. Install the watchdog on macOS, or remove the unused code.

Ticket state: this audit did not call `ticket_reopen` or `ticket_close`. The file was written here as the only change.
