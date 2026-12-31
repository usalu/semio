# Transfer ownership

Explicit app-owned archive and natural-file commands carry their resolved handle and session into the transfer service. Archive import retains the owner through selection and into the import; natural open retains the invoking session for return and binding. Implicit picker calls continue to resolve their own focus. Plugin-scoped and app View media and snapshot command names now remain guest commands. Explicit archive imports use effect-owner liveness and the exact handle throughout selection and loading; implicit imports retain focus checks.

The language-neutral `transfers` array in `plugin-command-admission.json` drives the funnel test with source instance 7 and focused sibling 8. The same fixture also includes plugin-scoped media and snapshot collision cases. The native Vitest fallback with one worker completed 84 tests across three projects, all passed. A prior default-worker run had 24 passing tests but two worker-fork errors. Repo MCP `test_file` and `typecheck` did not return after several minutes; blocker g1-m21-777 records this. The SQLite oracle in `transfer-oracle.py` independently computes the verb, method and source instance for all four fixture rows and confirms both sibling and different-app focus. The shell-wiring service suite passed 15 tests, including focus drift and retirement during the picker. The focus-drift case reaches a controlled missing-copy failure, confirming ownership admission without claiming a completed import. A complete typecheck remains outstanding.

## Picker and recovery type alignment

Model validation narrows the optional selected file list before validation. Browser recovery copy carries the exact selected saved version (revision, savedAt and bytes), tagged `previous` or `proven`, through to the library so its existing transactional validation can reject stale selections. Repo MCP test-file stalled; the Vitest fallback could not load Bun-specific tests. The installed Bun runtime passed all 43 tests in the browser library and contract suites, including previous/proven selection and stale checkpoint refusal. Project-config typecheck is delegated to the coordinator.

The shell-wiring fixture now models catalog entries with required string `documentId` and `name` fields. Its focused suite passed 15 tests after the correction.

## App Find investigation

Browser and WGPU keyboard admission now gives declared commands precedence over synthetic Find. Browser funnel routes a declared panel Find binding to the existing panel handler. Tool Find arming and live-window focus remain unimplemented; the changes have not been verified by the project typecheck or tests. Native build was not started.

## Native panel Find focus

Panel Find captures its app instance, document generation, selected tab and dock anchor. A separate pending request checks those facts after a frame is acknowledged, then targets the field in that exact presented tab surface. Generic action-line and worksheet Find state are separate. The tab ID is the same surface key used by dock panel painting.

`panel-find.json` and `panel-find-surfaces.json` exercise owner retirement, generation change, tab change, timeout, duplicate field keys and hidden surfaces. `panel-find-check.py` ran five cases through the extracted native predicate and an independent SQLite oracle; it checks three surface cases with SQLite and inspects the exact-surface ledger lookup. This is not a full WGPU integration test or typecheck. The coordinator owns the queued native integration build.
