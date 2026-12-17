# Raster Image Backing Retirement

The five-minute browser cancellation trace showed ongoing guest work. Native tests isolated one concrete source of excess turns. A packed RGBA image reached the generic vector retirement cursor, which retired bytes as logical collection elements before releasing the backing. The repository already has a funded byte cursor for an opaque backing, with separate metadata and physically measured release receipts.

The neutral fixture specifies a 512 × 512 RGBA image, a 1,048,576-byte backing, bodies of 256 and 32,768 bytes, and at most 16 close turns. The test funds each actual cursor demand and compares each receipt with the physical allocator. Before the change the body of 256 bytes took 4,243 turns (20261213T075549586Z-93884-s8wy0l). After the change both budget cases passed, with one full backing release each (20261213T075620466Z-94190-f1hr4i). Nine targeted retained-work and allocator laws passed in 20261213T075711137Z-94767-w5lwcz.

Sharp independently produced exactly 1,048,576 packed bytes and matched a separately constructed RGBA image byte-for-byte, SHA-256 `ff246313b4b087f81579b528a3fb910f3e0af41697d2573606bf485cb07b2c12` (20261213T075524809Z-93687-gm9c1s). This verifies fixture size and format.

The managed browser candidate build is 20261213T075711119Z-94766-n50r61 and its package watcher is 20261213T075719517Z-94916-ayk93y. Port 6173 continues serving the already verified package. The isolated native result measures backing retirement turns. Browser verification will measure cancellation latency with all retained buffers and operation scheduling in use.

The four files were copied out of the replica and read back with these SHA-256 digests.

- `pixel-close-raster-image.rs e1488625ddf7fc681f0225ccdf101c32feadcf3413e1be127e930e5a731b53c1`
- `pixel-close-retirement.rs ae7d95945491b752b9f6a69577fd085a992463dbb23b2e75c44d9277e899cd11`
- `pixel-close-test.rs 140069ce4eb7296386d0a271b72bfdd07dc338f6c1c20132b29519e5d12ede9e`
- `pixel-close-law.json 0a1aca3de49d02672c569a9208c5b82a53e6a532a3c4c2b1d79346aacc3be101`

The unpackaged full pixels suite passed 96 tests and exposed one stale nested decoder close fixture (20261213T075815633Z-95384-yk3gkt). That fixture constructs only generic vectors; the current cold-close policy retires its tiny original in one funded turn, so the case expecting a stall after one healthy turn did not exercise the intended recovery. A corrected fixture and warm run are in progress. The candidate packaging, source verification, isolated preview and browser workflows are tracked independently under 20261213T075719517Z-94916-ayk93y, 20261213T075836232Z-95720-u4ye8m and 20261213T075942209Z-96699-vohlrj.

The repaired independent decoder fixture passed in 20261213T080141307Z-774-gdccej. The fully funded control now proves that the neutral nested owner takes more than the interruption cases' five turns, then the original refusal and physical allocation equality checks run after each cut. [Decoder close fixture audit](decoder-close-fixture-audit.md).

The stock React worker CPU capture sampled the active guest for 8.11 seconds, with 1,146 of 5,438 samples including one of two clock host trampolines. It also exposed repeated guest host-interop and operation-control work. The core has no function names and the measured clock cost does not locate the active retirement child. [Browser runtime and CPU profile](🔬️flatten-runtime-profile.md).

The full managed native pixel and codec suites then passed 3 codec and 97 companion tests (20261213T080449862Z-9119-yr4vdj). Both doc harnesses ran with zero doc tests. A previous attempt passed the same 100 unit tests and could not launch rustdoc by name. The successful invocation used the rustdoc path selected by the repository's Rustup tool. The current React guest remains in compilation; the existing 6173 server returned HTTP 200 again at 08:02 UTC.

The active candidate also includes a skip for the producer-stall clock on empty Worker turns where no producer can stall. The runtime deadline and pool gates retain their time observations. [Clock path and regression evidence](flatten-cancel-clock-source-audit.md).
