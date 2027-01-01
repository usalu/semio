# Atomic Hub acknowledgement release retry

A terminal atomic Hub acknowledgement cleared its flight and shifted the group before the durable ownership release. When release refused an inconsistent retained-byte ledger, the exact group and flight had already disappeared, and retrying the same acknowledgement could not settle them. The real acknowledgement plus durable-owner regression reproduced the lost flight in 20261231T203340554Z-67161-r4gl52.

The terminal path now obtains the head rows without shifting, releases them, then retires the flight and head group. The transient/missing-blob retry path still clears the flight and schedules retry as before. The test verifies an Applied-only frame remains pending, both exact rows and the same flight survive refused release without an event, the same accepted+persisted acknowledgement then succeeds once, and a duplicate is refused. The existing actual owner and SQLite acknowledgement suite passed 2 tests and 27 assertions in 20261231T203419959Z-77388-0l72s2. Independent Python SQLite row-selection verification passed in 20261231T203359116Z-72051-h4d6dx.

The owner test uses the in-repository IndexedDB double and a synthetic socket/flight. It does not establish cross-release predecessor concurrency, automatic replay of a transport frame after an exception, request identity, or committed-echo exception safety.
