# Warden checkpoint ownership fixtures

Added the missing language-neutral ownership.json and windows-ownership.json alongside pressure-checkpoint/🧪️tests/ownership.test.ts. POSIX vectors cover nested owners, a stale grant, missing parent, missing birth, duplicate PID and bounded retention. Windows vectors cover exact millisecond identity, nested ancestry, stale PID reuse, missing parent or birth, and equal parent/child birth, which is not a valid Windows ancestry edge.

The existing tests use SQLite recursive ancestry as an independent link oracle and assert missing evidence separately. A focused standalone execution of the Windows SQLite query against all six expected fixture link sets passed (repo run 20261220T170112705Z-23057-8pt7hp). This validates the fixture expectations only; the full checkpoint implementation and its tests are pending the V2 implementation. No production code or schema was changed.
