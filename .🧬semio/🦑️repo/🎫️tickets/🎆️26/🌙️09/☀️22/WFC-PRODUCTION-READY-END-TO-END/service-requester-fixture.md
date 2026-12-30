# Resident service requester fixture

Restored the root-command test fixture with both cases supported by the test’s explicitly stale requester: an ordinary command is refused as abandoned, while a resident service is admitted under its own identity. The existing test checks the expected truth table independently with SQLite.

Focused `repo tools exec --light bun -- test` run 20261226T204244214Z-38313-f3x6pq passed: 1 test, 5 assertions, no failures.
