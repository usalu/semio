# Replication Retained Source Boundary

The g1-m14 window-kits run reported that its captured `semio-framework-replication-retained` production closure used 9 files and 262,502 bytes against its 262,144-byte gate. Its source snapshot digest was `sha256:1d9ef54cd14e`. The observed failure applied to that captured closure.

The current live production closure was checked with the actual `readRustSourceClosureV1` implementation and empty production cfg, using the retained crate library entry. It contains 9 files, 260,222 bytes and 1,811 active lines against limits of 32 files, 262,144 bytes and 4,000 active lines. The live closure has 1,922 bytes headroom and is 2,280 bytes smaller than the reported capture. No source owner change or boundary increase was made because the current production closure does not exceed the limit. The lightweight check does not prove a future remote snapshot or full compilation.
