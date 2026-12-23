# Why writes to the fleet cache "stall", 23 Dec

## Cause
The server is not blocked. Long writes are long for two reasons of their own:

1. **The upload is cut off after 25 s.** A content-blob write has one budget of 10 s + 15 s admission wait that covers the whole upload. In 7 minutes (14:12 to 14:19) 7 uploads were still arriving when the server removed them at 25 s: **1.57 GB received and thrown away**. The client gets 503 with `retry-after` and sends again (9 answers 503 in 8 minutes of the same window).
2. **The answer waits for compression.** After the last byte the blob is deflated before the server answers: up to 11 s for 114 MB (1 to 25 MB/s per blob) at load 31 to 37 on 10 CPUs.

For uploads longer than 5 s, 71 % of the time is receiving. Uploads of 10 MB or more (71 seen): receiving p50 1.2 s, p90 12 s, max 25 s; after receiving p50 1.3 s, p90 7.1 s, max 10.9 s.

## Ruled out
- **Event loop:** 10 lines `event loop stalled` since 06:00 (worst 11.4 s at 08:05), against 295 of 432 profiled minutes with a write over 5 s; 4 of those minutes held a stall.
- **Collections:** minutes with a freeing guard collection have a write over 5 s in 78 %, others in 56 %; only 55 of 788 minutes have one.
- **Write rate:** the busiest quarter of minutes is not worse (50 %) than the quietest (64 %).

The histogram's p99 stays at or below 500 ms in most minutes: the "stalls" are a few large uploads, not all writes.

## Not explained
The two failed health checks (9 s and 13 s). The server's own health timing stays in milliseconds; only one of the loop stalls found is that long. Their times are needed to match them.

## Changes
- **Staged** (`~/.local/share/semio/cache-write-progress-stage`): the budget bounds the time without progress (every chunk and the end of the body start it again), with a ceiling of 10 minutes. Test `🚿️write-progress` with vectors: the slow but steady upload fails without the change and is stored with it; a stopped and a dripping upload are still given up. Server, handover and pressure-relief tests pass (21 in all). Not gated, no typecheck.
- **Proposed, not built:** answer once the raw blob is in place and compress afterwards, one at a time (`🗄️cas/🗃️store` `ingest`). Saves the up to 11 s after receiving. It needs a settle step for short-lived processes, so it belongs to whoever owns the store's compression.

Scripts: `fleet-recovery-upload-watch.py` (watches the temporary upload files), `fleet-recovery-write-stalls.py` (matches the load profile with the guard collections).
