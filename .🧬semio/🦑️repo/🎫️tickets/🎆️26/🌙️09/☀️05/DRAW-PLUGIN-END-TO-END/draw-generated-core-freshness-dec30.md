# Draw generated WASM core integrity

A controlled package replaced a newly generated gzip core after compression. The old stage accepted it and paired the replacement's encoded digest with the original core's decoded digest. The regression failed because the expected rejection was missing.

Raw cores are now read once. The compression pipeline measures the exact decoded input and encoded output together, names the gzip by that decoded identity, and records the resulting encoded identity. The pack checks the staged gzip against the pipeline result before a promotion receipt can be issued. Scratch output is removed when packing settles. The existing precompressed path continues to measure its encoded and decoded bytes directly. No packaging speed measurement is claimed.

All ten release-package tests passed, including the replacement regression and plain and content-encoding gzip delivery. The independent controlled release passed inventory and digest-pinned temporary promotion, then passed installed-byte verification.

The [touch Done fix](draw-touch-done-dec30.md) keeps completing a Draw draft when Enter is reassigned to another action. Its 20 mounted tests passed. The [SVG export probe](draw-svg-vector-release-probe-dec30.md) passed its controlled oracle and release fences. Both still need positive verification against the production candidate.

The [startup dependency audit](draw-startup-js-css-roster-dec30.md) found that immediate JS and CSS outside the existing core roster can be fetched on demand after the startup download. Work is underway to derive the startup closure from the held Vite build. The official build jobs were still in host memory admission, and the Pages checkout still contains the previous preview.
