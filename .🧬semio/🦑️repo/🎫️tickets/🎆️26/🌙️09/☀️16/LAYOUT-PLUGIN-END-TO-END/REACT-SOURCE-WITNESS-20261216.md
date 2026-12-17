# React Source Witness Mismatch

Read-only inspection: both live `🧰️framework/🔨️modules/⏱️trace/🦀️.rs` and frozen cut `6a2d19ea987a` have 6564 bytes, matching the observed side of the reported mismatch. The Cargo-announced 6371-byte checksum therefore identifies a different source version, but the evidence does not establish which cache or process produced it.

The component pass records Cargo dep-info checksum claims, captures matching source bodies, and refuses publication when no retained body matches the consumed BLAKE3 and length. It attempts held-lane recompilation after detecting this drift; the outer retry still observed the mismatch. It is not safe to substitute the current source for the claimed bytes or accept a receipt without its witness.

The launcher supports `repo dev playground layout react prototype --fresh-lane` and forwards the option to component preparation; it cannot be combined with `--source-cut`. A fresh lane fills from the unit cache, so it avoids the prior lane but may still reproduce a bad cached unit. A successful retry must pass the same witness checks. No build or cache mutation was launched during this investigation.
