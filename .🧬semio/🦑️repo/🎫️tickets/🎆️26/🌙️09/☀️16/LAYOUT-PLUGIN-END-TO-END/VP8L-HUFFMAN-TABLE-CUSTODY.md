# Completed VP8L Huffman Table Custody

A completed canonical Huffman builder can now be transferred from its source slot to a roster-independent table under a grant that pays both slots and the full transfer work. Its original alphabet cardinality and built lookup data are preserved. Incomplete, cancelled, and denied transfers retain the original builder. No unsafe code or allocation is added.

The full RIFF/cache regression builds every table from the Sharp-verified fixture's bitstream, detaches them, overwrites the original channel rosters, and then decodes the same pixels. The roster-independent tables are a prerequisite for a production job, but the normal roster still borrows its meta table during construction and the output owner still borrows literal and cache owners. Those phase lifetimes and their funded retirement remain unresolved.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️normal/📋️roster/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs`. The managed prototype VP8L suite passed 34/34 on 2026-12-12 (run 20261212T220509406Z-16114-8rclxn). Normal roster meta-table validation uses the preserved alphabet size after detachment.
