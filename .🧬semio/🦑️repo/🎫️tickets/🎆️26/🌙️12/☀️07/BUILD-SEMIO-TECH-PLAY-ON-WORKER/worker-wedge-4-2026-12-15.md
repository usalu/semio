# Worker wedge 4: 2026-12-15 07:22 to 10:08

Host: `g1-m01` (Mac mini, 16 GiB). The fourth power cycle of this worker. Earlier ones are in [worker-wedge-root-cause-2026-12-15.md](worker-wedge-root-cause-2026-12-15.md).

## Timeline (unified log)

| Time | Event |
|---|---|
| 05:21 | Boot after wedge 3. The native fleet binary re-attaches the build-lane disk images (`.cache/b/*/fixed.dmg`). |
| 07:04 to 07:19 | Last APFS `tx_flush` per image disk: disk5 at 07:04:59, disk19 at 07:07:29, disk17 at 07:19:07. After that the image-backed volumes never flush again. |
| 07:15 to 07:21 | Agent tests and toolchain work running: `hdiutil`, `rustup-init`, `codesign`, `git`. |
| 07:21:40 | Last `bun` log line. |
| 07:22:55 | Last `WindowServer` log line, so RustDesk is dead from here on. |
| 07:23 | The log rate falls from about 3,000 to about 400 lines per minute; only kernel and root daemons still log. |
| 08:30 | Last `sshd` line. |
| 09:56 | The internal disk (`disk3`) keeps flushing until 09:56:07: the kernel was alive the whole time. |
| 10:08 | Power cycle. |
| 10:11:47 | `diskutil image attach` (pid 947) attaches the images again, three minutes after boot. |

## Cause

The same class as wedges 1 to 3:
1. Volumes served by userspace `diskimagesiod` stop flushing.
2. Every process that touches them blocks in the kernel. That includes the worktree's `node_modules` symlink, which points into `.cache/b/d/m`.
3. Then the GUI and ssh stop.

Nothing recovers on its own: no root watchdog is installed on this host.

## Why the earlier fixes did not prevent it

- **The source fixes never reached the code that runs.**
  - Storage steps 1 to 4 changed TypeScript and Rust sources only.
  - The images are attached by the compiled native `repo` binary under `~/Library/Application Support/semio/fleet/entry/native`, which still holds the old image code. It re-attached them at every boot.
  - Until 15:00 UTC every `repo` command also ran a tool snapshot that was 21 h old, because live-tree promotion was blocked ([entry-promotion-blocker.md](entry-promotion-blocker.md)).
- **The watchdog was never installed.** It needs one `sudo` run per machine. Its tests were also still unverified.
- **Step 5 had not started.** It deletes the image code itself, so nothing can attach images again.

## Done now

- Detached all six images cleanly while the host was healthy, then deleted:
  - `.cache/b/*/fixed.dmg` and `image.json` (about 21 GB).
  - `~/.lv.asif` (11 GB).

  Now `hdiutil info` lists 0 images, no `diskimagesiod` runs, and `repo leases status` works on plain directories.
- **Step 5 (agent):** delete the whole image stack in TypeScript and Rust, including every non-test Rust spawner compiled into the native binary, and add a law test that forbids image tools. Report: [image-stack-removal.md](image-stack-removal.md).
- **Watchdog (agent):**
  - Verify all suites.
  - Infer group and origin from `origin.json`, so the operator command takes no arguments.
  - Add a plan-mode check.
  - Add a preflight warning "watchdog not installed".

  Report: [worker-liveness-watchdog.md](worker-liveness-watchdog.md).

## Still required

1. Rebuild and redeploy the native `repo` binary fleet-wide from the image-free source. Until then the old binary can attach images on any worker that still has the image files.
2. Run the watchdog install once per worker with sudo; the command is in the watchdog md. This is the only remaining root step.

## Follow-up: dependencies lived inside the image

The worktree's `node_modules` and its 327 workspace links point into `.cache/b/d/m`, which was the inside of image d. Deleting the image removed every installed package, and three defects surfaced:

1. **Bun auto-install hid the missing packages.** With no `node_modules`, Bun quietly resolved `typescript` from its global cache (`typescript@7.0.2`). The tool then failed with a misleading "installed package changed 5.9.3 -> 1.0.0".
   - Fix: `bunfig.toml` now sets `[install] auto = "disable"`, so a missing package is reported as missing.
2. **The tool cannot rebuild a missing dependency tree.** `repo dependencies ensure` needs the installed packages in order to start.
   - Recovered here: recreated the link targets as plain directories and ran the pinned Bun with `install --frozen-lockfile --ignore-scripts`. 1327 packages, `typescript` 5.9.3.
   - Still to do: make `dependencies ensure` start without installed packages.
3. **The fixed-image envelope is still on the live command path.** `🧱️fixed` throws "Exact inactive incomplete fixed envelope required" from `build:implementation-source`. Handed to the step-5 agent with top priority.

## Status 2026-12-15 ~12:30 PST

- **Image stack deleted in source (TS and Rust).** The `disk-image-ban` law passes. Report: [image-stack-removal.md](image-stack-removal.md).
- **Boot-time attach stops fleet-wide without a new binary.**
  - The installed `boot.sh` `attach_images` only runs the replicated opener `🤝️shared-worktree/🖼️fixed-images/🟨️.mjs`. It returns early when that file is absent.
  - The opener is deleted from the replicated tree, so no worker re-attaches images at its next boot.
  - Workers still running with mounted images stay exposed until they reboot. After the reboot their dependency partition is empty, and the dependency self-heal reinstalls it.
- **Partitions on this host:** all `.cache/b/*` partitions were reborn as plain directories through the backend's own birth path, and the dependency heal reinstalled all six scopes ([dependency-tree-self-heal.md](dependency-tree-self-heal.md)).

## Wedge 5: 2026-12-15 13:27 to 13:43, with no disk images

- No disk image was attached and `diskimagesiod` was not running.
- At 13:27:12.103 the kernel logged sandbox denials for `bun(63350)` sending signal 17 (`SIGSTOP` on macOS) to `cloudtelemetryd`, `softwareupdated`, `suhelperd`, `systemstatusd` and `xprotectd`.
- From that second on, every user-owned process stopped logging (bun, RustDesk, ssh sessions, agents). The kernel and root daemons kept running until the power cut at 13:43.
- **Conclusion:** one of our processes sent `SIGSTOP` to nearly every process on the host. User-owned processes were stopped. Root-owned ones failed with EPERM, which was swallowed. Only the sandboxed targets were logged.
- **Prime suspect:** the class-preempt pause in `🎫️gate/🟦️.ts`. It stops every descendant of `pid`, unjournaled. If `pid` is 1, that is the whole host.
- **Fix:** an agent is building a single signalling primitive for every pause and terminate path, and banning raw signal calls outside it. Report: [sigstop-freeze-2026-12-15.md](sigstop-freeze-2026-12-15.md).
- **The installed watchdog will recover this class.** Its ssh probe fails, then it reboots.
