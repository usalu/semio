# Rust control plane progress · 5 December 2026, 13:48 CET

## Release and platform execution

The 643-input macOS release now has a matching optimized Linux ARM64 build. It compiled in 14 min 3 s. Independent build-event checks identified all 258 first-party packages and reuse of all 29 registry packages in its dependency plan. The ELF, SHA-256 6b127f335cd9cb66b205a6eb6bcc9577d47c0ea95abb0c6543930467142f69a3, ran in a real Ubuntu guest and completed both OCI workloads in 12.23 s. The guest capsule independently binds 29 inputs, including the executable, MCP checks and public build-route expectations. Windows compilation still requires physical space above its normal 4 GiB floor, and Windows execution needs a functioning Windows host. Previous Windows PE linking does not close either current gate.

## Verified development changes since the release

- Tree and export now derive identifiers from the selected repository. The predecessor produced different IDs across two caller directories. The successor produced byte-identical public tree and export results in both. On the 32-bundle development fixture median tree time fell from 1,417 to 37 ms, and export from 824 to 31 ms. [Results](tree-export-selected-root.md)
- Scoped file and folder trees now traverse their selected scope. Goal trees read goals and tickets directly. On a 10,800-sibling checkout, seven paired samples gave subtree 479→9.7 ms, single file 506→10.0 ms and goal tree 490→8.2 ms. The candidate matched the original complete public results across the covered scopes, languages and formats. [Results](scoped-tree-projection.md)
- Definition queries now return plain file-level declarations and declarations inside nested sections, with compiler-verified line ranges. A checkout without Git metadata also no longer inherits checkpoints from its parent. The combined development executable passed 22 assertions across these and selected-root identity. [Verification](tree-structure-and-checkpoint-roots.md)
- Snapshot copy now computes a SHA-256 as it writes verified bytes. Six matched 2,556-file captures reduced median complete cold acquisition from 2.20 s to 1.84 s on that fixture. Eight workers interrupted while still receiving input exited in 36–44 ms after the copy protocol changed. [Cold acquisition](fused-snapshot-copy.md) · [Held-input cancellation](snapshot-interruptible-input.md)
- The fleet readiness child now reports measured snapshot work. A separately supervised test kept genuinely advancing work alive and expired a child repeating its counter. Broader regression checks passed 88 tests with 658 assertions. The enrolled Windows machine was last observed restarting with its prior implementation. Its recovery remains unverified.

## In progress

A public Semio task-cache status read currently pays for a full script launch and source materialization. The retained process took 10–15 s in bilingual tests on the shared machine to report one action and 9,431 bytes. The Rust Products Store reader now accounts for physical action and blob files under held read leases, with cancellation and source identity checks. All 17 Store unit tests passed, including absent directories, nested records, links and interruption during traversal. Public command integration is in progress. [Scope and predecessor](task-cache-status-native-slice.md)

The Rust search implementation is also being compared against the prior executable on independent byte-distance and Unicode cases. A second change removes repeated subtree clones during filtering and listing. Performance claims for these two changes await matched public measurements. The macOS/Linux release above predates these newer changes.

## Resources and next release

All four agent slots remain assigned. Physical space, not the number of submitted commands, limits simultaneous platform builds. After retiring verified Linux compiler intermediates, 3.71 decimal GB remained. Older guest capsules share large identical layers. Reclamation is proceeding only where an independent streamed reconstruction reproduces the exact original digest and old consumers can still obtain the data. A fresh optimized candidate will also need space to seal its source. No full-migration completion date is supported yet.
