# The order for the fleet until further notice

2 January 2027, 11:25. Decided by the coordinating session, figures from lean-builds.

1. **The new sync first.**
2. **Then a small `fseventsd`.**
3. **Until then, jobs of up to 2 GB** on g1-m07, m10, m16, m17 and m18. No 4 GB jobs there by day. What needs more waits for g1-m14 or the night, or is made smaller.

**Why:** macOS reports memory pressure below about 3.9 GB free, on each of these Macs. They have 4.5 to 6.4 GB. What could run there in 20 hours, with today's rules:

| Free memory | 4 GB builds | 2 GB jobs | Pressure while 2 GB jobs run |
|---|---|---|---|
| as now | 5 | 64 | 41 % |
| +1.2 GB (the new sync) | 39 | 252 | 41 % |
| +2.9 GB (and a small `fseventsd`) | 222 | 298 | 5 % |

Replayed with real free memory and real small calls; at most 300 would fit. The gains of 1.2 and 2.9 GB are assumed, not yet measured.

**Not the lever, so they stay as they are:** the floor of 15 %, the lane of 1,024 MB for small calls, the surcharge for a full swap.

Method and limits: `what-lets-small-macs-build-2027-01-02.md`. Which steps need more than 2 GB: `steps-above-2-gb-preset-and-peak-2027-01-02.md`.
