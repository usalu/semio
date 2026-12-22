# Restart-hold expiry fixture

The sole failure in run `20261221T025919484Z-67844-i1jnga` is a fixture clock mismatch. `🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/⏳️restart-hold/🟦️.ts:109–121` creates a real hold at `now`, then asks the collector to remove the lane with the **argument** `now + restartHoldMilliseconds` while the actual wall clock has advanced only milliseconds.

`claimLaneCollectionV1` (`🧵️lane/🟦️.ts:267–274`) evaluates the supplied planning timestamp and obtains the lane claim. `removeLaneV1` then intentionally rechecks liveness, restart hold and active build under that claim using **fresh `Date.now()`** (`:278–284`). At the actual clock the hold is still active, so removal correctly returns false. The earlier assertions in the test confirm removal is refused while the hold is active. This final reread also protects a lane if its hold was renewed after a stale collection plan; changing it to trust the supplied future planning timestamp would weaken that safety.

A correct test would separately prove refusal with a future planning timestamp while real time remains before expiry, then arrange an actually expired hold in an isolated fixture or control the real-clock dependency consistently before expecting removal. The existing independent Python oracle (`:51–57`) covers policy planning with its explicit synthetic clock, not the physical final-removal recheck. The current failure is not evidence that an expired real hold prevents collection, nor that it is removable before real expiry. No source was edited; no production process or disk state was changed.

## Fixture correction

Updated only `🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/⏳️restart-hold/🟦️.ts`: first assert that a synthetic future plan cannot bypass the actual still-live hold, then temporarily set `Date.now` to the same expiry for the final isolated removal and restore the original function in `finally`. The production collection owner and its final clock recheck are unchanged. The earlier red run is `20261221T025919484Z-67844-i1jnga`; the full focused restart-hold package passed 8 tests and 105 assertions in `20261221T030123892Z-71108-7il2nw`, including its independent Python oracle.
