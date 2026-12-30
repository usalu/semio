# 🩺️ Fleet readiness reader latency

Symptom: `repo fleet run --on any test-file …` failed with "Fleet observation exceeded 8000 ms waiting for readiness reader".

## Measurements (2026-12-22, macOS, store over NFS, 23 origins)

- Installed reader (`repo --read-fleet workers`, built 2026-12-20), load ~4: readiness after 1.87 s / 1.55 s (`--details`), complete after 2.30 s / 3.58 s. The failure did not reproduce; the reader already read 8 origins at once. Script: `time-fleet-reader.py`.
- Per-origin operations, run one after another (`time-fleet-origin-ops.py`): 84 ms to 3379 ms per origin. Medians: stat 55, open 86, fstat 0, read 3, stat pool/attest/head 91/125/59 ms; maxima 566, 1368, 0, 33, 255/1446/1025 ms.

## Cause

1. Inside one origin, stat + open + read and three heartbeat stats ran one after another, so an origin cost the sum of its round trips.
2. The `readiness` message waits for every origin and nothing bounded one origin, so one slow or hung origin spent the whole 8 s of the consumer. The TypeScript consumer discards rows without a complete readiness.

Point 1 is measured; point 2 follows from the code (no hang was observed live). Heads and enrichment do not delay readiness: heads are sent from their own thread and enrichment starts after readiness.

## Change

- Status read and heartbeat stats overlap per origin; the record is judged by `fstat` of the opened file (non-blocking open) instead of `stat` + `open`.
- `read_parallel_within` (dashboard fleet store): bounded concurrency, unordered publication, per-item patience (`WorkerReadPolicy.originMilliseconds`, 4000).
- An origin without an answer is published as an `absent` row with fault `readiness-unanswered`, leaves enrichment, and readiness completes for the others.

Message protocol and cancellation (process kill, closed channel) are unchanged. The TypeScript records fallback has no per-origin patience.
Tests (prototype): `workers::` of semio-framework-repo-dashboard-fleet, 3 passed, 0 failed. After-change timing against the live store not measured (no new `repo` binary built).
