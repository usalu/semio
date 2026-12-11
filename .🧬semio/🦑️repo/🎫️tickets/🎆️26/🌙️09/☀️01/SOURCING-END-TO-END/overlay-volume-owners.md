# Overlay Volume Mounted Without Owners, December 9, 2026

## Symptom

cutu staged all 4 Sourcing components (4,634 s, 0 failures). Starting the instance then failed three times while starting the graph service in the cut child: `Native image cannot attach on the volume mounted without owners at /Users/ueli/.lv`.

## Cause

- The cut's overlay lives on the overlay volume `~/.lv` (`semio-overlays`, `~/.lv.asif`).
- `landEnsureOverlayVolumeV1` attached that volume with a bare `diskutil image attach --nobrowse`. User-attached images default to `noowners`.
- Native images attach with `--mountOptions owners`. `requireNativeImageHostOwnersV1` correctly refuses to nest an image on an ownerless host, so no native image could attach anywhere inside an overlay.
- An image created with `diskutil image create blank` has a root owned by `root:wheel`. Once owners are on, the user cannot write at the volume root (tested: a `chown` under `noowners` does not persist).

## Fix (`🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume`)

- **Policy (`🔣️.json` and its schema):**
  - `attach` = `image attach --nobrowse --mountOptions owners`, the same mount options as native images. The schema requires that this list contains `owners`.
  - `withoutOwners` = `noowners`.
- **Create:** `diskutil image create from --format ASIF` from a seed folder owned by the user that already holds the marker files, then `diskutil image resize` to the policy's maximum (128 GiB). The volume root then belongs to the user even with owners on, and a new volume needs no remount to mark it. Tested by hand: root `501:20`, writable, 128 GiB.
- **Observe:** the state gains `owners`, read from the mount table row (port `mounts`).
- **New step `reattach`:** a volume mounted without owners is ejected and attached again with owners. If the eject is refused because the volume is busy, the call ends in the bilingual "unavailable" notice, and overlays stay on the boot volume, which has owners.
- **Ready:** the volume counts as ready only if its root is writable. Otherwise the notice says `detach it and remove <image> once`.
- **Markers:** with owners on, the event daemon takes over `.fseventsd` (root-owned, mode 700). A marker that cannot be read for that reason (EACCES) counts as placed, because only the seed puts it there.
- **Tests (10/10):**
  - The Python oracle reads the policy itself. It covers the 48 states, including `owners`, and a fourth command sequence (an ownerless mounted volume → `detach`, `attach`).
  - A new volume runs `create`, `resize`, `attach` with no remount.
  - The real-volume test checks `owners: true` in the mount table and always ejects its mount, even when the test failed.

## The existing volume on this machine

`~/.lv` (29 GB of overlays and mirrors, all recomputable) is still mounted without owners and used by peers (a fleet `repo cargo check`, `semio-repo-watch`). I left it alone. Every new launch now tries `reattach`. While the volume is busy, the eject is refused and overlays use the boot volume, which works. Once it is idle, it is reattached with owners. Because its root was created by `create blank`, the writability check then sends overlays to the boot volume, with a notice to remove `~/.lv.asif` once. The next launch after that creates the volume correctly. Other machines behave the same.

## Follow-up: who holds the volume, and the warden's working directory

- The eject was refused by the host-capacity warden (PID 73089). Its working directory was a snapshot lane on the volume (`~/.lv/o/3f08/s/repo-2`), inherited from the command that spawned it. A daemon running for a day pinned the volume and the lane the whole time.
- **Fix** (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`): both warden spawns (ensure and successor) run with `cwd` set to the warden's own state folder below the machine-wide host-capacity folder. The spawn port receives that folder, and the ensure test asserts it. Warden tests: 81/82 plus containment 9/9; the one failure is a timing-sensitive suspension test that doesn't touch the spawn code. Promoted; both stale wardens were stopped and respawn with the new code.
- Still holding the volume: the repo MCP server (reads a lane manifest), `semio-repo-watch serve` (one day old, watches `s/`), and a peer's active `compile-health` cargo session. Until they let go, cuts use the boot volume. The same class of fix (no daemon or long-lived reader should keep its working directory or open handles on an overlay lane) applies to repo-watch and the MCP server.

## Follow-up: the cut on the boot volume was deleted mid-build (cutw)

cutw's cut moved to `~/.l/3f08/c/28c9acb81efe…` (the boot-volume fallback). At 13:14:35 the whole `~/.l/3f08` was removed, and rustc panicked because its working directory was gone. The only process running then was an automatic `repo cache gc --reclaim=…` started by the disk watermark. The Data volume has about 12 GiB free, so reclaim gc starts every ~1.5 min; 612 such runs in two days, all with empty output and stuck at "running". A foreground reclaim freed nothing: every bound was at 0 B, and the 59 GiB rust image is not compacted while a compiler (a peer's `cargo check`) runs under it.

The `land-overlays` sweep is the prime suspect. It only respects `<overlay>.lock` folders, not the cut store's holders or snapshot lane leases, and its orphan rule compares a recorded checkout `st_dev`, which changed with the Dec 7 reboot. A Sonnet agent is fixing this (report: `gc-deleted-live-cut-base.md`). The next launch waits for that fix.
