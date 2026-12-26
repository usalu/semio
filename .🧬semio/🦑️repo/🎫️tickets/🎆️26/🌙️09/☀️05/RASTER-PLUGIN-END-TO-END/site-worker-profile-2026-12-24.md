# Where a 1000² import spends its time, measured inside the shard worker (2026-12-24, about 19:35)

Copy of the 6177 site (`/private/tmp/p6/site-prof`, port 6180). Only the copy's shard worker JS was changed: host calls counted and timed around `WebAssembly.Suspending`, polls and yields timed in the drive loop. Turns are paired by `requestId`. **Machine load during the runs was about 10 (ten `rustc` processes).**

| | first import | second import, same session |
| --- | ---: | ---: |
| done (last result) | 10.6 s | 10.6 s |
| inside the worker, guest entry → exit | 9.76 s | 9.81 s |
| … in `actor.api.poll` (first polls + drive polls) | 4.88 + 4.84 s | 4.76 + 5.00 s |
| … yields between drive polls | 0.04 s | 0.05 s |
| host calls / time suspended in them | 3,644 / 0.04 s | 3,428 / 0.05 s |
| `original-turn-receipt` messages | 2,642 | 2,544 |
| turns | 739 | 686 |

A first run with the host-call probe only: 635 turns, 67 ms total queue wait before guest entry, 0.7 s total reply hop.

**The time is WebAssembly execution**, roughly 1,300 polls of about 7.5 ms on this loaded machine, with a few long ones (270–980 ms: a command page, a `message` and a `surface-visible` turn).

| Hypothesis | Verdict |
| --- | --- |
| a) a task round trip per JSPI host call | **rejected**: 0.05 s over 3,400 calls |
| b) each turn ends early and waits for a macrotask | **rejected**: yields 0.05 s, queue wait 0.07 s |
| c) baseline-compiled code until tier-up | **rejected**: the second import is as slow as the first |
| d) load from compilers | **open**: to be repeated in the quiet window from 20:00 |

## This corrects two earlier statements of mine

`site-import-profile-1000-2026-12-24.md` said 0.66 s inside turns and 8.7 s waiting, and blamed 6.4 s on partial refreshes. Both are wrong: that measurement paired each result with the last posted turn in page order, which is not valid when turns overlap. Paired by `requestId` with the worker's own clock, the import computes.

## What follows

The lever is in the component: how much work the import does per poll, and how fast that code is (profile the guest; check what the few 300–1,000 ms polls do). TypeScript changes cannot remove this time.

## d) Quiet window, 20:02: no `rustc` running, load 4.2–4.4

Done 11.0 s; inside the worker 10.0 s (first polls 5.09 s, drive polls 4.87 s, yields 0.03 s); 3,563 host calls, 0.03 s suspended; 702 turns. **The same as under load: hypothesis d is rejected.** (The other three open browser tabs and servers were idle.)
