# Restart Directive Producer Audit

The current tracked source does not establish an authoritative producer for the nonce-based restart directive. A repository-wide search of TypeScript, Rust, MJS, JSON and Python found `readRestartV1` and `restartDueV1` only as imports and uses in the replica; neither export is defined. The attestation schema has no restart or directive definition.

The replica persists `restart-handled.json` with a nonce and compares the requested directive against it before recording `ordered.nonce`. Its Rust attestation test constructs a nonce-bearing directive and calls `write_restart` and `read_restart`, but the repository-wide search found no implementations or producer for those functions. This is a dangling test expectation, not an active writer contract.

The coordinator's observed `supervisor-restart.json` contains `version, originId, by, sequence, wallMs, reason, drainMs`, without a nonce (as reported by the coordinator). No tracked source in the searched files names that file or `drainMs`. The local `loop-blocked-restart.json` is a different watchdog evidence record. The two forms cannot safely be equated or used to infer replay or draining semantics; the writer and authoritative schema for the sequence-based record are absent from this checkout.

No product code, test, directive, live record or running process was modified; no compile or restart was launched.
