# Sealed Promotion Single Flight

The trampoline imported `claimBackgroundPromotionV1` and `nameBackgroundPromotionV1` from the sealed promotion owner before either export was available. The single-flight suite failed at module load, and the launcher served its previously sealed snapshot during background refresh.

The promotion owner still read `waitMaximumMilliseconds` after the sealed policy adopted distinct follower and current-command bounds. The bounded-wait tests also needed `promotionWaitVerdictV1` and `promotionAdoptsV1`.

The existing per-entry SQLite transaction now owns the background claim. A random generation token guards the process handoff and release. A busy promotion lock suppresses duplicate launches. A claim awaiting handoff expires at the existing refresh debounce. The trampoline carries the token and releases it on failed launch. A race regression exercised six processes, stale-token handoff and deletion, an exclusive holder and a blocked handoff.

The promotion wait path now uses the current follower and current-command policy bounds, records capture start in receipts, adopts an eligible peer capture and serves a sound drifted snapshot to a non-demanding follower after its bound. The existing bounded-wait suite passed 8 tests and 108 assertions, including its independent SQLite model and real lock tests. The single-flight suite passed 5 tests, the light-command trampoline test passed, and the ticket claim and wait tests passed 6 tests. A `repo cache status` smoke exited successfully using an existing sealed snapshot. The documented explicit promotion then succeeded and published snapshot `5d2382c916f6` from the live tree.
