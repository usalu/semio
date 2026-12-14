# Movable Owned Huffman Description Workspace

Huffman description progression is now split into reference-free phase state and short-lived source/roster borrows. The existing externally pinned HuffmanDescription API delegates to this shared state. OwnedHuffmanDescription instead moves a caller-owned encoded Vec and roster Vec into its own custody, runs each normal/simple parser or table builder using transient borrows, and returns both original buffers and a completed independent table through a paid finish. A paid abandon returns the original buffers while disposing unfinished table state. No unsafe code or runtime dependency is used.

The full neutral Sharp-verified RIFF fixture composes the owned-source prelude and all five owned Huffman description phases, preserving source and roster custody and checking denial/cancellation at each frontier. This does not yet embed the full WebP decoder in ImageDecodeJob: owned output/cache workspace state, allocator funding, nested item grants and integrated retirement remain open.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs`, and scalar parser state adapters in the Huffman dispatch, simple and normal modules. The coordinated prototype VP8L suite passed 38/38 on 2026-12-12 (run 20261212T224049258Z-52669-2gxbx4).
