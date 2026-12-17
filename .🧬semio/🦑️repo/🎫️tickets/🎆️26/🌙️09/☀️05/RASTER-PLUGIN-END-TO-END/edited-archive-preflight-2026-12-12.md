# Edited Archive Load Preflight

The historical 5073 captured edited archive is 2,098,734 bytes. This is not a measurement of B12. The current WGPU session route awaits read and load of the archive; the TypeScript archive transfer waits 32 ms after each pending/running response, in addition to actor and worker work, and runs admit/poll/ack to completion. The size is not a completion estimate.

The prior 45ee trace observed operation 21 report completed 3,366, 16,554, 187,114 and 397,034 at polls 2, 3, 16 and 32. The prior audit states this is a composite completion count, not raw bytes or work. That run did not complete within 120 seconds. Older 5073 remained at 593 and faulted at roughly 30 seconds; different runs cannot establish throughput or explain B12.

The current tracker has a 30-second unchanged-progress ceiling and 64 unchanged polls, with both reset on same-receiver committed input advance. A live, progressing load can exceed 30 seconds. A queued send with no answer may not reach the poll watchdog. The current B12 run 20261212T050200298Z-90111-2j69nu logs edited image-e2403ec2d0e77c4e and Viewer create, but contains no RASTER_VIEWER_TRANSFER entries; it cannot distinguish a slow running load from an unanswered ledger send. Existing opt-in transfer trace samples bridge, send-before/after, status and completion and queue trace separates queued actor turns.

No browser or build was launched.
