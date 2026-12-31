# 🐌️ Why g1-m21 cannot catch up (31 December, 20:05; read only)

**Answer.** Of a round of about 140 s, `publish` takes about 130 s. Applying gets 2 to 6 s and settles about 12 changes a minute. The others sent about 25 a minute in the last hour. The newest source files are always applied first, so older ones sink.

## Rounds (from the Macs' own logs)

| | g1-m21, 18:59 to 19:59 | g1-m15, 19:33 to 19:59 |
|---|---|---|
| time in all | 3,612 s | 1,635 s |
| `publish` | 2,933 s | 1,316 s |
| `follow` (applying) | 127 s | 52 s |
| changes applied | 731 | 821 |
| applied per second of `follow` | 5.7 | 15.8 |
| applied per minute | 12.1 | 30.1 |

The last round of g1-m21 (published 20:03): 209 s, `publish` 191, `follow` 5.7, persist 5.0, status 2.8, git 2.7, fleet 1.6.

## Limits

- Applying is limited by TIME: 500 ms a round, 4,000 ms from 2,000 waiting. Compiled into the program. (Read in the commit nearest to the installed program; that they are the same text is inferred.)
- `publish` has no limit in the installed program: all waiting files in one call. Live's source has a window of 256 paths and lets applying take as long as `publish`, up to 20 s. That needs a native release.

## What is copied again

Contents of the saved lists (g1-m21 19:25, g1-m15 19:30, g1-m18 19:16) touched in the store within five minutes, 20:02 and again 20:04:

| Mac | not on live | on live already |
|---|---|---|
| g1-m21 | 12 | 130 |
| g1-m15 | 279 | 0 |
| g1-m18 | 1 | 9, then 2 |

- The 130 of g1-m21 went live at 19:44 and 19:45. 45 are source files, 85 others (mostly `.md`). Others are applied only after ALL waiting source files.
- Ahead of the 45: up to 503 newer source paths (323 by the hub). Upper bound: some are applied already.
- Files newer than the lists are not counted.

## Senders in the last hour (events, 20:03)

g1-server 923, g1-m16 339, g1-m21 230, g1-m18 99, g1-m07 88, g1-m15 64, g1-m10 7.

## Not used

`reassert-authority` could send content again. It is the healer's repair of diverged files and needs an old content as base, which a new file does not have.
