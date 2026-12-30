# Picture resize with absent or incorrect MIME

The resize offer previously returned early for images with empty or generic MIME, even when their bytes identified an oversized image. It also chose JPEG output from the declared MIME, which could disagree with the actual bytes. `📐️picture-limit/🟦️.ts` now reuses the bounded `pictureTypeV1` sniff; recognized bytes determine decode MIME and output format. The offer retains the original File, the codec sees a correctly typed Blob where needed, and the scaled output has a matching extension. Unknown non-image bytes remain with the command; malformed declared image bytes still fall back when decode fails. The existing header shortcut and cancellation/close behavior remain.

Neutral fixture `🧪️tests/📄️untyped-picture.json` covers PNG, JPEG and WebP with empty, generic and mismatched MIME. Sharp independently writes and reads the real input and scaled output, checking actual format and dimensions; the test also checks bounded small-image preflight, malformed fallback, original ownership, cancellation and close. Red `20261228T171147830Z-63998-lfb5s4`: 9 failures. Live `20261228T171225680Z-65124-0nbz31` and B `20261228T171259939Z-66221-khngz5`: 30/30 pass. B received the exact helper function/import and two test files; no browser or large build.

Configs: `picture-type.vitest.config.ts`, `picture-type-b.vitest.config.ts`.
