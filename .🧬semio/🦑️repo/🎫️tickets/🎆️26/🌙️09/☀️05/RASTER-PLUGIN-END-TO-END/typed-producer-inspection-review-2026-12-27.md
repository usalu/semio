# Typed producer and Inspection review

In retained snapshot `/Users/ueli/.l/raster/o/3f08/c/70c689444833`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/🎟️typed/🦀️.rs` still contains the exact reported invariant refusal in `produce_action`: it compares retained action pointer, length and factory identity between turns. This guard alone does not establish whether the December 25 refused-command-then-import sequence still reaches it. No explicit regression case for that sequence was identified in the scoped Raster and plugin source search.

The scoped search did not identify a targeted regression for the Raster Inspection 128-node failures. A time-travel panel comment separately describes a shared 128-node surface budget, but that is not evidence that the Raster Inspection issue is fixed or still reproducible.

Next release gate: on this exact build, run Set Active Example without an argument, then import an image; verify the refusal is recoverable and import succeeds. Exercise Inspection with a representative populated Raster document and verify it remains usable without the node-limit fault. Capture errors and input sequence if either fails. No browser or build was run in this review.
