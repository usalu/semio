# 📦️ Hand-over for the window at 06:30, 29 December 2026

Eleven stages, 86 files, in this order; `landing-order.py`: "every stage follows". Checksums: `~/.local/share/semio/rce-logs/20261228/pile-0630.sums`. Types: joint check by the main session (result below).

| # | Stage | Files | What it does | Tests (with the stage) |
|---|---|---|---|---|
| 1 | removal-stops-at-mounts-r3 | 4 | a clean-up no longer deletes outside its folder when a folder is swapped for a link | 13 of 13 |
| 2 | disk-recovery-unknown-stays-r4 | 6 | unknown folders in the cache are named, not deleted | 8 of 8, 2 of 2 (again at 04:12) |
| 3 | give-back-meagre | 5 | an image that would give back little is left alone | 16 of 16 |
| 4 | clean-up-says-what-it-won-r2 | 7 | a clean-up says what it freed itself | 12 of 12, 6 of 6 |
| 5 | slow-answer-r2 | 21 | a slow cache is waited for as long as the unit is worth; "no answer" is no miss | 19 of 19 three times, 5 of 5, 10 of 10 |
| 6 | failing-worker-pauses | 7 | a machine that fails five times in a row pauses | 20 of 20 |
| 7 | held-back-counts-rounds | 15 | a machine cut off from the cache takes no jobs; the hold counts rounds, not requests | 18 new green, neighbours as live |
| 8 | relay-room-and-sealed-code | 12 | change-sets: no pack without room, sealed code in use stays | theirs, green |
| 9 | client-counts-in-batches | 2 | counters written every 2 s instead of byte by byte | 4 of 4, red on live |
| 10 | store-notes-a-read-once | 6 | the access throttle keeps its minute | 4 of 4, red on live; store 76 of 78, the two red ones also with live's text in that copy |
| 11 | fleet-status-tests-compile | 2 | tests only: a crate that did not compile since 20 December | 17 of 17 (3 ignored), run together with hub-keeps-more-free-r2 |

Stages 1 to 4 were run together beside live: no test red only with them.

## Restarts

Cache, scheduler and the agents of the workers restart by themselves (cache after about 5 minutes, scheduler after quiet time). Stage 11 restarts nothing. Every stage except 11 changes tool files, so the workers renew their tools: expect `implementation-behind` for some minutes. The relay is not restarted.

## Not run

- Tests that start real Cargo builds (`unit-cache/🛰️fleet/🧪️tests`), for stage 5.
- Banned tests; tests with real disk images; the relay itself.
- Stage 11 without the text of hub-keeps-more-free-r2.

## What I watch afterwards

1. Hand-over of cache and scheduler without a gap; nobody without an answer.
2. Machines: failures in a row, holds, `implementation-behind`.
3. From 07:00: MB written per second by the scheduler (before: 2 to 4), the cache and the whole disk (53), slow phases an hour (23, median 11 s).
4. From 10:00 and 14:00: the hour figures with the load beside them.

## Out of this window

hub-keeps-more-free-r2 (12:30, its schema was missing two fields), local-builds-book-disk (12:30, lean-builds), cas-writes-every-byte (12:30, in work). The four clean-up stages behind `store-cap-counts-the-store-r3`: not before 30 December.

## Landed

By the main session, 04:45:51 to 04:50:43, before the window. Joint types: 86 files, 0 new errors, peak 3,199 MB. Order for taking back if needed: slow-answer-r2 (builds stand waiting for the cache), failing-worker-pauses and held-back-counts-rounds (workers get no jobs although they are well), store-notes-a-read-once (the collector removes what was just read).
