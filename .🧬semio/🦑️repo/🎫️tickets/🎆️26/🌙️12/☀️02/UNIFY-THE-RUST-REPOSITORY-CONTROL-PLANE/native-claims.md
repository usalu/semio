# Native File Claims

The Rust launcher handles `claim add`, `release`, `list`, and `who` before handing off to the build runtime. It uses the shared claim policy and the same append-only event files as Bun. The native command resolves the owner through the session registry or a validated explicit agent, checks the same checkout path boundaries, and reports the established English, German, and JSON results. Existing platform normalizers handle NFC on macOS and Windows. Other targets use the established command when a path or a journal record needs normalization beyond the supported native character set.

The fleet store comes from the environment or machine configuration. A separate bounded probe distinguishes a missing, denied, stalled, or consent-blocked store. When the store is unavailable, the command keeps claims in the machine-local namespace and reports the reason. A reachable store uses the caller's own origin for writes and all visible origins for reads. Failure to write the selected shared destination returns an error. It creates no local claim. The machine-state path resolver also follows the shared UTF-16 length limit and keeps a nested fixture checkout's state in that checkout.

A successful `add` reports the records visible to its invocation. A final fold orders overlapping events by timestamp and then event ID. In simultaneous cross-origin stress, every final fold showed one holder. Some runs showed two immediate grants before both journals were visible. Claim results serve as collaboration advice. The release and landing consumers use the journal state for ownership and warnings. There is no shared writer lock.

## Verification

- The macOS CLI suite passed 61 tests. Linux and Windows GNU type checks passed. The pinned Bun suites passed 19 claim tests and seven machine-state tests.
- The independent Python fold verified ten shared scenarios and eighteen paths without discrepancies. The machine-state routing fixture matched the ten native and Bun path vectors.
- The process harness compared native and Bun output byte-for-byte, using isolated journal roots and separate processes. It verified owner attribution, directory conflicts, the two-hour lifetime, fixed release, ticket and note facts, German warnings, unreachable-store fallback, and refusal to write to an obstructed own-origin destination. Four native processes wrote through competing origin directories in each stress run. The active fleet store was outside the test setup. [Process harness](verify-native-claims.py)
