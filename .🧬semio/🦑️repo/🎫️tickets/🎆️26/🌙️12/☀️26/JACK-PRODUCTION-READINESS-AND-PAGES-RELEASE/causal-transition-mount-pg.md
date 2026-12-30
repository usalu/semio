# Causal transition comparison mount

The missing `../../transition-row-comparison.rs` is a redundant package-root mount. The authored bounded implementation is already live at `🧰️framework/🔨️modules/📡️replication/🔗️causal/transition-comparison.rs:6`, mounted and re-exported by `🔗️causal/🦀️.rs:122–123`. The crate root already exports that component with `pub use component::*`; a second source file and type are unnecessary.

The production transition candidate invokes the existing `new` and `advance` with the same row, grant and work interfaces, and the mounted `committed_undo_transition_requires_the_whole_original_row` law invokes `new`, `advance` and `result`. Stage `🗑️generated/pg` removes only the missing redundant mount and duplicate re-export. The checked-out package root matched live at staging. No source was copied or reconstructed and no Cargo process ran.

Focused validation when capacity permits: `repo stage cargo <ticket>/🗑️generated/pg --language en -- check -p semio-framework-replication-causal`, then the real Flow producer and mounted transition law. This evidence establishes the missing mount's source-level resolution, not a successful build or full semantic validation.
