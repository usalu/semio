# Archive and atomic storage audit

The SpaceBundle stores source and computed documents as bounded versioned `.semio` archives, including owned members. Config remains a separate pack/spr pair. Source references use the watcher's existing relative-reference policy, including nested paths. Watch capture compares complete source/config snapshots and bootstrap decodes the captured archive before planning. The bundle native law covers absent, malformed, oversized, child round-trip, computed round-trip, and canceled replacement. Its neutral fixture is `🏃️run/🗃️space-bundle/🧪️archive-storage.json`.

The native Pack atomic helper now exclusively creates an owned staging file, removes it on precommit refusal or error, and has a last cancellation gate immediately before rename. Once rename succeeds, it returns success without a fallible post-operation checkpoint. A pre-existing colliding stage is never truncated or removed. The neutral `🎒️pack/🔌️io/🧪️tests/🔬️native-unit/atomic-contract.txt` feeds native refusal and commit laws. An independent in-memory SQLite CASE oracle returned `old` on refusal and `new` on commit. This oracle validates fixture semantics, not filesystem implementation.

Pinned rustc parse-only passed the modified bundle, watch, bootstrap, Pack I/O and Pack I/O test source; fixture include exists. Native type checking and native execution were not run while the concurrent React build occupied capacity. Atomicity across the Run metadata and node files is separate work. Best-effort cleanup can still fail if the OS refuses removal.

## Local filesystem probe

The pinned Rust compiler built the current `io_operation`, `write_bounded`, `AtomicStage` and `write_atomic` definitions against a minimal transport checkpoint fixture. On the local filesystem, 14 cases: 11 cancellation checkpoints, foreign stage collision, rename error, successful commit through the final checkpoint. Extracted definitions SHA-256 `654a65137f5e2f19967db96d5ed5d9964612e0bd52c9aee67875be4048544e88`. This probe exercised actual filesystem side effects with a substitute policy transport. The full Pack I/O crate tests remain pending.
