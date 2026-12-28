# Picture limit header reader

The live renderer imported a missing leaf at `📐️picture-limit/📄️header/🟦️.ts`. A local recheck and authenticated peer reads on g1-m02 and g1-m14 confirmed the leaf was absent. Peer receipts were `20261228T025232172Z-17586-1p0cx8` and `20261228T025232161Z-17587-xnzrma`. I authored the leaf with an exclusive create. Its SHA-256 is `63c1c49880b37f17744bb2d05c2a2c8ded71e95d24180ce2cebd785a3c05086f`.

The reader checks the full PNG signature and leading IHDR, using at most 33 bytes. It reuses the existing still-image JPEG segment walker under the existing 256 KiB metadata allowance and reads a complete frame header before scan data. Invalid, unsupported or inconclusive headers return an absent size, allowing the existing picture-limit caller to use its codec. The caller and its file-size and consent policy were outside the edited source.

- A neutral JSON fixture covers PNG, baseline and progressive JPEG, misleading image types, malformed or truncated frames, and the bounded fallback. Sharp independently encoded the valid images and reported the same dimensions. Six tests and 20 assertions passed in `20261228T025334354Z-20810-q78768`.
- The live picture-limit import resolved in `20261228T025352930Z-21541-15l0ng`.
- The repository’s React Vitest configuration imported the live renderer and passed all eight selected World3d Escape cases in `20261228T025423664Z-23167-mopjgq`. This was a targeted, single-worker run. The full renderer production build and a browser were outside this check.
