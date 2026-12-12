# 🧑‍🔧 Operator Actions Needed (2026-12-11)

These cannot be done from g1-server (no mesh/SSH path, frozen or pre-directive boots). Everything else is handled by the fleet once these machines run current boot code.

| Machine | State | Action |
|---|---|---|
| g1-m02, g1-m11, g1-m16 | replica daemon alive but frozen ~7 h; boot < v16 ignores store directives; not in mesh | restart the replica service, or run `boot.mjs install --worktree <wt> --store /Users/Shared/semio-store` |
| g1-m15 | same + mesh sshd down since 10:54 | as above, and bring `tech.semio.fleet.mesh` back up |
| g1-m17 | healthy, catching up, but old boot (no directive polling) | `boot.mjs install` so it gets directive polling |
| g1-m07 | no attest for 22 h | check power/network, then `boot.mjs install` |
| g1-m01, g1-m04, g1-m06, g1-m13 | offline (machine off / asleep / logged out) | power on / log in |
| g1-m09 | enrolled 13 Nov, never wrote a record | run the launcher once from a logged-in session (likely a pending macOS consent prompt) |
| g1-m03 + g1-m19 | share host name uelis-mac-mini-2 | `repo fleet hostname apply` on each |
| g1-m10 | EACCES on `◻️2d/.../Cargo.toml` | check permissions of that path's ancestor dirs |
| g1-server | Claude Desktop git panel polls `git status` ~50/min (fsmonitor off); Antigravity language server ~110% CPU | close the repo's git panel / Antigravity when not needed |

## Added 2026-12-11 20:44
- g1-m05 (Windows): stop its replica watchdog/service locally until it receives the current install; while retired its old daemon re-publishes stale files on every ~2 min restart (lane SW2). No remote stop directive exists.
- g1-m08: memory pressure — quit ChatGPT or reboot.

## Added 2026-12-11 21:35 (WKR)
- g1-m16, g1-m17, g1-m18, g1-m11 (disk-short, images 46-123 GiB, collections free nothing, rust/products images refuse retirement because of persistent state): quit other apps, restart the replica service (`boot.mjs install`), then free the images by hand: `repo cache gc` once, and if the disk is still under 20 GiB free remove the rust/products cache images under `.cache/b/r` and `.cache/b/p` after stopping `repo`/cargo (they are derived; the next stage regrows them under 32 GiB). m16 and m17 also need a reboot or swap relief first (swap 38 and 18 GiB).
- g1-m11: free memory (12 GB held by other apps on a 16 GB Mac) or the stage cannot start.
- g1-m10: if `repo` still reports EACCES after the next install, run `chmod -R u+rX <worktree>/🧰️framework/🔨️modules/◻️2d <worktree>/🧰️framework/🔨️modules/🖼️canvas` once (a directory without the search bit); the new error text names the exact directory.
- g1-m12, g1-m19, g1-m06, g1-m07: offline, stale native binary/tree; power on and `boot.mjs install` so the new `repo` reaches them.
- g1-m11: copy its untracked+modified xlsx files (see xls-m11-untracked-xlsx.txt, ~360 paths) into the server checkout, or let it drain; it alone holds the xlsx range-expression/number-format work.

## Added 2026-12-11 22:0x (NEW)
- g1-m11 (retired, `blocked:publish-lag`, queue 785k): its code cannot reach the new "retired origin publishes new paths" build by itself. A directed restart only respawns from the worktree code, which fails the self-check (`Cannot find module '../../../🔩️native/🚮️unlink/🟦️.ts'`, replica lag), and the supervisor then falls back to its own newest sealed snapshot, which is the old code `9f45a6f9e1b0`; the store snapshot is tried only when no local sealed snapshot starts. The autonomous snapshot-upgrade sits in the health block of the main loop, which a daemon blocked in a long retired follow does not reach (m11 has sealed code `9f45a6f9e1b0` although four newer snapshots exist in `v1/bootstrap/code`). So either (a) on m11 run `boot.mjs install --worktree <wt> --store /Users/Shared/semio-store` (unverified: only a boot whose worktree code starts, or a local sealed snapshot that is no longer listed as `refused`, reaches the new build; if it does, the retired daemon publishes the 188 untracked xlsx paths by itself and the modified ones stay held), or (b) copy by hand: m11's untracked xlsx files (`xls-m11-untracked-xlsx.txt`, 188 paths) and modified ones (`xls-m11-modified-xlsx.txt`, 144 paths, list of the 05:32 view) from m11's disk into the server checkout, and have the files published from there (g1-server is not retired). (b) is the safe default for the modified files, which stay held by design.
- g1-m11, g1-m08, g1-m02, g1-m05 (and any worker whose worktree fails self-check): run `boot.mjs install` once to get boot v22 (after the next install flight lands); afterwards they adopt the newest green store generation by themselves.
- g1-m07, g1-m11, g1-m12: after the next install, run `repo run repo-cache-reset:cache-reset-products` once (machine state moved to the new `state` partition; old products journal still pins persistent-state).
- Windows workers (g1-m05 etc.): after the next install lands, one Windows machine must run `repo run repo-mcp:install` once so a Windows native binary is published to the store; other Windows workers then stage it automatically.

## Added 2026-12-12 02:3x (FLW, after flight 56)
- No worker adopted generation 3a1054a5ee6f in the first 35 min: their daemons run the old native binary `5b809c526004` (g1-m02, m08, m10, m14, m15, m16, m18) or older snapshots (m03 c0d5b3c084fa, m11 9f45a6f9e1b0, m12 a00bffd51cb7, m01/m06/m07 older), their replica queues have not moved for the whole window (m02 477459, m08 692682, m10 812923, m14 489789, m16 761897, m18 852937 incoming; worktrees 2.8k-250k of ~850k files), so none of them holds the new boot, the 300 s upgrade timers or the native-upgrade duty, and a directed restart (m10, m18, 01:36) only restarts the same old binary. The source cannot reach them; the new boot comes from the pinned snapshot in the store, which needs no complete worktree. On EACH of g1-m02, m08, m10, m14, m15, m16, m18 (then m03, m11, m12, m01, m06, m07 when powered), with the worktree path `<wt>` (usually `~/Documents/semio`), run once:
  `node /Users/Shared/semio-store/v1/bootstrap/code/b812b6fcf12bcf73cd1d7e2bc0f0bf71fb68e704e1e0c3a37022bc89df07e4f1/files/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs install --worktree <wt> --store /Users/Shared/semio-store`
  (the pinned snapshot is self-contained: boot.mjs/boot.sh/boot.ps1 are installed from its own directory; use `bun` if no `node`). Snapshot b812b6fc carries boot v24 (it stages the native binary only when `native/repo` is missing: on a machine with an old binary also run `mv ~/Library/Application\ Support/semio/fleet/entry/native/repo{,.old}` once before the restart); the next flight carries boot v25 (FLW, `adoptNativeV1`): use the pinned snapshot that flight prints instead, then each boot cycle (also every directed restart `heal-g1-server` already orders) stages the newest native binary the store publishes (`v1/native/darwin-aarch64`), so no further manual step.
- Windows: g1-m05 same command with the Windows path (there is no Windows native record yet, see the 22:0x NEW line).
