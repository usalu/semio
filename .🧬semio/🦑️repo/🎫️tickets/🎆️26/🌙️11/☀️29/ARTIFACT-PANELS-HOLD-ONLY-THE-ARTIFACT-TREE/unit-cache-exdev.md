# Unit cache stored nothing: rename across volumes

Symptom: 0 local hits in 711 and 1334 units of two consecutive workspaces; events say "spill: the host store refused the objects". The content store held 1.9 of 21 GB, so it was not full. Entry directories under `.cache/b/r/m/u/e` were created empty; the newest stored entry dated from 27 November.

Cause: `writeEntryV1`, `writeBuildRunV1` and `claimUnitV1` wrote a temporary file into `w` and renamed it into `e` or `r`. `w` is a separately mounted image (device 16777277, entries on 16777251). A rename across volumes fails with EXDEV (reproduced: errno 18). The caller swallows it and falls back to the fleet spill.

Fix: `placeRecordV1` writes beside the destination. `pruneEntriesV1` leaves a record being written and drops it after an hour. Tests: `💾️store/📌️place/🧪️tests` (5), existing cache suites (37).

Open: confirm stored entries and hits in a real build.
