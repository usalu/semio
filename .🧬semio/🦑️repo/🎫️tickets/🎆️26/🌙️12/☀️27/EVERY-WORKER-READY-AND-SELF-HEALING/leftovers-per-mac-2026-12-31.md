# 🧹️ What lies on the Macs and what can go (31 December, 22:55; read only)

**Answer (corrected 23:05).** The largest thing of ours is what the Macs count as `user-cache`: 153 GiB on 14 Macs. Only about half of it is the content store of the build cache, on the five Macs measured 44 of 83 GiB. What the rest is, is not known. The store shrinks only above its own cap, not when the disk is tight.

Sources: each Mac's own disk count, 3 to 28 minutes old, mostly unfinished (so sizes are at least these). Ages and makers are not in it. Folders were not looked into.

## Cleared tonight (word of the coordinating session)

| Mac | Free 22:30 | Freed | Free after |
|---|---|---|---|
| g1-m18 | 20.6 | 8.14 (`rust`) | 25.9 (22:49) |
| g1-m10 | 21.0 (17.2 right before) | 1.89 (`rust`) | 18.8 (22:50) |
| g1-m07 | 12.7 | 0, in use | 12.4 |
| g1-m17 | 30.2 | nothing to take | 30.0 |
| g1-m22 | 32.4 | nothing to take | 31.2 |

The room comes back slowly: g1-m18 had 21.8 one minute after, 25.9 three minutes after.
On four Macs (m07, m10, m18, m20) the dry run allowed `products`, the real run found it in use. That may be the run itself; to be looked at.

## Ours, can be made again (GiB)

| Mac | `user-cache` | Empty-ish image `.cache/b/d` | Unit-cache image in `~/.l` |
|---|---|---|---|
| m08 | 30.8 | 9.7 | 8.1 |
| m21 | 27.9 | ? | ? |
| m10 | 19.5 | | 6.8 |
| m22 | 17.7 | 13.5 | 12.8 |
| m18 | 16.4 | 4.1 | 4.1 |
| m17 | 10.8 | 23.1 | 13.4 |
| m02 | 8.4 | | 14.6 |
| m07 | 7.7 | | 15.1 |
| m20 | 7.6 | | 9.5 |
| m16 | 2.5 | | 5.3 |
| m06 | 1.6 | | 5.9 |
| m15 | 1.4 | | 3.7 |
| m11 | 0.1 | | 6.9 |

`d` holds node_modules in use; only its empty blocks can go (last step of `cache gc --idle`).
On g1-m08 8.0 GiB of the store are held by a pin of a unit spool with 0 entries: probably a leftover, not checked.
`~/semio-g1-m02-setup` 10.0 on g1-m02: the collector has a class `setup-folder` for such folders.

## Private or perhaps the only copy (sizes only)

| Mac | Folders |
|---|---|
| m16 | `/private/tmp` 52, `~/.sbc` 19.5+, `~/.sbct` 18, `~/.sbcp` 11.6 |
| m20 | `~/.cache` outside ours about 62, `~/.mit-bestand` 15.9, `/private/tmp` 9.2 |
| m06 | `~/t` 34.1, `~/.l` without the image about 54 |
| m07 | `~/.g` 28.6+, `~/.lv` 3.8, `~/Downloads` 3.3 |
| m08 | `~/norm-frozen` 7.5, `~/norms-web` 5.7, `~/norms-web-cores` 3.7 |
| m10 | `~/semio-g1-m10-integration-2026-12-27` 6.5+, `~/semio-draw-backup-2026-12-23` 2.8 |
| m11 | `~/.lp` 8.1, `~/o` 4.9 |
| m15 | `~/.frz` 4.5+, `~/.sbct` 4.3+, `~/.frz-native` 1.6+ |
| m18 | `~/.dwg-work` 4.3+, `~/semio-raster-l2n-backup` 0.8 |
| m22 | `/private/tmp` 5.4, of it `claude-501/formsapp` 5.2 in images |
| m02 | `~/Downloads` 4.7, of it the Android Studio installer 1.4 |

Such trees may hold texts found nowhere else. None is a leftover before it is compared with live.

## Dry runs of the build cache (23:00, nothing deleted)

| Mac | `user-cache` | content store | could go now | why the rest stays |
|---|---|---|---|---|
| m10 | 19.5 | 7.1 | 3.15 | held by the unit cache 3.9, linked 3.3 |
| m07 | 7.7 | 2.7 | 1.23 | held by the unit cache 2.6 |
| m18 | 16.4 | 5.2 | 0 | held by the unit cache 5.1 |
| m22 | 17.7 | 10.0 | 0 | held by the unit cache 10.0 |
| m17 | 10.8 | 5.4 | 0 | linked from outside 5.4 |

Below the limit of 5 GiB, so no real run. `unit-cache`: 0 on all five (`hash area not supported by the installed repo program` on m07 and m18).

`~/semio-g1-m02-setup`: 0, reason `setup-was-protected`. The class leaves it alone.

## For the mesh release

- A healer calls `rebaseline` on a Mac whose sync is off on purpose (g1-m12, 22:35:43, by a health record of 10 minutes). It must leave such a Mac alone.

## What the class `rust` really brings (1 January, 00:15)

| Mac | Reported | Free before | Free after | Came back |
|---|---|---|---|---|
| g1-m18 | 8.14 | 21.3 | 25.9 (3 min) | 4.6 |
| g1-m10 | 1.89 | 17.2 | 18.8 (4 min) | 1.6 |
| g1-m20 | 2.53 | 1.97 | 3.04 | 1.1 (by the coordinating session's figures) |
| g1-m07 | 4.81 | 11.5 | 11.86 (3 min), 14.15 (17 min) | 2.7 |

Other programs wrote meanwhile, so these are no clean measurements. The room comes back slowly, on g1-m07 over a quarter of an hour. Whether files share blocks with the unit cache is open.

## To look into (1 January)

- `products` (and `nx`, `diagnostics`): each dry run says free, each real run seconds later "a live process holds files inside". Seen on m07 (22:46, 00:12, 00:46), m10, m18 (22:46), m20 (22:18, 22:25). Does the run itself, or something it starts, hold the files? 3 to 5 GiB per Mac.
- By remote-exec: restored units cost disk too. One component on g1-m07 took 2.9 GiB with only 6 compiled units.
- g1-m07, 00:46: 3.92 GiB `rust` cleared, free before 11.3.
