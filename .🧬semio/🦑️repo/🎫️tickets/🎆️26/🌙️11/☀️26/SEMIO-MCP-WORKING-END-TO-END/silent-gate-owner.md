# Silent Gate Owner

The managed MCP compiler found the retained command calling `StepContext::clear_silent_gate`, an associated function that belongs to `StepLedger`. The current Job context facade reexports the actual ledger; retained command now clears that ledger's original thread-local record before each worker step. The three matching Process3d test calls now use the same owner for clearing and reading diagnostics. No lock or dependency changed.

A concurrent grouped facade export was preserved and the duplicate standalone export removed. The language-neutral fixture and pinned Bun/SQLite source-contract regression failed before repair and passed afterward (one test, ten assertions), including exactly one grouped export and all four caller references. The existing Rust ledger tests exercise clearing, first-gate preservation and ring behavior; they were not compiled during this investigation. The coordinator owns the managed native retry.
