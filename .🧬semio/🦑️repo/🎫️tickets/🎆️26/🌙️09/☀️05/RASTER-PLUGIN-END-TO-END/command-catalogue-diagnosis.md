# Command Catalogue Diagnosis

The native root constructor eagerly resolves command bindings against `🌳️command-tree/root.json`. The `examples` command remains registered and dispatches to the examples verifier, but the replica `restore` and `intend` bindings lacked catalogue rows, causing startup to panic before dispatch. Both localized rows were added.

The command-tree test now checks literal Rust command bindings against the catalogue. It failed for `replica restore` before the fix and passed afterward (3 passed; 6 native help tests skipped). No separate MCP examples verifier was found. The installed binary requires a later managed reinstall to pick up the fix.
