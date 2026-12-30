# Portable Tender projects with selected files

A .tender.zip can carry the editable Tendering document and selected project files, with or without a retained original. Each selected file keeps its filename and bytes. A file linked to a position retains the position’s stable item ID. The writer requires an original, at least one selected file, or both. An empty selection uses the existing original-only package format with manifest.json, current.tendering and original.bin.

The package uses the same manifest schema and version marker. For every project, the manifest binds the exact Tendering bytes, each selected filename, item ID and file payload, and the optional original’s filename and payload with SHA-256. Every ZIP member must be declared by the package format, and every position reference must resolve to an item. Commercial warning flags must match the Tendering document. These checks detect inconsistent package data, including changes to file bytes in an otherwise valid ZIP.

The package limit is 130 MiB, including ZIP overhead. The Tendering document can use 32 MiB. The retained original can use 32 MiB, or 65 MiB for CRBX. There can be up to 64 selected files, with 16 MiB per file and 32 MiB across the selection. The manifest is limited to 128 KiB for packages with selected files. The original-only path retains its existing archive and manifest bounds.

At the original checkpoint, thirteen targeted portable package and page tests passed, including original-only, files-only and combined archives, Unicode file names, commercial warning retention and rejection of mismatched bytes, declared names and item IDs. Fflate independently opened and rewrote the ZIP members. Ajv validated the extended manifest schema, and Node’s SHA-256 implementation independently checked the package fingerprints. Strict TypeScript checking passed for the package implementation and its new tests.

See [order copies and mandatory integrity checks](order-copies.md) for the latest tests and scope.
