# Shared Batch Custody

The socket previously deep-cloned the complete immutable command batch before asking the document actor to submit it, even if admission failed. CommandBatch now retains its original Vec behind a shared immutable owner. The socket takes one share, waits for successful submission, and transfers the same Vec to fanout when the actor has released its share. If another owner remains, it clones rather than panicking or losing a successful relay. Failure and uncertainty do not publish fanout. The byte credit includes the shared owner allocation; no authorization, WAL format, replay or socket gate changed.

The existing engine replay and native log actor tests were extended to check shared fallback while another owner remains and pointer-identical transfer after successful settlement. They are not run because workspace dependencies are unavailable. Registered rustfmt parsed the changed Rust files but its formatting check failed on formatting differences.

SHARED-BATCH-CUSTODY-PROOF.rs extracts the actual shared-owner implementation with a stub row type and checks copy while shared followed by pointer-identical move after release. The managed lightweight rustc attempt failed before compilation because the tool generation could not load and its stored fallback could not resolve the missing @iarna/toml storage image. No proof binary was produced; the generated directory is left for ticket cleanup as instructed.

This is a custody and fanout step for the existing verified one-document edit; it does not supply cross-document parent-plus-genesis recovery.
