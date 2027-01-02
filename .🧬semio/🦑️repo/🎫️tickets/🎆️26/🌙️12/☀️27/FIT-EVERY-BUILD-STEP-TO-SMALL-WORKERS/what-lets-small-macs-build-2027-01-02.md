# What lets the small Macs build? Lane, surcharge or freed memory

2 January 2027, 11:15, lean-builds. Replayed from published values; nothing changed.

**In short:** neither the lane for small calls nor the surcharge for a full swap is the lever. More free memory is: +2.9 GB turns 5 possible 4 GB builds in 20 hours into 222.

## macOS draws the line at about 3.9 GB free
Share of minutes with pressure, last 20 hours, Macs with 16 GB:

| Free memory (MB) | g1-m07 | m10 | m16 | m17 | m18 |
|---|---|---|---|---|---|
| 3,200-3,600 | 99 % | (1 minute) | 99 % | 100 % | 95 % |
| 3,600-3,800 | 95 % | - | 88 % | 83 % | 88 % |
| 3,800-4,000 | 39 % | 13 % | 39 % | 41 % | 15 % |
| 4,000-4,200 | 11 % | 2 % | 15 % | 5 % | 2 % |
| 4,200-4,600 | 1 % | 0 % | 0 % | 0 % | 0 % |
| above 4,600 | 0 % | 0 % | 0 % | 0 % | 0 % |

Our floor (2,457 MB) and the lane (1,024 MB) together end at 3,481 MB, below that line.

## The lane, 20 hours, a 4 GB build of 20 minutes that always wants to run (at most 300)
| Rule | Builds | Small calls that waited | Middle / worst wait | Pressure while building |
|---|---|---|---|---|
| today, 1,024 MB | 5 | 1.2 % | 2 / 13 min | 86 % |
| 512 MB | 26 | 6.3 % | 4 / 18 min | 93 % |
| lent whole after 15 minutes without a small call | 4 | 1.6 % | 2 / 13 min | 87 % |
| lent whole after 5 minutes | 5 | 5.5 % | 3 / 6 min | 94 % |
| only while anybody works | 5 | 1.2 % | 2 / 13 min | 85 % |
| none | 37 | 10.2 % | 7 / 25 min | 95 % |

## Freed memory, today's lane
| Free memory | 4 GB builds | 2 GB jobs | Pressure while 2 GB jobs run |
|---|---|---|---|
| as now | 5 | 64 | 41 % |
| +1.2 GB (assumed for the new sync) | 39 | 252 | 41 % |
| +2.9 GB (and a small `fseventsd`) | 222 | 298 | 5 % |

## The surcharge for swap above 4 GB, seven days
Without it a 4 GB build could have started more often by at most 0.3 points of the week, a 1.8 GB job by at most 3.5 (g1-m15). It stays.

## Limits
- A build holds its whole amount from the first minute; real ones grow into it.
- The gate's own lending of the lane is left out.
- The pressure while building is taken from how often pressure was seen at that much free memory.
- 1.2 and 2.9 GB are assumptions, not measured.
- Small calls: 1,670 real ones up to 1,024 MB, tool servers left out.

Scripts: `lane.ts`, `surcharge.ts`, `surcharge-replay.ts` in `~/.local/share/semio/hold-watch/`.
