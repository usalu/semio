# 🗜️ Should a Mac with much compressed memory get no new job? 1 January 2027

**Proposal: yes, but from 5 GB compressed, not 6. At 6 GB the existing checks already refuse almost everything.** Nothing was changed.

## What the choice sees today (read)

- The load report a Mac sends to the scheduler holds the pressure level (normal, warn, critical), the free memory of its ledger and its own yes or no. It does not hold the compressed memory.
- Critical pressure excludes a Mac. A warning only makes it less preferred; for checks and tests it can refuse when little room is left.
- The sampler does turn compressed memory into pressure: warn from 35 % of the memory (5.6 GiB on 16), critical from 55 % (8.8 GiB). But only when less than 15 % of the memory is available. With more available, compressed memory is ignored there.
- A Mac's own admission also charges compressed memory and swap together, from a share set in its policy.

## What foretells pressure (measured)

Fifteen 16-GB Macs, 20,643 single minutes from about the last day and a half. "Let in": pressure normal and at least 4 GiB available, which stands in for the real admission.

| Compressed | Minutes | Let in | Pressure within 15 minutes, of those let in |
|---|---|---|---|
| below 4 GiB | 9,817 | 9,693 | 20 % |
| 4 to 5 | 3,309 | 2,583 | 59 % |
| 5 to 6 | 3,008 | 733 | 86 % |
| above 6 | 4,509 | 0 | none let in |

## The recorded jobs (replayed)

There is no record per job for the whole week. These are the ones with a record, 30 December 18:28 to 1 January 05:45.

| Compressed at the start | Carried jobs | Green | Red | Stopped at a limit | Lent units |
|---|---|---|---|---|---|
| below 4 GiB | 125 | 63 | 39 | 23 (18 %) | 3,992 |
| 4 to 5 | 2 | 0 | 0 | 2 | 122 |
| 5 to 6 | 13 | 3 | 4 | 6 | 65 |
| above 6 | 4 | 1 | 2 | 1 | 1 |

- **Limit of 6 GB:** 4 carried jobs and 1 unit would have waited or gone elsewhere.
- **Limit of 5 GB:** 17 carried jobs and 66 units. 7 of the 17 (41 %) were stopped at a limit.
- At each of the five starts above 6 GB, another 16-GB Mac was below it. Whether that Mac was open, ready and free was not checked; many were closed by a mark.

## Limits

- Our carried jobs were sent on purpose to calm Macs, by name. They say little about jobs the scheduler places freely.
- How the lent units ended is not recorded in the logs used.
- "Red" was not split into faults of the code and other causes. Some stops were our own.
- A carried job raises the compressed memory itself. The numbers show what goes together, not what causes what.

## The proposal in detail

- No new job or unit for other Macs from 30 % of the memory compressed (4.8 GiB on 16 GB); open again below 25 % (4.0), so that it does not flicker.
- A running job is not stopped for it. A Mac's own people are not affected.
- The load report carries the compressed memory, so that a refusal names it.
- Before landing: one day of counting only, what the rule would have refused and whether another Mac was free.

Scripts on the hub: `~/.local/share/semio/rce-watch/replay-compressed.py` and `compressed-foretells.py`.
