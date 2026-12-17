# Fleet Work Claim Cancellation

The check-only cancellation callback was invoked before a held-claim long poll and then only after its return. The authored poll slice is 25 seconds, so the existing 5-second test timeout exposed a real delay. A deterministic test with a held response and a fetch that ignores abort failed after 1.5 seconds before the fix.

During the held long poll the callback is now checked every 100 ms. A thrown value aborts the request and rejects the wait even if fetch ignores the abort; the timer is cleared on every exit and ordinary network failures still fail open. This narrow change does not add cancellation polling to an independently stalled initial `ready` call or claim POST.

The original unreachable/no-credential/cancelled test passed in 358 ms, and the complete work-claim suite passed 9 tests / 32 assertions. No fleet install or setup file was changed.
