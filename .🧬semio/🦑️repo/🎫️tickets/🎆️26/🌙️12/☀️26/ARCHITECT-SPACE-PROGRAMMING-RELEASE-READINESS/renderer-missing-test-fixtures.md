# Renderer missing test fixtures

The requested-utility lifetime.json and spawned-program library-attachment.json imports lacked files in the live renderer tree and inspected retained /Users/ueli/.l/3f08/c cuts. Their replacements are newly authored neutral cases, not claimed recovered originals.

The lifetime fixture covers first sight, unchanged and hidden requests, retirement and a new ledger, unavailable utilities, clearing, and stale revisions. A separate SQLite window-function oracle evaluated the expected trace. The library fixture covers absent and foreign-app bindings, explicit keys, distinct and duplicate candidates, and ambiguous unkeyed selection. The existing document-owner test independently checks every case using SQLite.

The focused Bun run passed 4 tests and 64 assertions, including both SQLite checks. A direct Vitest invocation failed before loading the suite because it lacked the repository's required Vitest policy (receipt 20261228T062643557Z-59978-8k92wl); the governed repo test-file request for the actual renderer suite did not return after more than 90 seconds and was cancelled; it produced no test verdict. No native build or engine retry was started.

A ticket-owned minimal jsdom Vitest configuration subsequently ran the actual requested-utility source suite: 1 file and 6 tests passed, receipt 20261228T063131529Z-72599-zw5ojm, exit 0.
