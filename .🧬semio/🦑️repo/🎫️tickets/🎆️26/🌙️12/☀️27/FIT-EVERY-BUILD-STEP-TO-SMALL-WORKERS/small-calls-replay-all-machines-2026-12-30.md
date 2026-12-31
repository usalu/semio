# 🛤️ small-calls replayed over all workers

30 December 2026, 22:40. Calculation only. 12 readings of the published records over about 8 minutes, 14 workers, live's TypeScript decision, room calibrated per reading to the published `grantableMegabytes`, every booking at `bookedMegabytes` (what the gate charges).

**Recommendation:** land the light front first; from small-calls take only part C (inline scripts); hold the 256 MB lane back and replay again once the front runs.

**Against 256 MB:** no earlier page gives a reason for more than 256. But the lane's purpose (`hostLightLaneV1`: small calls start at once, whatever heads the line) would then cover one call of 256 MB; `command` (1024) and `test-file` (512 to 768) lose that promise. A snapshot replay cannot show what that costs under a long head.

## The table

Distinct waiting calls that the change would let start (**earlier**) or stop (**later**), out of 57 seen.

| Case | ≤256 | 257–512 | 513–1024 | 1025–2048 | service | later | room, median |
|---|---|---|---|---|---|---|---|
| stage whole | none waited | +3 | 0 | 0 | 0 | 1 middle (1025–2048), 1 service | −256 MB |
| stage, if every waiting `command` ≥1024 were an inline script | – | +2 | +7 | +1 | 0 | 1 middle, 1 service | −256 MB |
| part C alone, the same upper bound | – | 0 | +2 | +1 | 0 | none | 0 |
| part C alone, lower bound | – | 0 | 0 | 0 | 0 | none | 0 |
| front at 100 MB, live policy | – | +4 | +8 | +3 | +7 | none | +1.9 GB |
| front at 115 MB, live policy | – | +4 | +8 | +3 | +7 | none | +1.9 GB |
| front at 100 MB and the stage | – | +4 | +8 | +3 | +5 | none | +2.0 GB |
| front at 115 MB and the stage | – | +4 | +8 | +3 | +5 | none | +1.9 GB |

"Room" is the spare memory of the decision; live's median is 0.

## The questions

**1. Small earlier, middle later.** The stage moves 3 calls of 257–512 MB forward and puts 1 middle call and 1 service call back. No call of at most 256 MB was waiting in any reading. **By how much is not in the records:** they show how long a call has waited, never how long a run lasts. As a scale only, assuming the call would have started when it arrived had the room been there: median waited so far 31 min for the three gained, 2 h for the middle call put back.

**2. With the light front.** The picture turns: about 20 calls start and none is put back. The stage on top adds nothing in calls (20 against 22; 2 fewer services); it only lets the 257–512 MB calls in at more readings. Services of 100 to 115 MB count as small under the new lane again and fill it, so the 256 MB it withholds today disappear.

**3. Part C alone** costs the middle nothing, but its gain lies between 0 and 3 calls: **the records do not say which `command` is an inline script** (no command line is published).

**4. TypeScript or installed `repo`.** Not published. Inferred from the memory a waiter holds: at least 80 MB, TypeScript; at most 60 MB, native. A change of policy reaches a native caller only if its program takes the checkout's policy (open, see `a-call-that-fits-does-not-start-2026-12-30.md`); freed memory reaches both.

| Calls gained | TypeScript-like | native-like |
|---|---|---|
| stage whole | part of the 3 | part of the 3 (14 of 26 admissions across readings) |
| front at 100 MB | all 513–1024 and service calls | all 1025–2048, most of 257–512 |

## What a light front would be charged

By the gate's rule a levelled service is booked at `min(admitted, use + 128)` and never below its use. So the front is charged what it asks, 100 to 115 MB, **as long as front and native server together use no more than that.** The front uses 34 to 50 MB (measured by remote-cache-exec). Native `repo mcp` processes on the hub hold 12 to 14 MB resident (read now; not footprint, not a worker, not behind a front). So 48 to 64 MB: it holds.

| Machine | services | booked today | with the front | saved |
|---|---|---|---|---|
| m10 | 8 | 2,869 MB | 800 to 920 MB | 1.9 to 2.1 GB |
| m15 | 7 | 2,479 MB | 700 to 805 MB | 1.7 to 1.8 GB |

The 1.9 GB told to the main session stands: on these two machines booked equals reserved. Not counted: the preparer while it runs.

## Limits

- A snapshot: a call let in does not take room away from later readings. Counts are calls, not time.
- At most 16 waiters and 8 grants are published per machine; grants beyond 8 are taken as equal services.
- The replay admits 3 calls under live's rules that in truth wait; they are left out of the gains.
- The front is modelled as every unlabelled service of at most 600 MB booking 100 or 115 MB and using 60 MB, with the freed use added to the available memory.
- Scripts: hub scratchpad `snap.py`, `all.ts`.
