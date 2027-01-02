# Drain marks: what stands and what I propose (2 January 2027, 02:20)

A mark keeps other people's jobs off a Mac; it does not stop the Mac's own work. Every mark lapses by itself at its end. Nothing was changed for this list. Disk = lowest of ten minutes, from `free-disk-now.json`.

| Mac or class | Ends | Reason in the mark | State now | Proposal |
|---|---|---|---|---|
| g1-m10 | 3 Jan 23:49 | its watcher ended | 21.2 GiB, calm, agent current | **Lift** once the growth stage has run there; the best Mac we have |
| g1-m07 | 3 Jan 16:28 | disk 17.9 | 15.7 GiB, calm, agent current | **Lift** when above 20 GiB |
| g1-m18 | 3 Jan 15:54 | records too old | 10.9 GiB, 6 waiting | Renew until above 20 GiB |
| g1-m16 | 3 Jan 04:43 | disk 4.3 | 32.2 GiB, 7.2 GB compressed, 8 GB swap | Disk is healed, memory is not. **Renew before 04:43** for two days, reason memory |
| g1-m17 | 3 Jan 19:18 | its watcher ended | 27.7 GiB, 7.6 GB swap, 1 waiting | Renew two days; unsent files |
| g1-m21 | 3 Jan 20:19 | no carried test before the fence | 176.6 GiB, sync off, 12 waiting | Renew until its sync is back and the 44 GB of swap are explained; then the best Mac for large builds |
| g1-m22 | 4 Jan 04:29 | its watcher ended | 11.3 GiB, records 20 hours old, agent and sync off | Renew until both run again |
| g1-m14 | 5 Jan 04:48 | unsaved folders below .cache; the user decides | 39.8 GiB, calm, agent current | Leave as it is until the folders are secured on the hub, then lift |
| g1-m15 | 5 Jan 04:48 | memory danger | 3.3 GiB, 16.8 GB swap | Renew |
| g1-m02, m06, m11, m20 | 5 Jan 04:48 | unsent files, sync must not restart | 16.3, 11.7, 12.4, 18.3 GiB; records 15 to 20 hours old | Secure the unsent files first, then m20 and m02; m11 last (21 GB swap) |
| g1-m03 | 5 Jan 13:00 | no units until 12 GiB | 5.7 GiB, silent | Renew |
| g1-m08 | 7 Jan 19:21 | wasm stage; 911 unsent files | 5.6 GiB | Keep |
| g1-m12 | 5 Jan 04:48 | only on the main session's word | 9.5 GiB, records 11 days old | Renew; its sync stays off |
| g1-m01, m04, m05, m09, m13 | 5 Jan 04:48, m01 06:12 | not opened for our jobs by the user | m04 90.6 and m13 43.0 GiB, both silent for days | Renew. The user's new word does not name them; say so in the report instead of opening them silently |
| g1-server | 6 Jan 18:08 | word of the user: never for other workers | | Renew |
| class cargo | 5 Jan 04:48 | until each tool has had its trial job | carried cargo jobs run well tonight, 24 on g1-m10 | Read one of them for published tools, then lift |
| class typecheck | 5 Jan 04:49 | trial job to be read | not run | Renew; one trial job on g1-m10 |
| class test-file | 5 Jan 04:49 | trial job owed | not run | Renew; one trial job on g1-m10 |

**Order if only one thing is done today:** g1-m10, then g1-m14 as soon as it is secured, then g1-m07. That makes three Macs that take work by themselves.

**What the lapse means:** a mark is at most seven days long and ends silently. Until the stage that calls somebody twelve hours before is there, my reminders do it, and they end with my session.
