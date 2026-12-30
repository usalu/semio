# Structured report SQLite projection

The Rust projection writes ordered report sections, nested bullets, and historical entity IDs into the shared relational schema. The reader indexes bullets by report and section ordinal, enforces dense ordering, and rejects unconsumed rows. Native admission accounts for nested rows and values; forecast and reader paths retain cancellation checkpoints.

The Rust round-trip test uses the shared language-neutral report fixture and queries physical SQLite through Bun. Python's SQLite executed the canonical DDL and confirmed 687 tables and the expected bullet columns. Rust compilation and the Rust/Bun integration test remain unrun; a rustfmt syntax check was queued behind machine capacity and cancelled.
