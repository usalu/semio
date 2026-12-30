# Word comparison memory

The mounted text diff now builds the same comparison using two score rows on the shorter word sequence and a one-byte direction trace per cell. It keeps existing tie ordering, excerpts, page anchors and the four-million-cell limit. If allocating the exact trace or either score row is refused, one coarse change preserves access to the page and its excerpts.

The 2,000 × 2,000 test measured 16,016,004 bytes in one allocation before the change, then 4,000,000 bytes for the trace plus two score rows of 8,004 bytes each. A forced allocator refusal separately verified the one-change fallback. The mounted source matched full output on 3,977 vectors derived from an independent matrix and checked with jsdiff in 20261228T102216573Z-4148-u7o0z1. Six standalone tests ran directly on the mounted Rust module in 20261228T102306261Z-7758-pz5xf7.

Computing and walking a single page pair is still synchronous within its retained step. The earlier incremental prototype needs a paid owner, bounded prefix and suffix scanning, and a cancellation and retirement contract before it can replace that scheduling behavior. No fresh browser result or release binary is claimed.
