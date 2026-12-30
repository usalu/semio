# Borrow-free terminal validation position

TerminalValidationCursor now stores locale and phase, row and stage only. Each step receives the index and reads its snapshot. The production synchronous validator invokes this cursor directly after the following phase. Callers must supply the same logical index and snapshot throughout; position ownership does not enforce that identity or make mounted validation cancellable.

The neutral terminal fixture records five inspected conflict steps. Its Rust regression asserts Send + static and reconstructs the index per call while comparing ordered bilingual conflict output to the full synchronous validator. Independent SQLite fixture oracles for terminal, reference and requirement rules passed 3 tests / 9 assertions in 20261228T191940535Z-76724-2m4j38. These oracles include conflict, status and validation rules but are not an execution of the Rust cursor. Native compilation and the mounted asynchronous path remain unverified.
