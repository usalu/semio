# Scoped trusted module proxy

Updated the existing suite to use tracked Bun loopback upstreams and current scope, index, manifest and file contracts. It exercises projection, route and origin checks, revocation during transfer, provenance, byte length, client-side digest verification and schema-defined concurrent file response limits. Loopback servers are stopped after each test.

A red regression showed that a scope provider which never resolves leaves all request slots occupied after the request aborts. The proxy now races the scope read against its signal and removes the listener when settled; aborted requests return 503 and release slots. The test fills all eight policy-defined slots, aborts them, and confirms a subsequent request returns 200.

Focused run `20261229T151018718Z-23449-6efy4u`: 20 tests passed, 54 assertions. The repository test-file path was cancelled after starting a source snapshot and prerequisite, and the focused typecheck was cancelled while waiting for memory, to avoid competing with active builds.
