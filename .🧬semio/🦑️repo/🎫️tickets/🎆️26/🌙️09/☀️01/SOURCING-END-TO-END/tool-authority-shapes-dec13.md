# Typed Operation Execution Shapes — 13 December 2026

The 61bb component compiler reported E0599 at `🔌️plugin/🧵️instance/📄️docs/📥️staging/🧾️typed-operations/🦀️.rs`: `ToolExecutionShape::BoundedOneShot` does not exist in the current ActionBus enum. That enum defines only `Resumable` and `BoundedFirstStep`, each with an existing constructor. The distinct bounded one-shot input struct is not an enum variant. The only other adjacent reference to the removed variant is prose.

The authority gate now exhaustively matches the two actual variants, so a future variant requires explicit review. Existing item, work, output, time, cancellation and freshness checks are unchanged.

The ticket-local `tool-authority-shapes-oracle-dec13.py` and JSON cases first reproduced the stale variant as a failing provider/consumer contract check, then passed after the repair with seven independent SQLite bounds cases. `repo limits` for the changed source passed. The oracle checks source contract coherence and a separate model; it does not compile or execute Rust. No Cargo build was started.
