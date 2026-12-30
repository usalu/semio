# Render scoped source admission

Registered producer receipt 20261229T194115042Z-65071-4zrm0p captured cut 3b400d261033 whose projections source declares the explicit path 📌️scoped/🦀️.rs but whose directory is absent. Live projections declares the same path and the 1066-byte source exists. This is a missing source at capture, not an implicit emoji module path.

The repository WASI source-closure resolver directly reproduced the frozen refusal and resolved the live file in 20261229T202853089Z-96358-vxtryp (four assertions, SQLite-backed check). The live file is untracked in this checkout (20261229T202926232Z-8668-hbbn4u); the next managed source cut must be checked for its inclusion. No product file or lock was modified and Rust compilation remains pending.

The persistent regression now keeps the live production closure check and tests missing/present module resolution with an in-memory synthetic source map. SQLite checks the resolved leaf path. It no longer requires the retired snapshot directory and passed five assertions in 20261229T203415814Z-98511-kjmr7n. The captured-cut observation above remains historical evidence.
