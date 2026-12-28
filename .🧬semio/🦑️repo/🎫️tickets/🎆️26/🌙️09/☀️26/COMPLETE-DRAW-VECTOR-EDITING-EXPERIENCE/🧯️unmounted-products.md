# 🧯️ Products volume left unmounted, 24 Dec 11:12

## What happened
- Kernel log, 11:12:40: `disk5s1 unmounting volume, requested by umount (pid 18137); parent bun (pid 17070)`. The image stayed attached.
- Only the repository's busy-detach escalation runs `umount` (`🍎️image/♻️reclaim`, a `quiescent` port: polite detach refused as busy, no holders, unmount, direct detach). When the direct detach failed, the cycle rethrew; its cleanup saw "device attached" and did not mount again.
- **Which command started it: not identified.** pid 17070 has exited; no run record or lease row names it.
- Remounted with the repository's own attach functions (`remount-image.ts <partition directory>`): release the unmounted attachment, attach.

## Lost: nothing found
- Cut `72668c217264`, draw prototype: component `af1a79c0…` (193,111,477 bytes) matches both receipts; 33 of 34 transpile outputs match. `semio_hub_draw_component.js` is 136 bytes longer than listed, written 09:20:28 with its siblings, so by materialization before the unmount.
- Not hashed: wasm-packages, the other five cuts in the volume, `ep/`.
- `input-products` (`.cache/f/inputs`) **does not exist**: it lies on the host disk, in no image; it was never written here.

## Fix
- A failed direct detach now mounts the volume again (`♻️reclaim`, test "a busy cycle whose second detach fails leaves the volume mounted"; failed first; 43 of 43 pass).
- A killed cycle: the next attach already mounts an attached, unmounted image (new real-image test in `🔗️attach/🧪️tests`, passed without a change). Two `asif-fixed-dmg` cases in that file fail, before and after.
- Not checked: that every command that needs a partition calls attach when it finds it unmounted.

## Disk (16 GB free at 11:35)
`repo cache gc --dry-run` **does not run**: "Native creator requires its exact initial directory state" (fault `7c3a826b`, first seen 10:49; `cache status` fails the same way). So there is no amount from the collector; measured instead:

| candidate | holds | would give back | |
|---|---|---|---|
| (a) shards `r/s/p75107`, `r/s/pefb5f` | 6.1 + 10.0 GB | up to 16.1 GB if retired | recomputable compile lanes; no process names them; **abandonment not proven** (written today 08:07) |
| (b) cuts `3cedd06ac45f`, `e818c3bbc685` under `~/.l/3f08/c` | 2.5 GB each | at most 5 GB, less where files are clones | no process or launch entry names them |
| (c) compaction: `x/p`, `p-16c1dec9` | 0.6, 6.2 (4.0 used) | about 0.6 and 2.2 GB | both in the keep list |
| (c) compaction: `b/p` | 3.1 (3.1 used) | 0 | |

Not a candidate: `.cache/b/d` 18 GB (dependencies), `.cache/f` 9.5 GB.

## Later the same day (11:35 to 11:46)

- **Lanes retired** (coordinator's yes): `p75107`, `pefb5f` through `reclaimLeakedLaneImagesV1` (`retire-lanes.ts`; listed first: exactly these two, 0 holders). Free 16 → 33 GiB; 27 GiB at 11:45 with a build running. Two defects met, **not fixed**: the rust partition has no home image, so `laneImagePortsV1` answers nothing and leaked lanes are never reclaimed; retiring deletes an image without detaching an unmounted attachment (released with `release-image.ts`).
- **Collector works again.** Cause: `.cache/b/o` held `fixed.dmg` without `image.json`, still attached and unmounted. A torn receiver is only retired when nothing is attached; the creator only runs when the directory is absent: a permanent dead end. Now the unmounted attachment of a never-published backing is released under the exclusive lease (`🩹️torn`, `releasesNativeTornAttachmentV1`, vectors `🫳️release.json`, failed first). The error now names the directory. Not found: what interrupted the first creation.
- **`repo cache gc --dry-run`** (exit 0): would remove 8 entries (72 KiB) and 227 content-store objects (63 least recently used entries, 51.8 MiB); would take nothing from cargo lanes, tickets, test runs, Bazel or remote caches. Of note: `dependencies` uses 0 B of a 27 GiB image.
- **`input-products`:** no write failed. Component reuse was wired at 09:54; the last draw component build (cut `72668c`, 09:21) is older, and no run log since shows a store line. Store and component-product tests: 29 pass. Not proven: that a real build reaches the keep step.

## Compiler image short of space (13:09 to 13:19)

`components describe draw` waited for 0.53 GiB; nothing else ran and the collector had nothing to remove. With the coordinator's yes, lane `d`'s stat memos (`m/u/l/d/m`, 156,956 files, 613 MiB on disk) were renamed, copied to `semio-draw-backup-2026-12-23/digest-memo-d/` (8 tar files; count and bytes equal) and removed: 4.2 GiB free, the command went on. The reserved lane `d` is never retired, so its memos grew without bound. Now `🧹️gc/🧾️stamps` bounds them (3 days, 20,000 files; 4 tests) and a command waiting a minute for space prunes them and says so. The finished core is stored (`52872bae32a1`).

## The rust partition stranded, 14:24 (read-only analysis)
- **Not caused by retiring the lanes.** At 11:17 and 11:30, before that, `b/r` already held only `m/`, `s/`, `shards.jsonl`: no image, no receipt. The home image was gone by then (by 09:39 at the latest; why: unknown) and builds went on writing into the bare `b/r/m`, against the design.
- Stranding is the written rule (`🏠️machine-state` `imagelessMountSettledV1`): content moves to `<partition>-stranded-<ms>`, nothing deleted. It costs a warm compiler cache.
- **Proposal, not implemented:** when the partition is born on the plain directory backend (as now, `fixed.dir`), move the unit cache (`u/`, content-addressed and verified on read) and `build-telemetry` back into the new `m/` after birth: renames on one volume. Keep stranding for an image backend. Small change, but it sits between the settle step and the birth, so it needs its own test there.
- Stranded folder: 10.5 GB (unit lanes 9.24, cargo home 1.11; telemetry and timing a few MB). Worth keeping: telemetry; the lanes if the move back is wanted. The cargo home is downloadable again.
- Collector: `b/r-stranded-*` and `b/birth-*` are classified `undeclared`: removable after 7 days unused and 1 h quiet, earlier under budget pressure. Not verified by a run.
- Users of the new partition: nx (the token generate) and cargo lock files. One leftover background `--semio-unit-cache fleet-upload` (pid 72010, started 14:02) still runs from the moved folder. The draw core compile uses `x/p-16c1dec9`.

Decided: adopt by rename (unit cache and telemetry into the new plain-directory partition) comes after the release, with a test at the birth; until then the stranded folder stays, and below 18 GB free its unit lanes go first through the collector, telemetry kept.

## 📦️ Dependency installs of `teaching` and `mit-bestand` (checked 25 Dec 04:10, nothing removed)

`e80bd393efa631b033d5` (teaching, 1.39 GiB own) and `5f90e628af1956567810` (mit-bestand, 1.48 GiB own), both made 20 Dec 15:31, nothing below changed since 22 Dec.

- **Open / running:** no open file, no process names either scope or generation.
- **Pointed to:** yes. `🎓️teaching/node_modules`, `♻️mit-bestand/node_modules` and `♻️mit-bestand/🧺️demonstrator/node_modules` in the live tree link into them (also links under `~/.l/3f08/st-agent-162788`), and the dependency records in `.cache/b/d/m/generation` name them. Removing them leaves those links dangling until the next sync.
- **Without the network:** not guaranteed. No offline mode found in the sync. Of about 1,120 to 1,160 locked packages meant for this Mac, 32 and 34 were not matched in `bun-cache` (some only because of how the cache spells pre-release versions, others, such as `@emnapi/core@1.11.0`, are really absent). The sync would ask the registry (`192.168.178.70`).
- **Recommendation:** removable only if nobody works on teaching or mit-bestand before the next sync with the registry reachable.
