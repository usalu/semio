# Bounded standalone Layout JSON export

Standalone Layout interchange and its registered JSON composer now encode from the existing typed JSON projection. The writer does not build an intermediate JSON document and refuses an output beyond the existing 8 MiB limit before extending its buffer. It reuses the framework canonical scalar and escaping implementations, and exposes cancellation checkpoints at graph nodes and during large text bodies. The interchange route relays actual bytes and cancellation while the extent is unknown, then reports the exact total after encoding. The editor's retained media export still runs through its funded, paged writer.

## Verification

- The isolated Rust writer test passed. The language-neutral fixture compares decoded output to independent `serde_json` for nested arrays and objects, UTF-8, escaped controls, and a text value larger than one writer slice. It also checks the exact byte ceiling, refusal at one byte below the required size, and cancellation before completion.
- The Layout interchange fixture now compares the bounded export to existing text serialization and checks that Layout can parse the same snapshot. A separate case cancels the real interchange route after it reports at least 4 KiB. The Rust files parsed with rustfmt. Running the actual Layout fixture requires the shared Store graph, which still reports unresolved `replay_large_source` and `replay_probe`.
- The integrated release is live and waiting on host graph memory. The Pages checkout still contains the standalone site. The native Layout Open and Tender PDF workflows are pending.
