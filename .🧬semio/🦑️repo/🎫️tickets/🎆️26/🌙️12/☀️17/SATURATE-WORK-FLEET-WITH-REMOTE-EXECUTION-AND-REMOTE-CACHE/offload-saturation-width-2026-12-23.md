# Width steps of the fleet-only baseline, 23.12

A verdict run is one answer of a worker with a verdict (ledger answers not counted).

| step | time (local) | width it really had | verdict runs per min | declined | serving workers | conditions |
|---|---|---|---|---|---|---|
| 4 | 12:47, 30 min | 4 | 1.6 | 52 % | 1-16 | missing-tool live |
| 8 | 13:17, 15 min | 8 | 3.5 | 53 % | 14-16 | best so far |
| 16 | 14:17, 15 min | 16/8 | 1.2 | 90 % | 14-16 | pinning fixed, no danger |
| 32 | 14:32, 15 min | 32, some 16/8 | 2.3 | 94 % | 2-16 | hub observation timeouts, danger on m08 |
| 8 | 14:48, 15 min | mostly 4 | 0.3 | 93 % | 2-14 (mean 7.5) | 3 landing declines, m14 danger twice |
| 12 | 15:03, 15 min | 12 | 1.7 | 86 % | 2-15 (mean 10.1) | no danger |

The 8 and 12 repeats are not comparable: the 8 step ran mostly at 4 while the fleet re-promoted. Permanent width: 8.

## Workers re-promote after every landing

At 15:19 15 of 16 workers were `promoting` (not serving until promoted: new code), for 80-180 s each. Serving fell to 1-4 several times between 14:48 and 15:20
while landings ran. This limited the later steps more than memory did. Also `port.withJournal is not a function` failed readiness stages (blockers of g1-m11, 14:43-14:55).

## Memory danger

| worker | time |
|---|---|
| g1-m13 | 13:42 |
| g1-m10 | 13:58 |
| g1-m11 | 13:58 |
| g1-m16 | 14:10 |
| g1-m15 | 14:13 |
| g1-m08 | 14:44, 14:47 |
| g1-m14 | 14:56, 14:59 |

- Each episode shows in one 30 s sample only; every worker was out of danger at the next sample, without action.
- No daemon or role is shown to have suffered: the `promoting` states at the same times follow code installs. No watchdog kill was looked for on the workers.
- One agent blocker on g1-m11 (14:57, "warden cancels every unadmitted cargo and large grants are never admitted") is an hour after that machine's danger; no link is shown.
- Admission and unmeasured files: the grants sampled near the episodes were `lent` `fleet:action` and `fleet:test-file` grants of 124-730 MB, a few seconds old, measured 0-119 MB or not yet.
  These samples cannot show whether their real peaks exceed the bookings. That the baseline caused the danger is not established.

## Permanent run

Resumable (`offload-saturation-baseline.ts ... forever`), width control `offload-saturation-width.py`, processes listed in `🗑️generated/offload-run/pids.json`.
Its grants have priority `lent` (the background class). Width 0 while the hub is at danger or below 28 GiB; workers at danger or below 9 GB get nothing.
It steps down on a new danger, a declined landing or clearly more declined agent units.
