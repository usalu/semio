# OS MCP idle staging capacity

A successful initial OS MCP stage now lets the root capacity owner switch to its serving reservation while the gateway waits for the client's first native startup. The capacity owner still waits for all active staging or startup work. The native startup path rebooks before spawning, retains that claim until protocol readiness or settlement, and then allows the serving reservation again.

The gateway can finish preparing the executable, catalog and held component environment before a client sends discovery or completes initialization. Previously the capacity owner received its first readiness notification only from the native child. That delayed the first release of preparation capacity for a successfully prepared session without a child. The regression test reproduced the missing transition in the actual gateway composition. It checks the ordered capacity calls from a JSON fixture and independently compares the number of downsizes to a SQLite activity ledger.

The prototype native executable preparation already has a keyed scheduler. The held checkout and model launch paths bind the original invocation and its live descendant control. The direct catalog launch also runs inside the caller's contained invocation. A shared key for those paths would require an owner that can authenticate each waiter and retain independent custody through cancellation. This change uses the existing per-session capacity owner.

The focused capacity, publication, warm-readiness and staging-ready tests passed through `repo tools exec --light bun -- test` with 18 tests across four files. The regression failed before the production change with no serving transition after preparation. These are capacity transition results. Live sessions were left running, and process RSS was not remeasured.

The targeted Repo MCP test call produced no output for over a minute and was cancelled. Repo recorded the test-runner friction as blocker `g1-m03-285`.
