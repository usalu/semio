# ⚠️ The restart of the hub's sync removed the old git packs (30 December 2026, 20:21)

"Measured" unless marked.

## What happened
- 20:19:02: the hub's start program ended the sync, because its watchdog had gone silent (exit 137; load about 70). 20:19:08: new process. The same happened on 28 December at 22:58.
- 20:23:15: ended a second time for the same reason, new process 17338 since 20:23:26.
- 20:21:11: the first new process published the deletion of 15 old git packs (60 files) and 13 ticket scripts, later more: 89 deletions by 20:25:53.
- Nobody had said yes to that. The deletions had been paused since 28 December, but **the installed sync keeps the pause only in memory**. The source on live keeps it on disk (read); that program is not installed.
- 20:28:06: the second new process paused the rest again (299 deletions, reason "share"). 96 had gone out: 60 pack files, 26 ticket files, 6 of norm, 4 of old-image-retirement. No `d/*.diff`, no `units`.
- The pause ends with the next restart. What protects a file then is only that it exists on the hub again.

## What it did
- Workers with the new pack got room: m11 22 to 34 GiB, m14 30 to 39, m16 4.5 to 13.7, m17 22 to 29.5, m22 23 to 30.
- **g1-m02 and g1-m20 dropped old packs before the new one was there** (free space at 20:21: 11.9 to 20.6 and 7.9 to 16.8 GiB, the size of f7b7926). The rule (`replacement_held`, read) is content with any other complete pack. Until the new pack was complete, git there lacked part of the history: m20 until 20:31:02, m02 until 20:32:43 (by the reports of their syncs).
- Files in the checkouts and unsent edits are not concerned.

## Can it be undone?
Yes, as long as nobody cleans the store: all 19 old packs still named in the hub's journal, and the new one, lie in the store with the right size (18.7 GiB). On the hub itself the new pack is now the only one. Its checksum is right; whether git reads it without fault is checked when the hub is calm (on the word of the main session).

## To be cured
1. The pause must survive a restart: is so in the source on live, comes with the native release.
2. A worker must not drop an old pack before the one that replaces it is complete: test and cure in work, held.
3. The watchdog that ends the hub's sync.
   - It ends the sync when a small file that is written every second is older than 30 seconds.
   - Load alone does not do that: at a load of 139 such a write took 0.8 ms (median), 52 ms at worst.
   - Very probable cause: our test copies cloned whole folders in one call since about 20:12. During such a call every other write on the volume stands still (measured with 4,000 files: call 0.24 s, standstill 224 ms; file by file 21 ms). Copies began 20:18:11 to 20:18:36 and at 20:22:41, shortly before each kill. That the large calls lasted 30 seconds is inferred. The kill of 28 December is not explained by this.
   - Second fault: the start program decides, samples up to 10 seconds, and kills without looking again. In the sample of 20:23:12 the sync was writing normally. Cure in work, held.
   - Relief without a new program: no whole-folder clones on the hub, one copy at a time.
