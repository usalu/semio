# What made the hub calm on 1 January 2027

Source: the metric book each machine keeps itself, one value a minute (`ring-history.py`). Load is the hub's own figure. "Waiting" is `metrics.self.publish.duration`, the milliseconds a small Mac needs to write its book into the shared store: a stand-in for how fast the store answers, NOT the length of a sync round. Of the rounds themselves only the last six are kept; those named here were written down when they were read.

| from | hub load | waiting m15 | m21 | m18 | m10 | what happened |
|---|---|---|---|---|---|---|
| 05:40 | 54 | 420 | 438 | 471 | 590 | |
| 06:00 | 65 | 442 | 482 | 468 | 484 | 2,491 git objects go out to all Macs (06:00 to 06:08) |
| 06:10 | 60 | 488 | 674 | 655 | 757 | |
| 06:30 | 48 | 518 | 706 | 526 | 625 | |
| 06:40 | 45 | 547 | 589 | 526 | 652 | my own waiting program asks every 75 s instead of 20 (06:44) |
| **06:50** | **38** | **368** | **373** | **329** | **377** | **lean-builds moves 3,007 dead pool records aside on the hub (06:54)** |
| 07:00 | 36 | 326 | 430 | 375 | 437 | the last four receive-only Macs go off (07:05) |
| 07:10 | 43 | 736 | 623 | 681 | 1280 | tests and types of the round |
| 07:20 | 54 | 406 | 470 | 396 | 502 | the same; worker status stage live (07:21), works only after a restart of the service |
| 07:40 | 35 | 358 | 447 | 463 | 465 | |
| 08:00 | 31 | 239 | 330 | 298 | 304 | |
| 08:30 | 37 | 455 | 516 | 540 | 570 | release build of the second sync program (until 08:50) |
| 08:40 | 39 | 665 | 720 | 654 | 726 | the same |
| **08:50** | **27** | **209** | **236** | **188** | **205** | that build ends; **both pool stages live (08:48:43)** |

**Rounds, as read:** 140 to 290 s in the night (coordinating session). At 07:09 already m18 24 to 32, m15 61 to 85, m21 78 to 109. At 09:04 m18 0 to 11, m15 59 to 91, m21 33 to 47.

## What follows

1. **The largest step came before 07:09,** so neither from the pool stages (08:48) nor the worker status (07:21) nor the sweep (not landed). In that time fall: the dead records moved aside (06:54), the wave of git objects worked off, and the nine Macs off (the last at 07:05). The drop at 06:50, on all four Macs in the same ten minutes, fits the records best.
2. **A second step at 08:50:** two things fell together, the end of the release build and the pool stages. They cannot be told apart from these figures.
3. **Our own heavy work is the other half:** each time we test or build on the hub, the store answers every Mac two to three times slower (07:10, 08:40).

These are times that fall together, not a proof. To prove the first: nothing to do by hand, the stage `the-pool-forgets-children-that-are-gone` keeps the records away now; if the load stays below 30 without our work, that speaks for it.
