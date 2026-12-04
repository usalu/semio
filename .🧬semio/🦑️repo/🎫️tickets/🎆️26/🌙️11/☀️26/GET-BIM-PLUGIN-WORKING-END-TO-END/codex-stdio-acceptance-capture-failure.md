# Stdio Acceptance Captured Reexport Failure

The `bim-final-stdio-tests.log` Cargo invocation failed with E0432 and exit 101 before either test target ran. It reports 467 units and snapshot `sha256:39f9dd8dd10d`; 27 live files changed during the run, so that result is bound to the captured tree.

Captured `/Users/ueli/.l/3f08/s/repo-3` defines public `ArtifactDerivedOperationBirth` in `🏪️store/⚙️engine/🔭️derived-replay/🧩️operation/🦀️.rs:9`, but `🔭️derived-replay/🦀️.rs:42` declares the module privately and lacks its public reexport. `📥️lifted/🏪️store/🦀️.rs:249` imports the symbol from `semio_os_store_engine_derived`. Live source now has `pub use operation::ArtifactDerivedOperationBirth;` at derived-replay line 43. A fresh source-bound run is needed to verify the correction and actual acceptance assertions.

Read-only audit; no compile or source edits made.
