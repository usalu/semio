# 🚦️ Worker readiness, 30 December 2026, evening

State: 19:55, work goes on. "Measured" is read from published records or the machines' own answers; "inferred" is marked.

**In short:** as many workers are ready as at the start (14, 13 of them with a fresh record). The cure for the drop-outs after a restart is built, but nothing of ours has landed yet.

## Numbers

| | Before (18:10) | Now (19:54) |
|---|---|---|
| Say `ready` | 14 of 21 | 14 of 21 |
| of these with a fresh record (m13's is of 23 December) | 13 | 13 |
| Not ready for a passing reason | m06, m15 (first probe round after a restart) | m15 (the same) |
| Not ready for a lasting reason | m01, m04, m05, m08, m09, m12 | the same |
| Longest delay of a report | 787 s (17:49) | 69 s (18:10, sample of 1.7 minutes) |
| Open blockers | 80 | 7 |

## 1. Stage `native`
- **It is held, it does not fail.** The causes shown are of 22 December. No later run is recorded, and m08's 2,859 attempts did not move between two readings.
- **Compile proof of the six fleet programs, 31 December, 00:02: exit 0** (Cargo 9 min 33 s; live with `cache-disk-is-declared-stage`, sum 79f06e0b…, 2 files; nice 19 alone; oldest beat 3.1 s, least free disk 33.2 GiB). Nothing built for installing, published or installed. It proves that they compile, not that they work.
- **Compile proof of the six fleet programs, first run:** exit 101 after 272 crates. Only one error: the build step of `repo-mcp` finds the command `cache disk` neither exposed nor excluded (the command came from g1-m15 at 01:30 today). Cure: `cache-disk-is-declared-stage`; its two tests are green on live too, so the red proof is this build error. The second run, with the cure, is 20th in the hub's queue.

## 2. What makes workers drop out
- Every restart of the readiness role makes a worker withhold everything until its probes answer. 64 closed windows from 18:12 to 19:36: 5 to 316 s, median 10 s (sampled, so each length is approximate). g1-m06 also had one of about 18 minutes.
- Cure: `restart-keeps-its-proof-stage`. A restarted role keeps what its predecessor proved, for at most 30 minutes and only for the same installed version.
- **The first official test run was red** (2 of 12 files): a real fault of our change, an answer could stay unpublished for up to five minutes. Repaired. In a copy, both files fail without the repair and pass with it. The new official run and `would-promote` wait for their turn.
- Not known: which probe was slow on m06.

## 3. Late reports
The dead copies are out of the way (2,798 names before, 48 after). Cure in the code is held in two stages (`reports-do-not-wait-for-code.md`); their tests wait in the queue.

## 4. Stage `dependencies`
Nothing to repair: m07 passed today at 10:47, m16 at 11:18. The messages about `bun.lock` and the large image are older. The memory guard ended 8 runs in 12 hours (m10, m11, m17); all three passed afterwards.

## 5. Blockers
73 of 80 decided: 21 accepted, 49 joined to their cause, 3 closed (the missing file exists, not compiled). Left: six of product plugins and g1-m18-1329.

## 6. Disks
- **g1-m02** went down to 1.38 GiB free at 19:51:55 and was back at 2.77 GiB twenty seconds later. Its sync ran through. It stays tight; a bell rings at 2.0 GiB. Not touched.
- A new git pack of 9.3 GiB went to all machines at 18:12, and the old ones cannot go, because the hub's deletions have been paused since 28 December. Pages: `git-packs-fill-the-workers-2026-12-30.md`, `for-the-user-old-git-packs-2026-12-30.md`, `hub-waiting-deletions-2026-12-30.md`. A trial of the way out is being written as an engine test.

## 7. Mesh program
Plan for number 42: `mesh-42-rollout-2026-12-30.md`. After landing, any worker can take it by itself, so it waits for the user.

## Built, not landed
| Stage | State |
|---|---|
| `restart-keeps-its-proof` | official run and `would-promote` waiting |
| `partitions-say-their-receipt` | ready, types owed; ten minutes after the first |
| gate B `a-service-grant-names-its-standing`, C `a-failed-measurement-counts-in-full` | with Fast landings; types owed; two reds of C need the native release |
| `cache-disk-is-declared` | goes with the native release |
| `reports-do-not-wait-for-code` (two stages) | held |
| `mesh-42` | held; `would-promote` and types owed |

## Needs the user
- `fleet-heals-itself-2026-12-30.md`: the healer's three held changes, the hold on `native`, m01, m04, m05, m09, m12, m13.
- Mesh 42, for all machines, those with unsent work included.
- The old git packs, after the trial, tonight's check of the new pack and the checksums on the workers.
