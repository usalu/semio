# Tree file attachment and wire parity

The Rust tree builder now groups file records by their target folder, attaches each group in one traversal, and uses an ordered prefix lookup for bundle subtrees. Filtering and search move owned descendants and flatten through references.

On a checkout independently enumerated at 768 TypeScript records in 64 folders, four rotated old/new pairs returned identical output. Median elapsed time went from 238 ms to 41.4 ms. Six public search, list, sort and limit projections also matched. See the ticket inputs `benchmark-tree-file-attachment.py` and `compare-tree-wire.py`. Earlier synthetic inputs under generated paths did not exercise the intended files and were excluded.

Two stored tree digests were stale. The earlier Rust implementation, current Rust implementation, and independently executed Go builder produced identical plain and sectioned wire bytes. Both digests now match those bytes. The Rust suite checks the shared projections and filter vectors.
