# 3D native verification 2026-12-20

The current interaction topology still calls `refresh_cache`, and time-travel schema visibility still parses and caches schemas at runtime. The `ArtifactTopologyView` and compile-time `shows_inputs` changes described in apub26 are absent. The current publication stall witness increments only on changed checkpoint or nonempty ownership receipt; the `publication_frontier_moved` work-based change described in anak27 is absent.

The cached December 15 20:48 3D original-emission test failed at `addBrushObject` publication turn 67: actual requested/released heap was 280,528/240,808 bytes, versus 14,704/25,032 posted. Test result 0/1. This is a historical binary and does not prove the current source behavior. The cached December 15 19:06 Nakagin `world_relocate` test ran over 40 seconds without a verdict and was interrupted to bound resource use.

No Rust changes were made. The anak27 report identifies its positive-work diagnosis as an inference. Counting work alone as semantic progress could suppress the stall fault for a repeated funded no-op; a reliable fix needs evidence that the actual projection frontier advances, and a regression distinguishing that from a spin. Current-source native compilation is blocked by the missing locked Cargo dependency documented in `native-verification-dec20.md`.
