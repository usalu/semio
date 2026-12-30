# 🗂️ What lies in `.cache/f` and who limits it (hub, 30 December, 02:37)

**In short:** two folders are worth work: the run records (2.6 GiB, pack to 19 %) and `closure-content` (stage in test). Everything else together is about 2.3 GiB, and only `remote-cache-client` is larger than 300 MB.

**Kurz auf Deutsch:** Zwei Ordner lohnen: die Laufprotokolle (2,6 GiB, gepackt 19 %) und `closure-content` (Stage im Test). Der Rest ist zusammen rund 2,3 GiB groß.

| Folder | Size | Files | Oldest | Packs to | Named by a collection? |
|---|---|---|---|---|---|
| `runs` | 2,647 MiB | 8,808 | 6 d | **19 %** (corrected 03:00: a sample of 36 runs of all sizes; 8 % was only the three largest files) | yes, limit 6.5 GiB |
| `closure-content` | 1,098 MiB (2.0 GiB before the clean-up at 02:36) | 762 | 1 d | 18 % | **no**, own limit 2 GiB |
| `remote-cache-client` | 536 MiB | 437 | 33 d | not judged: it is one counter file, see 3 | **no** |
| `state.ckp`, `state.ckp.prev` | 287 MiB each | 1 | today | 29 % | no: **state of the sync, never touch** |
| `remote-execution` | 264 MiB | 525 | 38 d | 21 % | not found by name |
| `lost` | 173 MiB | 655 | 78 d | 33 % | yes: files the sync overwrote, 30 days |
| `mr` | 151 MiB | 22 | 21 d | 13 % | no |
| `k` | over 132 MiB | over 10,771 | 10 d | 20 % | yes |
| `remote-operations` | 103 MiB | 124 | 10 d | 29 % | no |
| `task-logs` | 96 MiB | 1,910 | 6 d | 19 % | by the mesh, not here |
| `held-stale.jsonl` | 73 MiB | 1 | today | 15 % | no: written by the sync |
| `owner-pool-presence`, `owner-pool-closures` | 64 and over 56 MiB | 3,095 and over 8,212 | 44 d | 18 %, not at all | no |
| `graph-state` | 62 MiB | 18 | 27 d | not at all | no |

*Measured:* sizes, ages, packing on the first 4 MB of the three largest files of each folder. "+/over" means the count was cut off after 8 seconds. *Only by name:* the last column; a folder can be limited by its own writer, as `closure-content` is.

## What I propose, in this order
1. **`closure-content` packed**, limit 512 MB: about 1.5 GiB on every machine that has filled it. In test.
2. **Pack the output of finished runs.** The hub writes up to 2.9 GiB of them a day; packed that is about 0.5. Then the limit of 6.5 GiB holds weeks instead of days, and nobody has to archive by hand. To clarify first: who reads `output.log` (the dashboard, the failure search, people with `tail`). So: only when a run has been over for an hour, and `repo` shows the packed ones as before.
3. **`remote-cache-client`: one counter of 525 MB.** The file `cas-hits` holds nothing but the character "1", once for every cache hit since 27 November: 525 million of them. The way of counting is on purpose (many programs may append at once without a lock), but it never folds up. Cure: from about 1 MB on, one program replaces the ones by their number. It grows with every hit, on every machine. The counter belongs to remote-cache-exec.
4. The rest: leave it. Together below 1 GiB, and three of them belong to the sync.
