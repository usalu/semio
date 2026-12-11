# Shared Worktree Ingress Schema Check

The tiers schema initially lacked `EventDaemonPolicy` and `EchoRevertPolicy`, although TypeScript and Rust consumers read both. A concurrent change restored both before this investigation edited the schema. The restored values match earlier ticket evidence: macOS `fseventsd`, `ps -axo pid=,lstart=,comm=`, a 15,000 ms interval, a 10,000 ms timeout, and an echo-revert window of 120 seconds.

The existing fixture validates against the restored schema with Ajv in strict mode; it contains eight event-daemon vectors and eight echo-revert vectors. This check did not run the TypeScript or Rust suites or restart any process.
