# Named worker placement diagnostics

A real fleet test directed to g1-m02 exited before any accepted or declined receipt. The installed client reported only the machine name. That old run supplies no evidence for which prerequisite failed.

The operation schema and client now distinguish unavailable scheduler status, scheduler timeout, absent registration, duplicated registration, invalid platform properties, no ready checkout, and a request group already claiming the worker. The public CLI and MCP wire share the bilingual fault. Cancellation still has its own outcome.

Four tests failed against the earlier implementation. The maintained target-platform and remote-operation suites now pass 39 tests and 605 assertions. A neutral three-case fixture also runs independently through SQLite. The new diagnostics have been exercised through the source CLI and wire fixtures. The existing installed executable predates the change.

At 05:53 CET the public client reported no scheduler registration for g1-m04. Independent signed status showed 15 registrations and no g1-m04, despite a current replica. The same scheduler listed g1-m02. Its subsequent public test passed placement and stopped on HTTP 503 at the cache health check. These are separate admission failures. Neither operation executed remotely.
