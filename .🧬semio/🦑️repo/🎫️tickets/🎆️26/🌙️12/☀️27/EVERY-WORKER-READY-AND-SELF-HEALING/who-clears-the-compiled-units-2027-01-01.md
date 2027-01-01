# 🧱️ Who clears the compiled units on g1-m10, g1-m22 and g1-m07? (1 January 2027, 03:22)

Asked by `play`: a job that finds the Mac's own store empty takes about twice as long.

| Mac | When | What went | By whom |
|---|---|---|---|
| g1-m22 | 02:50:17 (row written; the step began about 02:48) | `rust` 71 GiB by size of files; about 3.6 GiB came free | the gate's own emergency clearing |
| g1-m10 | 31 Dec 23:33, 00:34:13, 02:36:48 | `rust` 2.0, 13.6, 37.7 GiB by size of files | the gate's own emergency clearing |
| g1-m07 | 31 Dec 23:33, 00:34, 02:37 | `rust`, little | the gate's own |
| g1-m07 | 01:17, 01:43, 02:11, 02:44, 03:10 | `rust` 5.8, 5.6, 4.4, 1.8, 1.8 GiB | my watcher |

- **Limit of the gate:** below 24 GiB free it clears until 32, looked at about once an hour. The number is in the mesh schema (`floorBytes`, `reclaimTargetMarginBytes`); another one needs a mesh release.
- **The sizes mislead:** files that share their blocks count in full. g1-m22 had 21 to 25 GiB free before and after 71 GiB "went".
- **Not explained:** `play` found the store on g1-m10 empty at 02:19:02 already; no clearing of `rust` stands in the part of the log I could read between 00:34 and 02:36.
- **Changed at 03:19:** my watcher acts only when at least 4 GiB of `rust` would come, so the two of 1.8 GiB would not happen again. On g1-m10 and m22 it has never cleared since 00:47.
- Way to spare the store on g1-m10 and g1-m22: keep them above 24 GiB by other things first.

## 03:27: what can lift g1-m22 and g1-m10 above 24 GiB?
- **By the allowed classes: nothing** (dry run 03:20). g1-m22: overlays, old images, build outputs, tickets' outputs 0. g1-m10: the same; 7.4 GiB of overlays belong to others or are protected by the landing rule.
- g1-m22 has 21.3 GiB free, g1-m10 24.5. So the next look of g1-m22 will clear `rust` again, unless a process holds it.
- **When:** the looks came about every 61 minutes: g1-m22 at 00:46, 01:47, 02:48, so next about 03:49; g1-m10 at 00:33, 01:35, 02:35, so next about 03:36. Inferred from the times, not a promise.
- **What is in use stays:** a piece that builds at that moment keeps the store.
- **Larger, needs a decision:** the image of the dependencies on g1-m22, `.cache/b/d/fixed.dmg`, takes 15,147 MB (decimal, 14.1 GiB) on the disk; its content is about 2.9 GB, by the Mac's own count, which was marked incomplete. About 11 GiB could come back if it were made anew. No class of ours does that, and without this store the Mac is not ready (g1-m18 showed it). On g1-m10 the same store is a plain folder of 2.1 GB.

Watcher since 03:25: acts below 12 GiB free, and only if 55 % of the offer brings the Mac above 13.
