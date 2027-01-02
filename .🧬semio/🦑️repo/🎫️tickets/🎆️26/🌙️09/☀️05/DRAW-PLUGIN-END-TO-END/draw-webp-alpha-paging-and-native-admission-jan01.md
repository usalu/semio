# Draw WebP paging and release verification

VP8L preparation now reserves capacity separately from initialization for transform maps and Huffman arenas. Each initialization turn writes at most 1 KiB. Invalid group counts are refused before allocation. The fixed-size color cache declares its initialization work.

The separate WebP alpha plane allocates funded 4 KiB pages as needed. Raw alpha borrows one encoded page fragment per turn. Compressed and filtered alpha processing advances in bounded chunks. New Rust tests cover the first funded page in a logically large alpha plane and exact pixels across a page boundary. Ajv validated the language-neutral 75 × 67 filtered-alpha fixture and Sharp independently reproduced its exact RGBA. The scoped WebP reference run passed ten tests and 94 assertions in `20270101T175149071Z-49138-5tspge`. An independent grammar parsed 14 live and staged Rust sources in `20270101T175149065Z-49137-5dcluk`. Native compilation and execution remain pending.

VP8 lossy color planes and the contiguous RGBA output require their own allocation and traversal analysis. The experimental color-plane edit was withdrawn pending a bounded predictor and filter design. See [the VP8 plane audit](webp-vp8-plane-carve-jan01.md).

The authored SVG writer rendered normalized oriented WebP fixtures with zero differing RGBA bytes in Chromium and WebKit. It consumes upright scene pixels and embeds an upright PNG for this case. See [the browser comparison](webp-svg-browser-evidence-jan01.md).

The staging helper was restored and checked against readiness, token, revision, and payload cases. The live Draw entry linked all 2,384 authored modules with no missing imports in `20270101T174823447Z-9728-5n1pby`. See [the staging helper evidence](staged-ready-commit-restoration.md).

The pinned native release producer `20270101T154044468Z-79109-yjhixr` passed capacity admission, refreshed the staged lockfile and failed at the descriptor emitter source scan. Its DSL schema encoder declared `canonical_pack` while the source module was absent. The candidate, browser acceptance, crop verification and promotion stopped for this run. The Pages checkout still has its prior preview. New native WebP ingress and decoder changes require a fresh native verdict and a release that includes them.
