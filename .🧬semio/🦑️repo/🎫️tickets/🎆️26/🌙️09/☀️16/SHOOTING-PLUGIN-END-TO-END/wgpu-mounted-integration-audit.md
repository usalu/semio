# WGPU mounted raster integration audit

The parser adapter checks at least two retained items, consumes one for its continuation slot, then checks at least two again. With a fixed turn grant of one or two items it always returns pending. A token turn additionally needs two child items plus one failure escrow item after that continuation charge; a fixed three-item turn can also stall at that phase. The actual frame context grant must be shown to supply enough or those state transitions must be split into independently paid turns. Relevant locations are scene-interaction/🧾️mounted-parser.rs:22-25,37-43 and raster-sources/🦀️.rs:195-205.

RasterSourcesParser::step_reader at raster-sources/🦀️.rs:127-130 sets self.failed on every inner parsing error. The adapter at scene-interaction/🧾️mounted-parser.rs:47-52 accounts an owned failure slot and any native error progress, but the failed-field mutation itself is not included. A syntax error such as UnexpectedByte carries no retained progress. The error path must quote and settle the actual failed-field write and any other mutated progress while preserving the original error owner.

This review was source-only. No Rust build or source edit was performed.
