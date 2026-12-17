# Installer Claim Cancellation

The installer held-claim wait had the same delayed check-only cancellation as generic work claims. A deterministic installer test using a held reply and a fetch that ignores abort failed at its 1.5-second guard before the change and passed afterward in 106 ms, propagating the exact thrown error and observing abort.

No existing fleet-fetch utility covered check-only cancellation of a pending transport, so `⏱️checked-transport` now owns the shared boundary. It races the complete transport and response parsing against a timeout and periodic check, aborts on timeout or cancellation even when the transport ignores abort, clears timers, returns undefined for network failure or timeout, and rethrows the exact check value. Work-claim and installer await paths use it; claim handling, retry pacing and stored fallback remain unchanged.

The full work-claim suite passed 10 tests / 37 assertions, including noncooperative timeout, network failure and timer cleanup. The focused installer cancellation, existing unrestorable stored fallback and claim-vector/retry tests passed (1 / 4, 1 / 10 and 1 / 21 assertions respectively). No heavyweight build or runtime was started. Initial claim POST and independent readiness operations retain their existing cancellation boundaries.
