# EN1993 Case Storage

The EN1993 SQLite snapshot stores ordered compliance case rows, numeric input rows with exact IEEE-754 words, and text input rows in three relational tables. Rust and TypeScript projections reconstruct and validate ownership and order. The typed snapshot archive preflight and borrowed-record admission account for the added root and nested rows. The artifact wrapper carries cases in both directions. Fixtures and tests cover cases, exact negative zero, independent SQLite edits, and a dangling owner.

Python's independent SQLite engine accepted all 47 tables, preserved the negative-zero word, passed `integrity_check` and `foreign_key_check`, and rejected a dangling case text owner. Schema metadata independently measured 62,312 bytes.

The `repo test-file` invocation for the Rust and TypeScript SQLite tests remained stalled without output; the Bun fallback also stalled at initialization. A direct `cargo check` was refused by the repository compiler ingress, which requires the repository launcher. These suite results remain unverified and should be rerun through `repo` once its runner is available.
