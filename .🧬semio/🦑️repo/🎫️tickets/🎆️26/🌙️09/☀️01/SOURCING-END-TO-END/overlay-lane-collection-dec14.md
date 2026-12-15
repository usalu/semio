# Overlay lane collection, 2026-12-14

## Holders (inspected, nothing deleted)
- Lane `~/.lv/o/3f08` (15-18 GiB, mostly `s/` snapshot lanes `repo`, `repo-2`, `repo-3`, `main`) is LIVE. `repo-2.lock` owner 16880 and `repo-3.lock` owner 6940 are alive; bun/rustc/cargo processes run from `~/.lv/o/3f08/s/repo`; files change every second. `repo leases status --lease-directory=~/.lv/o/.snapshot-leases` shows 1 held lane lease (pid 6940, started by 5221, the sourcing launch). Not collectible; the collectors rightly keep it.
- Dead holders: `s/o-1df8cb724904.lock`, `o-8416afdf08d0.lock`, `o-9c2edb651951.lock` (owners 23505, 46651, 40026 gone; a few bytes each, no lane directory behind them). 33 `.snapshot-leases/*.sqlite` (8 KiB each, ~260 KiB total) have no holder.
- Freed: 0 B (nothing eligible). `repo cache gc --dry-run`: "land-overlays 0 B would be freed". A real `repo cache gc` was started and stopped by me (only my own PID 29157) on the coordinator's memory emergency; it had removed nothing.

## Root causes found
1. `land-overlays` machine bound (and ledger partition `host`, `source-snapshots` row) are rooted at `~/.l`, never at the overlay volume parent `~/.lv/o`, so idle `o-*` overlays on the volume were never collected.
2. That bound also treated the dot-folder `.snapshot-leases` as an overlay base and could unlink lease files by age without the lease protocol.
3. Nothing sweeps `.snapshot-leases` (the lease sweep only covers the repository lease store); needs an issued lease control, so NOT fixed (bytes negligible).

## Fixes (files)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts`: `landOverlayVolumeParentV1` (volume base parent, never mounts).
- `.../💽️volume/🧪️tests/🔣️parents.json` + test in `.../🧪️tests/🟦️.ts` (language-agnostic fixture).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts`: `land-overlays` measures and collects `~/.l` and the volume parent, skips dot-folders.
- `.../🧹️disk-recovery/🧪️tests/🪟️volume-overlays.json` + test "the land-overlays bound also collects the idle overlays of the overlay volume...".

## Tests
- New collector test: pass. Volume file: 13 pass, 1 fail (pre-existing real-volume test, cleanup/eject lag). Disk-recovery file: 30 pass, 3 fail, none in code I touched (registry area name check, `cas-volume` ordering, same-volume snapshot test); not verified against a clean tree (no git stash allowed).
- Test runs paused afterwards per the coordinator (free+inactive about 3.9 GB).

## Open
- Re-run `repo cache gc` once memory recovers and the launch ends; lane 3f08 becomes collectible by age (keepHours) or pressure only when idle.
- `.snapshot-leases` stale sqlite files and the 3 dead `o-*.lock` folders stay; Rust collector not touched.
- fseventsd 15 GB: `.fseventsd` on `~/.lv` is root-owned 0700 (no_log not writable by user); needs a root action by the user (`sudo` write of `.fseventsd/no_log`), not done; volume not detached.
