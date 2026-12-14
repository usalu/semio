# VP8L RIFF Prelude and Full-Stream Regression

The funded `WebpPreludeJob` owns progression from a simple lossless RIFF through VP8L header, supported transform tags, and the entropy cache/meta prefix. It binds the immutable payload, enforces the pixel limit, preserves frontiers on denied or cancelled turns, accepts subtract-green, and refuses other transforms and meta images explicitly. The result gives the exact borrowed payload, dimensions, cache width, transform flag, and Huffman starting bit.

The full-stream regression starts with the independently Sharp-decoded `🧪️tests/🔣️cache-output.json` RIFF fixture, derives the normal green and four simple channel Huffman rosters from the actual bitstream using the existing funded owners, builds the tables, and decodes the literal/backreference/cache sequence to the same four RGBA pixels as Sharp. No captured Huffman roster is supplied. Managed prototype crate tests passed 33/33 on 2026-12-12 (run 20261212T215937220Z-11439-l2x60x).

This is not yet a full self-contained production decode job: the test coordinates the borrowed Huffman and output owners after the prelude. The existing normal roster borrows its meta-Huffman, Huffman tables borrow their rosters, the literal owner borrows five tables, and output borrows literal and cache owners. Storing those mutually dependent live phases inside one movable job would create self-references. The next design needs externally pinned caller-owned workspace or by-value phase transfer and explicit paid cleanup before connecting ImageDecodeJob.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🧪️tests/🔣️cache-output.json`.
