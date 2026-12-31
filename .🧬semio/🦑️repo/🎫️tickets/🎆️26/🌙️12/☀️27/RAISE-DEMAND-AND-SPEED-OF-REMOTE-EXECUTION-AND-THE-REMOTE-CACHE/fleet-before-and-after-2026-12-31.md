# 📈 The work fleet before and after, 31 December 2026 (interim, 17:12)

Marking: **measured** = read from counters or timed; **open** = not measured yet.

## Before: 30 December 04:00 to 31 December 04:00, whole fleet (measured)

| | |
|---|---|
| Units compiled by the machines themselves | 105,694 |
| Restored from the fleet's cache / own stores | 33,141 / 61,582 |
| Units sent to other machines | 6,767 (282 an hour) |
| Lookups in the shared cache | 552,954 found, 943,829 not found |
| Lock files that fit | 10 of 194 (31 December, 13:37) |
| Hub: free disk | 23 GiB (13:42) |

## After (measured so far)

| What | Before | After | When |
|---|---|---|---|
| Units sent to other Macs | 282 an hour | 187, 142, 194, 178, 177, 105, 42 in the seven quarters of an hour from 15:16 on, together 1,025 in 1 h 44 min, about 590 an hour; it follows the work there is | 15:16 to 17:00 |
| Same small carried job, second run | everything compiled | 5 of 5 units restored | 15:39 |
| glTF (602 crates) on another Mac | 5 min 34 s without cache | 13 min 49 s first run (fills the cache), 3 min 51 s second run; both ONE unit at a time | 16:00, 16:11 |
| The same with up to six units side by side | – | **open**, stage live since 17:06:46 | |
| Lock files that fit | 10 of 194 | 194 of 194 | 15:22 |
| Self-started reads of the whole graph | one every 40 to 60 s | none | since 14:49 |
| Status of a change set | 22 to 49 s | 2 to 7 s in the trial; real figure **open** | live 16:57:34 |
| A set of 60 files arrives together | not known | within 5 to 8 ms on each machine | 15:20 |
| Hub: free disk | 23 GiB | 91 GiB | 17:10 |
| Plan for ONE component | no result after 600 s and 1,500 s | **open**, first repair live since 15:52:19 | |

## What was wrong (all found today)

1. Carried jobs never used the unit cache: the booked memory stood in a field the native Cargo does not read. Live since 15:23:43.
2. Carried builds ran strictly one unit after another. Live since 17:06:46.
3. The graph service ran at macOS priority 20 instead of 31 because its job description lacked `ProcessType`. Live since 15:52:19.
4. Every new process walks the import tree again although the stored graph has answered. Repair is being measured.
5. An incoming text replaces an unsent local one on machines that only receive; that tore pairs apart on g1-m17, m11 and m20. Every landing now asks all receivers first; the lasting cure needs the next sync program.
6. NOT a cause: the fixed cache images. The 540 GiB of 17:11 were sizes on paper (`partitions.json` adds file sizes, not blocks). By the machines' own block counts at most about 46 GiB are taken but empty, all in the image `d` on g1-m17, m08, m18 and m22; nothing on g1-m06 and m07. `images-are-counted-by-their-blocks` makes the record tell the truth.
7. A command of ours ended the Claude app and the hub's sync at 06:33:57; seven hours were lost. Rule on the shared page.

## Still open

- Switch of the change sets to `asked`: 1 January, order on `day-of-the-switch.md`.
- Next sync program: private keys stay, unsent work stays whole, a set in one go. Compiled and tested only; no release while four Macs hold about 6,300 unsent files.
- Play: first component in work; heavy final steps of 15 components; release after g1-m11's set.
- Dashboard: overview from the records, then sessions through herdr and pi.
- The way of a single unit to another Mac: about 6 s; goal under 2 s.
- Head start of every `repo` command: about 11 s; goal under 1 s.
