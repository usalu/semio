# Store replay source recovery

The Store backbone declares `replay-large-source.rs`, `replay-source.rs`, and `replay-ordinary.rs`; none exists in its current directory. The Store unit test references `ReplayLargeFrameSource` and `ReplayOrdinaryAdmission`.

A recursive filename search of the frozen cut `/Users/ueli/.l/3f08/c/aeadff32f6b8` and `.cache/f/lost` found none of the three filenames. A search of lost metadata found no references to those paths. A content scan of 4,062 Rust and JSON files under `.cache/f/lost` found no definition of `ReplayLargeFrameSource` or reference to the missing module. No authored exact source was restored.

No focused test was run because there is no recovered source to test. Native capture remains blocked on the missing source.

## Additional source and API search

The sole current framework call sites are in the Store test: `ReplayLargeFrameSource::{new,append,seal,view}` and `ReplayOrdinaryAdmission::{admit,ready,advance}`. `replay_source` has no direct current framework references beyond its declaration. The test exercises incremental retained allocation, document scoping, and a borrowed decoded envelope; `replay-frame.json` defines malformed and canonical wire cases, but neither establishes the missing full implementation contract or file sizes.

A Rust/JSON symbol scan of `/Users/ueli/t/s26` found no matches. Rust symbol scans of `/Users/ueli/t/lost-2026-12-27` (1,162 files), `/Users/ueli/t/merge` (705 files), and `/Users/ueli/Documents/.semio-recovery-20261227-024651` (69,453 files) found no matches. A read-only Git history search of reachable HEAD for the missing path and `ReplayLargeFrameSource` found no commits. Searching all refs fails because an unrelated remote ref points to a bad object. No exact implementation was found.

## Narrow implementation

Implemented the three backbone replay modules using the existing canonical mutation frame parser, funded paged-byte backing and span append, and the retained causal batch receiver. The source binds its input buffer identity, ordinary admission validates source and document scope before yielding a borrowed row, and both retained owners expose controlled retirement. Added a fixture-driven Rust test against the existing backbone codec and an internal wire-core dependency.

A separate Node check passed all 14 canonical replay-frame vectors and verified delegation to the native frame parser. The dependency path resolves. The Store integration test dry-run routes to the entire Store test crate; it was not run. A standalone Rust check was cancelled while waiting for cargo memory admission, before compilation. Rust compilation and runtime behavior remain unverified.
