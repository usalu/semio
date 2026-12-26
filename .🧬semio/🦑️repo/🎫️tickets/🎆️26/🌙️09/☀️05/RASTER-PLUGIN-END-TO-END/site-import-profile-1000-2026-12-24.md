# Profile of the 1000² PNG import (variant 2, port 6177, 2026-12-24)

Recorded in the page at the `Worker.postMessage` boundary. The browser pane ran as a background page (animation frames about 1 per second), so only worker traffic and timer delays are reliable here, not paint times.

## Numbers

| Measure | Value |
| --- | --- |
| Guest turns (page → worker `turn`, `result`) | about 590–630, finished 9.4 s after the file was picked |
| Time inside turns | 0.66 s in total; median below 1 ms, p90 1.4 ms, longest 17 ms |
| Time between turns (page side) | 8.7 s |
| `original-turn-receipt` messages | 2,454 (about 4 per turn, about 900 bytes, one-way) |
| Other traffic | 2 `original-succession` round trips; the store worker gets 4.0 MB and 5.1 MB at 8–9 s |

**The import is waiting, not computing.** About 93 % of the guest phase is between turns.

## Where the waiting is

146 turns return exactly one effect: `send-message` to the shell asking for a **partial UI refresh** (`.partial … composite … image … layers …`). The next turn then starts about **44 ms** later: 6.4 of the 8.7 s. Another 31 gaps of about 39 ms precede a `surface-visible` event after a result with one effect.

No `setTimeout` between 8 and 120 ms is armed during the import, so the 44 ms is not a timer: it is what the page does with the refresh before it drives the next turn (below the long-task threshold of 50 ms, so no long task shows).

## Lever (not implemented)

1. The turn drive should not wait for a shell refresh before the next turn (apply it beside the drive, latest wins), or
2. the guest should ask for a progress refresh at most every N ms instead of after nearly every slice.

Either removes most of the 6–7 s. Batching host calls is **not** the lever for the import: no 106-byte calls cross between page and worker here (if they exist, they are inside the worker and included in the 0.66 s).

## Not measured

The render phase after 9.4 s (compositing in the surface engine, one bounded step per animation frame) because of the background throttling.
