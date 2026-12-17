# Raster Decode Work and Residency Reuse

The guarded candidate `wgpu-mounted-canvas-raster-bounded-work-dec13.zip` has SHA-256 `de820e29000a5ff0cd1bfe713012c88084e7d1cc5908ef6fa7a8ca7a650ff358`. Coordinator journal replay applied 4,135 events from 19 origins and checked 240 source bases and 10 supplemental sources without a mismatch. All 24 divergent local sources were preserved. Run `20261213T202057452Z-30663-cvuru3` records the replay.

## Texture ownership

Frame commit rotates the three already-owned keep sets. Releasing the previous frame, aborting a candidate, and closing the ledger clear the appropriate slots in place. The existing order keeps old textures protected while the prior frame can still reference them and releases the previous keep set only after packet retirement. The test covered duplicate keys, holes, stale witnesses, rejection of a premature commit, abort, empty commit, post-release protection and reopening after clear.

Across [40 recorded transitions](canvas-raster-residency-reuse-dec13.csv), the exact archived Rust ledgers matched the SQLite state oracle. The baseline allocated and freed 1,361,920 bytes each after construction. The staged ledger allocated and freed zero bytes in the same interval. Run `20261213T201513782Z-25198-6rtdfa` records the instrumented check. GPU texture uploads and retirement are outside this allocation measurement.

## JPEG and malformed sources

The staged JPEG decoder bounds ordinary header turns by the bytes they can inspect and quotes initialization by the reserved action size. Entropy still requires the bounded original loan for admission and settles the bytes actually inspected, including a partial turn that encounters malformed entropy. On the 256 × 192 test JPEG, recorded Work fell from 4,349,162 to 598,105 units over 59,481 turns, with all 196,608 RGBA bytes identical. One-below-quote turns performed no work, and the corrupt entropy case reconciled and retired successfully. Decoder samples were about 15 ms for the baseline and 16 ms for the candidate in this test, which also exercised underfunded turns on the candidate. This is a Work-budget improvement with no full-renderer latency measurement. Run `20261213T202130352Z-31130-utthay` records the results. [Header bounds](jpeg-bounded-headers-dec13.md)

The constant cosine basis preserves IDCT summation order. A separate interleaved benchmark recorded median transform-turn time of 1,153 µs before and 859 µs after. Whole-decode timing changed by about one percent in that benchmark. Six varied JPEGs were byte-identical across the two IDCT implementations. Existing color discrepancies in 4:2:0 samples motivate a separate centered-sampling change. [IDCT tests and benchmark](jpeg-idct-basis-dec13.md)

The mounted private scheduler passed all five sequences against the composed candidate, including malformed Base64 after 425 units of source progress, corrupt PNG, and truncated JPEG. Valid neighbors survived and the failed key was absent before discard. Run `20261213T202130361Z-31129-xfuu94` records the tests. The harness compiles the archived scheduler and codecs with structural draw, prepared input and lease fixtures. [Mounted binary-source report](mounted-binary-content-sequence-dec13.md)

## Runtime status

The candidate remains staged in the ticket. The local Rust image reports no free bytes, remote execution authorization is unavailable, and the fleet status showed no ready worker. A source-matched runtime build and full GPU presentation remain unverified.

## Centered chroma sampling

The successor `wgpu-mounted-canvas-raster-centered-dec13.zip` has SHA-256 `8eedb7ceef6feacb50a9f2ea852defeb14803fd37f41f0454471cdb9841503a9`. Its guard replay verified the same 240 source bases and 10 supplemental sources and preserved all 24 divergent files. Run `20261213T202335234Z-33036-jht35h` records the replay.

Centered 2× interpolation uses the actual component extent at odd edges. The maximum difference from Sharp on the tested baseline and progressive 4:2:0 JPEGs fell from 82 and 76 to 2. Four 4:4:4, grayscale and tiny fixtures remained byte-identical to their original output. The exact combined decoder passed all six checks in `20261213T202355972Z-33376-p3iuda`. Both 4:2:0 images also passed through the exact mounted scheduler and conversion with the private fixture owners. The five-case runs `20261213T202432335Z-33905-2p4awe` and `20261213T202432344Z-33904-2w47az` checked those images as valid outputs following malformed replacements.

The single-axis interpolation check used independent Chromium scaling for odd component extents. The subsequent encoded fixture run covers 4:2:2, 4:4:0 and restart markers. Full GPU presentation remains outstanding. [Sampling oracle and limits](jpeg-centered-sampling-dec13.md)

The follow-up encoded fixture suite closed the single-axis and restart cases for the exact centered decoder. Hand-authored 33 × 19 4:2:2 and 19 × 33 4:4:0 JPEGs matched Sharp byte for byte both with and without a restart interval of two MCUs. The fixtures vary chroma across block boundaries. Both corrupted restart-marker sequences returned reconciled content failures and retired their owners. Run `20261213T202702264Z-36326-lfsi4g` records the results. [Encoded sampling and restart fixtures](jpeg-encoded-axes-dec13.md)
