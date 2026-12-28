# ⏱️ Requests and unit times after 5a8 (27 December, 12:25)

## Requests, measured directly

Live server, hub load about 55, both ways in turns, 6 rounds each (`round-trip-batch.ts`). "Old" sends one request per blob, 32 at a time.

| Blobs | Presence, old | Presence, batch | Release, old | Release, batch |
|---|---|---|---|---|
| 9 | 194 ms | 117 ms | 168 ms | 117 ms |
| 45 | 591 ms | 154 ms | 351 ms | 58 ms |
| 186 | 1,883 ms | 207 ms | 1,566 ms | 56 ms |

Medians. For 186 blobs the slowest old round took 8.8 s, the slowest batch 0.35 s. One request instead of one per blob.

The single requests are also much faster than this morning (186 blobs: 23.7 s then, 1.9 s now). Then the server was reading its index after a restart; this part is not an effect of the batching.

## Whole units: not enough data yet

| | Units | Total p50 | Upload p50 | Away p50 |
|---|---|---|---|---|
| 26 Dec 21:36 to 27 Dec 04:34 | 3,312 | 29.0 s | 4.2 s | 11.1 s |
| 27 Dec 07:00 to 10:45 | 1,184 | 12.0 s | 2.1 s | 4.5 s |
| after 5a8, from 10:58 | 10 | 2.9 s | 0.5 s | 0.6 s |

The 10 units after 5a8 are few and small (0.2 MB median against 34 to 70 MB). The two of them with 60 or more blobs uploaded in 0.6 s, against 6.1 s this morning. No conclusion about whole units from this. Repeat with `offload-compare.py` once at least some hundred units have run.

## Windows to leave out

On g1-m15 Cargo started from an empty Rust partition after 09:15, 10:18, 11:20 and 12:22, on g1-m11 after 12:02 (emergency clean-up; worker-readiness). Hit rates and build times of these machines from around those times compare badly.
