# Owned VP8L Literal Phase

The owned literal phase moves five completed roster-independent Huffman tables into its own custody under a paid admission. Each paid turn constructs a temporary borrowed view of the existing literal decoder, records its resulting scalar state, and releases the temporary borrows before returning. It retains no references to its own fields, uses no unsafe code or new runtime dependency, and retains the existing backreference and cache handoff behavior. Terminal or handoff state can transfer the owned tables out through a separate paid operation.

The neutral Sharp-verified complete RIFF regression now moves its actual parsed tables into this owner, verifies denied and cancelled turns, emits the first two expected literals, and reaches the fixture's real backreference symbol. The existing borrowed output route still runs the entire image. Owned output, cache/backreference custody, and automatic production phase orchestration are still required.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎨entropy/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎨entropy/🔐️owned/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs`. The coordinated prototype VP8L suite passed 34/34 on 2026-12-12 (run 20261212T220929348Z-19818-q06spl).
