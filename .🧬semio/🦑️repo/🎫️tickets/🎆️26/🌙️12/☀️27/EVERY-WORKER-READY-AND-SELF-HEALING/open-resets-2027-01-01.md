# 🧭️ Where a reset of the sync is still open (1 January 2027, asked at about 06:06)

Each Mac's own status (`boot.facts.resync.rebaseline`); reading only, except the two switch-offs.

| Mac | Reset | Ordered | Sync | Own older files, never sent (lower bound) |
|---|---|---|---|---|
| **g1-m22** | open | 29 Dec 02:29:08, healer on g1-m08 | **off since 06:08:02** | 2,067; 2,066 of them the fleet does not know |
| **g1-m02** | open | 24 Dec 10:04:39 and 10:04:45, healers on g1-m17 and g1-m01 | **off since 06:08:03** | 1,841; the fleet knows none |
| g1-m08 | open | 28 Dec 00:33:49, healer on g1-m22 | off since 05:51:32 | 1,458 |
| g1-m12 | open | 31 Dec 22:35:54, healer on g1-m20 | off since before | not counted |
| g1-m03, m06, m17, m20 | not open | | on | |
| g1-m01, m07, m10, m14, m15, m16, m18, m21 | not open | | on | |
| g1-m11 | not open | | off since 31 Dec 22:39 | |
| g1-m04, m05, m09, m13, m19 | not asked | | | |

All own older files named here are secured. Lists: `g1-m22-in-danger.tsv`, `g1-m02-in-danger.tsv`, `g1-m08-in-danger-at-the-end-of-the-reset.tsv`. The copies (31 December, 23:08 to 23:15) know only folders with recent changes, so the true numbers are higher.

**Why it had not ended on g1-m22 and g1-m02 (read):** nothing was waiting there, but both are "unsealed", and the program returns before the comparison then. A new start that finds the seal would have let it finish. So no restart on these Macs, by nobody.

**Today before the switch-off:** 41 never-sent texts set aside since 02:50, 14 on g1-m22 and 27 on g1-m02. 37 joined with every own line, 1 without an own line, 3 above 1 MiB (locks on g1-m02) not judged.

**Taking a reset back:** the marker is `.cache/f/boot/rebaseline.json`. `rebaseline cancel` of the mesh removes it and then restarts the sync: not to be used here.

**Way back for the two:** `sync-on`, only on the word of the coordinating session and after point 0 of the new program.

## 07:05, by word of the coordinating session: four more are off

| Mac | Sync off | Reset | Process |
|---|---|---|---|
| g1-m17 | 07:05:18 | none open | 1253, the same |
| g1-m20 | 07:05:28 | none open | 24290, the same |
| g1-m06 | 07:05:41 | none open | 15723, the same |
| g1-m03 | 07:05:47 | none open | 32919, the same |

Off now, all nine: m02, m03, m06, m08, m11, m12, m17, m20, m22. On these no `sync-on`, no `restart-ready`, no `restart-replica`.
