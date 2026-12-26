# Pacing the progress refreshes: built, measured, no speed gain (2026-12-24)

Patch: `progress-refresh-pacing-on-l2n.patch` (TypeScript only, dry-run clean). **Recommendation: do not take it for speed.**

## What the patch does
- `🔄️ui-refresh/⏱️progress-pacer`: progress refreshes are leading + trailing, latest scopes merged, at least 100 ms apart and resting four times their own duration; the owed scope is always applied, also on disposal. Turns and acknowledgements are untouched.
- `scheduleDemandFrame`: a visible page that gets no animation frame within 100 ms is run by the timer.
- `Paint2dHost`: several `renderFrame` steps per frame within 8 ms.

## Measured: 1000² PNG, same component (the one on 6177), only the bundle differs

| | unchanged (6177) | patched (6179) |
| --- | ---: | ---: |
| pauses over 25 ms between turns | 152 | 33 |
| sum of those pauses | 7.1 s | 5.8 s |
| time inside turns | 1.3 s | 5.4 s |
| last turn with effects (import done in the guest) | **8.9 s** | **8.9 s** |
| rendering bar visible | 8.6 – 10.4 s | 8.6 – 10.2 s |

One run each in this table (a first pair gave bar end 10.8 s against 10.2 s and longest main-thread stall 188 ms against 143 ms). Load average 4–6, other sessions compiling.

## What this corrects
The earlier profile said the 44 ms pauses after partial refreshes cost 6.4 s. They went away for the most part, and the import takes the same time: the waiting moved into the turns. The pauses were not the bottleneck; something paces the whole exchange and is **not identified**. The next step is to time inside the shard worker (between receiving `turn` and posting `result`), which the page cannot see.

The 20–30 s of rendering seen earlier did not show in these runs on the unchanged build either.

## Not measured
500², 2000², brush latency, input smoothness beyond the longest stall above.

## Tests
The pacer's four fixture cases pass via `site/pacer-check.ts`. The vitest file (with the lodash `throttle` comparison) **did not run**: `repo test-file` was still preparing after 29 minutes and I stopped it. Type check: see the wrap-up of this session.
