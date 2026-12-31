# Native build admission and cleanup witnesses

A host sample without an available-memory value now keeps the recent overhead-growth timeout in force. A fresh sample with enough headroom permits a new growth request. The regression initially sent two requests where the SQLite decision permitted one. The native admission tests replay scarce, missing, and recovered samples.

Cleanup witness verification snapshots the caller's supplied directory and root identities as plain data and checks them against the existing witness schema before comparing them. The case for an existing shared lease is now represented in the native storage options type.

Bun passed 12 tests across the overhead and creator witness suites. The repository TypeScript check passed for four affected sources. The cleanup tests exercise the verifier with controlled filesystem observations.
