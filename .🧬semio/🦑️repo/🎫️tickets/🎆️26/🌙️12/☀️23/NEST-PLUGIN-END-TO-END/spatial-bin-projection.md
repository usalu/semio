# Spatial projection bin lookup

`bodies_in` used a linear search through every visible container copy for each placement. It now builds a `BTreeMap` once, preserving the first occurrence of duplicate bin keys and skipping missing bins. The language-neutral scene fixture covers out-of-order, duplicate and absent keys; the Rust scene test checks the actual projection and the Three.js oracle independently checks the fixture.

A single synthetic optimized Rust benchmark on this machine, including construction of the index and comparing outputs, measured linear versus indexed lookup at 0.009 versus 0.017 ms for 200, 0.716 versus 0.206 ms for 2,000, and 16.407 versus 1.368 ms for 10,000 rows and bins. This isolates lookups and is not a full scene measurement; host load and allocation overhead affect timings. `spatial-bin-bench.rs` retains the benchmark input. Three.js fixture passes. The repo Rust test-file operation remained pending during this work.
