# Scoped Receiving Contract

The managed MCP compiler reported `OriginalReceivingOperation::ReceiveScoped` missing in the Job receiving state. The state already used this operation to require a Source scope, retain typed output, and apply an optional observation after a successful call; the enum and three context callers had not been updated to that contract.

Added the scoped enum case with its run callback and optional observer, classified it as typed, and routed typed work, typed exact receiving, and observed receiving through it. The existing state continues to record observation refusal and settle the Source budget. The observed entry point still checks the issued invocation and confirms only an outcome without refusals.

The language-neutral `scoped.json` fixture is exercised by a Bun/SQLite source-contract check and by a Rust enum/observer test. The Bun check failed on the missing case before the change, then passed (one test, six assertions). The Rust test and the managed MCP build need compiler-backed verification; neither was started here to avoid competing with active builds.
