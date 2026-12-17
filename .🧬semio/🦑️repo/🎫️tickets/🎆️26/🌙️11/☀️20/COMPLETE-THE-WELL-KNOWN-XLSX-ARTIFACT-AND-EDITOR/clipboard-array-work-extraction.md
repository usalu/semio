# Array Work Extraction

The isolated candidate moves the three array work modules to a dedicated leaf and preserves the existing Base facade. It moves the three array fault constructors with their private shared helper into that leaf; the Base editor imports the same constructors. The leaf depends on the existing commands and reference-work leaves without an editor dependency.

The exact candidate and preimages are in `🗑️generated/array-work-cut/paths.json`, with flat SHA-256 named blobs. The exporter requires the six original preimage hashes and the previously tested patch to match before producing the manifest. The source patch covers 12 paths. The moved modules are byte-for-byte identical; the new leaf has five Rust files, 40,042 bytes and 708 active lines. The maximum new source path is 222 bytes.

The independent extraction law passed, verifying all six source preimages, the three unchanged moved files and eight staged lock preimages. The source and independently staged lock patches passed read-only patch dry runs. The lock delta was not regenerated and must be reconciled with the other simultaneous leaf extractions. No native build was run, so compilation and the combined workspace lock remain unverified. No live source was changed.
