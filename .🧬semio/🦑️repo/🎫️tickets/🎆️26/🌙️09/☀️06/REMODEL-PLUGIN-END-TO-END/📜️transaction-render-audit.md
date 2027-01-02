# Remodel transaction rendering

The imported frame command emits a streamed store transaction identified by `REMODELING_IMPORT_TOOL_ID`; the mesh editor starts a window-scoped ToolRun. `ArtifactView` did not expose the original store transaction, so the render surface now binds its borrowed tool id into the view. Import-specific and any-transaction conditions read that borrow independently, while mesh rendering reads the mounted window ToolRun identity. No transaction data is synthesized or copied.

The language-neutral fixture covers no transaction, import, another transaction and mesh run; a SQLite oracle and source wiring test passed 1 test / 16 assertions. No Cargo build was started; Rust compilation and the render borrow across await remain to be verified by the active native build.
