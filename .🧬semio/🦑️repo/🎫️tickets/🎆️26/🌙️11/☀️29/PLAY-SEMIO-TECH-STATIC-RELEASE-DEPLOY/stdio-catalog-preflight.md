# Stdio Catalog Preflight

The catalog definition preparation command now validates the checked-in generated catalog Rust against the exact renderer used by composition preparation, before writing its existing compressed definition output. The independently callable definition API defaults to its previous behavior; only the real command opts into the additional validation. A mismatch fails with a preparation instruction. The input is read through the existing physical-path and preparation-observation authority.

The production preparation fixture tests both existing examples-present and examples-absent cases: standalone definition preparation remains usable without the Rust output; command-mode validation rejects a missing file, accepts the generated file, and rejects a deliberately stale target gate without altering the existing definition output. The regression failed before implementation and passed afterward. The existing independent TOML oracle and SQLite fixture checks remain active.

Verification: two Stdio test files, eight tests and 244 assertions passed through `repo tools exec --light bun` in 1.1 seconds. `repo test-file` was prevented from starting by an unrelated edit-health wait; its request was cancelled. No frozen capture or release process was changed.
