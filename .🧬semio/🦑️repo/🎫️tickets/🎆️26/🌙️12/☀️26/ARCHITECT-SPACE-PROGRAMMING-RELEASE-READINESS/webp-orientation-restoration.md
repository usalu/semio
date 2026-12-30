# WebP orientation restoration

The missing owner was exclusively created after checking it was absent. It reads RIFF and EXIF using bounded Blob slices and applies the eight orientation transforms while drawing. The language-neutral fixture covers all orientations.

- Managed light Bun run of the new orientation test: 9 passed, including comparison of parsed metadata and oriented pixels with sharp/libvips (receipt 20261228T181451567Z-11279-oww5g1).
- Managed light Bun run of the existing long odd chunk and declared RIFF boundary regression: 1 passed (receipt 20261228T181457041Z-11614-a8avrg).
- The initial managed test-file request remained queued without a result and was stopped; blocker g1-m02-528 records the delay. No heavy compile was started.
