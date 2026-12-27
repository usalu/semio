# Lossless WebP import gate, 2026-12-26

Added a fresh-page release scenario that creates a lossless 96×80 WebP with Sharp, independently decodes it, supplies it to the real Import Image picker harness with `image/webp` and a `.webp` name, and compares the full 512×512 Sharp-decoded exported composite with the centred source pixels.

Light Bun test (run 20261226T211539485Z-82022-4676s9) exercises the gate with a mocked page, checks the name and MIME in its real payload, decodes those bytes and uses Sharp `extend` as an independent composite oracle. Runner transpilation passed. The candidate Chromium scenario has not been run; this is not evidence that the actual import succeeds.
