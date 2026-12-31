# Drain marks: evidence and proposed openings (remote-cache-exec, 30 December, 18:25)

## Why all 16 show `headroom: false` (measured)

- The status field is false for every drained worker by definition (`placementHasHeadroomV1`), so for 14 of 16 it says nothing about memory.
- The machines' own reports, 9 readings, 18:11 to 18:15, "own admission says yes": m14 9, m17 9, server 8 of 8, m20 8, m21 7, m16 5, m07 4, m22 3, m11 1; m02, m03, m06, m08, m10, m15, m18 none.
- For the two open ones (m16, m21) the field asks for a job of the default size, 2,048 MB. m21 had 593 MB, m16 1,000 MB. Of 2,802 refusals since 29 December, 63 % were for units of at most 1,024 MB.
- Where a machine itself says no, local requests are waiting: m08 22, m10 19, m11 16, m21 11, m03 and m15 9, m18 7, m02 6. A lent job never passes a waiting local one. That is the rule as intended; whether all those requests are alive is being checked.

## Can a small job endanger a sync?

- **Measured, m18:** a sync round took 115 s in the median while open for jobs (33 readings), 112 s while closed (26). Different hours, so a hint, not a proof.
- **Measured, m16:** open for units, test files and one large type check today: median 2 s, longest 51 s (51 readings).
- **Measured:** the drained machines run local commands of 1 to 2.2 GB all the time (m02, m07, m20, m22 at 18:14). A unit of at most 1 GB is smaller than what they carry anyway.
- **Measured:** syncs have run without a restart since 24 December on m02 and m16, 25 December on m14 and m17, 27 December on m20. m06 restarted today while drained; the healer did it.
- **Against:** rounds get long without any job of ours: m21 366 s, m03 303 s, m10 249 s, m15 232 s. The source ends a sync after 300 s without a completed round; m21 was not ended, so the installed program must count differently. Not understood.
- **My judgement (inferred):** units up to 1 GB, two at a time, are no danger where rounds are short and memory is calm. Not tried on a machine with unsent files.

## The list

Memory and swap: last 3 hours, median. Disk and round: 18:10 to 18:20.

| Machine | Reason of the mark gone? | Available GB / swap GB / disk GiB | Longest round | Proposal |
|---|---|---|---|---|
| m18 | yes (disk was below 12) | 6.3 / 0.7 (2.7 now) / 18.0 | 91 s | open now for compile units; close below 12 GiB |
| m17 | no (unsent files) | 7.8 / 0.8 / 31.7 | 53 s | small units, first |
| m22 | no (unsent files) | 7.1 / 0.6 / 26.1 | 58 s | small units, second |
| m20 | no (unsent files) | 7.8 / 0.7 / 11.6 | 26 s | small units once disk is above 12 GiB for 30 min |
| m02 | no (unsent files) | 7.4 / 0.9 / 9.6 | 31 s | same as m20 |
| m08 | no (unsent files) | 4.9 / 0.8 / 24.7 | 101 s | stay; 22 local requests wait there |
| m06 | no (unsent files) | 7.2 / 0.7 / 16.9 | 81 s | stay; sync restarted 17:20 |
| m07 | no (needs a calm hour above 5 GB) | 5.5 / 0.6 / 16.7 | 116 s | stay |
| m15 | no (danger 14 % of the last hour) | 4.5 / 2.8 / 23.9 | 232 s | stay |
| m11 | no (guard 64 %, swap 7.4) | 6.0 / 3.9 / 20.5 | 57 s | stay |
| m10 | no (swap 16, danger 92 %) | 3.0 / 16.1 / 23.7 | 249 s | stay |
| m03 | no (disk 5.4) | 4.5 / 1.6 / 5.4 | 303 s | stay |
| m12 | no (sync off) | figures 8 days old | - | stay |

Decisions of the user, not judged: m04, m05, m09, m13, m14, g1-server.

## What "small units" needs

No mark can limit size today: a machine is open for every unit or closed. I am building a row `small.<machine>`: a drained machine takes compile units up to 1,024 MB, two at a time, nothing else. An older scheduler does not know the row and keeps the machine shut.
