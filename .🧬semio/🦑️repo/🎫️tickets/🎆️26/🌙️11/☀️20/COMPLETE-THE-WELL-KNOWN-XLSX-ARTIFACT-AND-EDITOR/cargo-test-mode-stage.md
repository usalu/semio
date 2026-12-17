# Cargo Rustc Test Mode Stage

`stage-cargo-test-mode.py` reproduces a digest-bound candidate for the native Rust wrapper, TypeScript broker and admission schema under `🗑️generated/cargo-test-mode`. It asserts exact base hashes before generating candidates and changes no shared implementation files.

The wrapper parser sets `testMode` only for a standalone `--test` flag after ordinary argument parsing, so an option value equal to `--test` is not a flag and the target triple remains separate. It sends a boolean in its admission line. The post-link tool path explicitly sends false. The schema accepts the boolean for both admitted and cached units; the broker carries it into completed records. An absent field remains unknown, rather than a false attribution: the cached producer and existing callers have not been adapted. No unit key, memory estimate, broker floor or reservation changes.

The staged Rust source includes a direct parser and wire test. An additional executable harness extracts that exact parser and line serializer, checks six language-neutral TSV cases and a response file. Its compilation was attempted through the repo-managed Rust tool in run 20261212T222103252Z-50060-usrtra, but queued behind existing capacity requests; it was cancelled and has not run. Ajv independently validated the staged admit and cached schemas with absent, true and false values and rejected null, integer and string values (run 20261212T222138535Z-50853-fcslgj).

This is a protocol seam only, not a proven unit attribution: cache producers, Rust test execution, full broker integration tests, persistent identity, package/target metadata matching and atomic scoped evidence remain outstanding. Neither the staged owner selector nor this seam changes the current 3005 MB admission estimate.
