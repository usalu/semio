# Live Emit Preflight — December 13

The current declaration `Emit` has 16 fields and the live `dispatch_emit_inner` pattern names exactly those 16, with no extras or missing fields. Both currently lack the previously captured `ephemeral_writes` field. This establishes present source agreement only; it does not resolve or validate the separately documented loss of the mounted ephemeral publication behavior.

A bounded lexical scan checked explicit Rust module-path mounts in 14 instance-dispatch files, 168 declaration files and 184 Sourcing files. It found no genuine missing production path. One apparent match is a test-only source whose path uses Rust Unicode escapes; the simple filesystem check did not decode that literal. The audit found no additional definite production compile error. It is not type checking and cannot prove the four component closures compile. No product files were edited and no Cargo build ran.
