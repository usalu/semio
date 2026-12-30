# 🕳️ On the hub macOS loses file changes without saying so (29 December, 06:24 to 06:40)
**Measured with a bare reader of the system interface (`file-events/raw.c`, no code of ours): files are created one after the other, a part of them is never reported, and no loss notice comes.**

| Time | Reader | Files | Never reported | Waited after the last file |
|---|---|---|---|---|
| 06:23 | our watcher, old and new program | 75 | 2 (the same two in both) | 8 s |
| 06:24 | our watcher, two copies | 292 | 18 (the same) | 45 s |
| 06:31 | bare reader | 60 | 40 | 14 s |
| 06:33 | bare reader | 60 | 51 | 90 s |
| 06:36 | bare reader, hub's disk | 60 | 38 | 7 s |
| 06:36 | bare reader, scratch image of its own | 60 | 50 | 7 s |
| 06:37 | two bare readers and our watcher on one folder | 60 | **21, exactly the same in all three** | 20 s |
| 06:39 | bare reader | 60 | 32 | 13 s |

(A second repetition with our watcher at 06:27 is left out: both runs used the same file names.)
- What does arrive comes after 0.4 to 1 s in the middle, at the latest after 9.3 s.
- **A volume of its own does not help** (row 06:36): the same service serves it.
- **There is no notice one could listen to:** readers of the whole disk and of the home folder get "dropped" marks for their own overflowing buffers (23 and 14 in 44 s); a reader of the checkout got none, and neither did the folder whose changes were lost.
- **`fseventsd` works at 1.05 to 1.22 cores in every single minute** from 05:55 to 06:55 (60 minutes), whatever else happens; memory 5.5 to 7.3 GB, up and down. One thread at its limit (inferred). That this is the reason for the losses is inferred too.
- **What feeds it:** no permanent source found. In two samples the loudest folder was a copy just running (`rce-logs`, 52 % and 44 % of 1,007 and 692 events a second), then `semio-store/v1`, the cache store, overlays, `.cache`. These are only the events that were reported; how many there really are nobody can say from here.
- **Refuted on the way:** the replays of our watcher, and its streams of closed folders. At 06:16 watcher and host were replaced by themselves; processor time and memory did not fall.
- **Not known:** whether workers lose changes as well. g1-m21 and g1-m16 refused the test for lack of memory (06:35), g1-m10 is closed.
