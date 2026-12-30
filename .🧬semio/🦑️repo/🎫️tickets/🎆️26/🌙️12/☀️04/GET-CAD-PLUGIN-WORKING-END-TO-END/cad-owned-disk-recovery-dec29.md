# CAD-owned disk recovery at 17:18 UTC, December 29

The host reported 19.881 GiB available, about 5.12 GiB below the 25 GiB soft watermark and 6.38 GiB above the 13.5 GiB hard floor. No 3–5 GiB recovery was verified within ticket-owned generated data. The ticket `🗑️generated` charges 0.080 GiB, predominantly captured build and lock diagnostics. Historical private Cargo targets `~/.sbct/ct/{b,b191,t,t191}` currently charge 0 KiB under their `debug` trees. The historical large `~/.sbc/named` and `~/.sbc/i/cad` directories now charge 1,736 and 2,924 KiB. Private `~/.sbc/t` charges just 11,660 KiB. Preserve the explicitly retained private Cargo registry (1,570,552 KiB) and the frozen split source trees. The `w/.cache/b/p` browser staging root with 1,071,700 KiB includes a 738,756,458-byte historical raw core and a 338,670,262-byte legacy runtime core, so it remains outside this reclaim set. Preserve current Pages, `rc13-qual`, `d28-local-ui-qual`, `site-v19u`, and distinct historical comparators.

## Verified available duplicates

| Exact generated subtree | Allocated KiB | Preserved exact comparator |
| --- | ---: | --- |
| `~/.sbc/site-v191b` | 112,484 | `~/.sbc/site-good`, all 1,521 paths matched |
| `~/.sbc/w-r3dec26/.cache/b/p/m/browser/prototype/instances/boot-live/cad` | 332,992 | `~/.sbc/i/r3dec26`, all 56 paths matched |
| `~/.sbc/w-r4dec26/.cache/b/p/m/browser/prototype/instances/boot-live/cad` | 332,992 | `~/.sbc/i/r4dec26`, all 56 paths matched |

The two browser copy cores are 338,981,155 bytes each with SHA-256 `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02`. The two matching standalone instances and retained `i/v192r` have the same digest. The per-path comparison also covers activation receipts, workers, and interfaces. The ticket references r3/r4 as historical frozen worktrees. It has no reference to the exact generated `instances/boot-live/cad` directories. Retain the source roots, their fonts and other caches, the standalone instances, and the qualified packed releases. See the [earlier duplicate-stage audit](cad-disk-headroom-dec29-afternoon.md) for site-v191b’s exact inventory and its previous manual preview references.

The inventories compared regular files by SHA-256 and any links by literal link target. `lsof -w +D` on all six paths returned exit 1 with empty stdout and stderr. The exact candidate paths had no matching launch process in the command census. These are point-in-time checks. Any later cleanup would need to recheck the candidate and comparator identities and holders, and confirm the paths have not been opened as launch inputs. The three candidates total 778,468 KiB, about 0.742 GiB charged, and APFS shared extents can reduce actual recovery. No files were removed.

Read receipts `20261229T171455534Z-21849-6t2l4x`, `20261229T171558280Z-28612-jr85x0`, `20261229T171611090Z-29873-3gpd4k`, `20261229T171625840Z-31025-wfvoja`, `20261229T171728119Z-57960-0g3eeu`, `20261229T171741847Z-67282-i9ofrj`, `20261229T171802254Z-81712-hewdx3`, and `20261229T171824640Z-98497-bqzxii`.
