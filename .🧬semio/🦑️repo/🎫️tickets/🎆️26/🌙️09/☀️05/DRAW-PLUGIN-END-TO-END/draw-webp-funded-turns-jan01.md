# Draw WebP decode work per turn

The staged Draw image verifier grants 16,384 work units per turn. The original VP8 lossy header quoted 41,088 units for even a one-page input. The original macroblock quoted 33,408. Deeply paged lossless inputs could exceed the ceiling during pixel decoding as well. These were deterministic admission failures under the fixed budget. See [the VP8 audit](webp-vp8-paged-work-stall-jan01.md).

VP8L now derives its pixel and code-length batch sizes from the cost of the retained source and the shared limit. Palette expansion has its own phase. VP8 now advances header probability parsing, macroblock setup, and coefficient decoding independently. Draw’s staged picture verifier uses the shared decoder limit. See [the VP8 implementation note](webp-vp8-resumable-entropy-jan01.md).

The new neutral fixture keeps three lawful still images unchanged inside their RIFF container while extending each encoded file to 1,048,577 bytes. Sharp independently reproduced the expected pixels for lossless, lossy and lossy-with-alpha inputs. The scoped reference suite passed 13 tests and 107 assertions in `20270101T181410214Z-16371-vx948h`. Independent syntax parsed 16 affected Rust sources in `20270101T181410208Z-16373-ptq9gn`. The new native regression asserts progress and the work ceiling on every turn, then exact RGBA. Managed Rust compilation and execution remain pending.

The SVG WebP admission patch is staged separately. Coordinate its merge with native picture model verification and complete cancellation retirement and EXIF geometry review. See [the SVG round-trip audit](svg-webp-roundtrip.md).

The pinned native release producer `20270101T175823340Z-67310-jfjha4` still awaits capacity. The signed crop and browser checks remain attached to its candidate. The Pages checkout still contains the prior preview.
