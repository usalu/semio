# Owned VP8L Output Workspace

OwnedOutputWorkspace moves the encoded Vec, completed Huffman tables, pixel Vec and optional cache Vec into one movable owner. Cache entries are initialized incrementally; each output turn temporarily borrows its own fields to reuse the existing paid literal, overlapping backreference and color-cache state machine. Only scalar snapshots survive a turn. It adds no unsafe code or runtime dependency. A paid finish or abandon returns every allocation and table to the normal image owner for explicit cleanup.

The full neutral Sharp-verified cache/backreference RIFF regression now composes the owned source prelude, all five owned Huffman descriptions and the owned output workspace, checking denied/cancelled turns and exact pixels. The coordinated prototype VP8L suite passed 38/38 on 2026-12-12 (run 20261212T224457123Z-57274-kbswuq).

This remains an integration seam: ImageDecodeJob needs a funded allocator for the raster and cache, owned orchestration across prelude/descriptions/output, multi-item nested grants and RetireOwned cleanup before it can truthfully admit WebP or publish.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎨entropy/🗃️output/🧳️workspace/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs`, and scalar literal/cache state adapters.
