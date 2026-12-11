# Layout Retained Output Transfer

The current ChunkRope transfer_demand and transfer_one methods compiled with a minimal paged-read and grant boundary double. Seven neutral sizes (0, 1, 512, 513, 4096, 4097, 8209 bytes) reconstructed their original bytes and produced the expected 4 KiB chunk widths; denied capacity or copy grants produced no move or receipt. The pinned-Rust run was 20261210T225139767Z-34391-wo8wf2. An independent SQLite recursive-range oracle matched all seven chunk sequences in 20261210T225156432Z-34720-d4ymz2.

This covers the actual transfer logic and receipt/no-progress decisions against a boundary model. It does not exercise real PagedList source grants, physical page retirement, ArtifactOutputChunks handoff, the host drain, cancellation or browser download. Generated source and binary were removed; fixtures and scripts remain.
