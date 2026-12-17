# macOS Provisioning Hardening

Follows `macos-host-audit.md`. Module root `M/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/`.

## Changes

| # | Change | Where |
|---|---|---|
| 1 | `ensure_power`: reads `pmset -g custom`, sets only differing keys of `sleep 0 disksleep 0 displaysleep 10 womp 1 autorestart 1 powernap 0 tcpkeepalive 1` with `pmset -a`, reports old->new, skips keys the Mac lacks, leaves laptops (InternalBattery) alone. Runs as step 4c (after `--plan` exit). | `M/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh` |
| 2 | `hygiene` in the boot shim (unprivileged, once per service start, background, also `boot.sh hygiene`): `tmutil addexclusion` (sticky, no `-p`) for `<worktree>/{.cache,.nx,node_modules,.venv,target,.pytest_cache}`, `~/.cache/semio`, `~/Library/Caches/semio`, plus `.metadata_never_index` in the worktree root and each of those dirs. Provisioning calls it (`ensure_hygiene`) and adds root-only `mdutil -i off` for mounted cache volumes `.cache/b/*/m`, warning when a mount lacks `nobrowse` (the image opener already attaches with `--nobrowse`). `bootVersionV1` 44 -> 45 so the new shim is installed. | `M/🤝️shared-worktree/🔁️replica/🥾️entry/🐚️.sh`, `🟨️.mjs`, provision `🐚️.sh` |
| 3 | `limit.maxfiles` LaunchDaemon `tech.semio.fleet.limit.maxfiles` (`/bin/launchctl limit maxfiles 65536 524288`, RunAtLoad), generated schema-first as `worker-service --part limits-target/limits-definition`, installed by `ensure_limits` and applied immediately. | `M/🤝️shared-worktree/🗺️topology/🟦️.ts`, provision `🐚️.sh` |
| 4 | Agent plists: `LimitLoadToSessionType` = `["Aqua","Background"]`. Provision `agent_domain` picks `gui/<uid>` else `user/<uid>`; bootout covers both. | topology `🟦️.ts`, provision `🐚️.sh` |
| 5 | Autorestart set by provisioning; dead sudo path removed: `createRestartEnsurer`, `ensureRestart`, `enable`, `battery`, `hardwareName`, `desktopNames`, `sudo -n pmset`, the `enable` tests and fixture. The sidecar only verifies (`restartVerified`). | `M/🔋️power/🥾️restart/🟦️.ts`, `🛰️sidecar.ts`, tests, README |
| - | README: session wording, remaining manual step, new provisioning behaviour. | `M/🤝️shared-worktree/README.md`, `M/🔋️power/README.md` |

## Login dependence: what the services need

The replica, compact and relay need no GUI and no keychain. The only GUI need is the one-time Files and Folders consent for the launcher (TCC, stored per launcher identity, survives sessions). So allowing `Background` is safe.

Limits, stated honestly: a LaunchAgent needs some session of the account. Launchd creates none after a reboot, so `Background` helps only when a session exists without the GUI (for example `ssh`). It does not replace auto-login. Other tools still probe `gui/<uid>` only (mesh `.mjs`, preflight `active`, reload helper, `door/replica-agent`); they would report a Background-loaded agent as missing. Not changed here.

**Remaining manual step**: enable automatic login of the worker account (System Settings > Users & Groups; FileVault off). `kcpassword` needs the account password, so it cannot be set by code. Documented in the shared-worktree README.

## Verification

- `bash -n` on both shell scripts, `sh -n` on the boot shim (POSIX); shellcheck is not installed.
- `mcp__repo__test_file`: topology tests pass for the changed cases (new pmset/hygiene test, limits plist parts, Background array, `user/` domain fallback, adjusted warning text); `🔋️power/🥾️restart` tests pass; Python oracle (`unittest`) OK.
- Still failing, not caused by this work: seven preflight tests (a `watchdog` check and a git check added concurrently by others; counts 25 vs 26), the provision seal-companion test (the entry `🟨️.mjs` is in the import closure) and one entry test on the supervisor fixture `adopt-store` (supervisor files edited concurrently).

## Applied on g1-server

- Applied (unprivileged): Time Machine exclusions for `.cache`, `.nx`, `.venv`, `.pytest_cache` (already excluded: `~/.cache/semio`, `~/Library/Caches/semio`), `.metadata_never_index` markers; verified with `tmutil isexcluded`; a second run changes nothing. The installed boot shim is still version 44, so the automatic self-heal starts after the next boot-program update.
- Not applied (needs root, no sudo password here): `pmset` (current: `disksleep 10`, `powernap 1`; `sleep 0` only via caffeinate), the maxfiles LaunchDaemon (`launchctl limit maxfiles` still 256), `mdutil -i off`. One run of the provision script as an operator applies all three: `sudo bash "<worktree>/M/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh" g1 g1-server --server` (the `--first-machine`/`--server` flags as already used for this machine).
