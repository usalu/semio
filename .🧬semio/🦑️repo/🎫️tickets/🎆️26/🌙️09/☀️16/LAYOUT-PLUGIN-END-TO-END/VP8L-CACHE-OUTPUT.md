# VP8L Cache in Pixel Order

The entropy owner accepts cache-enabled green alphabets and hands cache symbols to the output owner. The output owner requires a fresh, fully initialized cache with matching bit width, writes each literal or overlapping backreference pixel in encoded space, and performs a separate paid insertion before proceeding. Cache lookups resume the ordinary pixel write path. Denied and cancelled turns preserve the frontier; completion waits for the final cache insertion. Zero-cache decoding retains its existing route.

The neutral fixture `🧪️tests/🔣️cache-output.json` is a complete simple WebP with two colliding literal colors, a distance-two backreference, and a cache lookup. The correct last color depends on inserting the copied pixel before the lookup. Sharp independently decoded the exact RIFF bytes to [0,0,67,255], [23,0,67,255], [0,0,67,255], [0,0,67,255]. The Rust regression uses captured Huffman rosters and their encoded bit frontier; a general phase owner that derives all tables remains outside this seam.

Managed prototype testing passed 32/32 VP8L tests after the cache-freshness guard was added, including the stale-cache admission regression (run 20261212T215617099Z-9483-2dkp05). Common ImageDecodeJob remains unchanged.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎨entropy/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎨entropy/🎨cache/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎨entropy/🗃️output/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🧪️tests/🔣️cache-output.json`.
