# Existing Pages startup measurement

On 2026-12-26, a fresh headless local Chrome instance loaded the existing Pages checkout from Python HTTP server over localhost, at 1440×900, software rendering enabled. One run reached a canvas and the default icon label in 2,250 ms. This is a DOM availability proxy, not a proof of painted geometry or interaction readiness. At subsequent network idle plus one second, 60 recorded responses totaled 34,351,119 response-body bytes. This is not a network transfer-size measurement; the server used no compression and response bodies may count repeat requests. It includes responses after the readiness proxy, and the number is not attributable exclusively to time-to-ready.

The largest bodies were three Shooting WASM gzip parts (8,388,608, 8,388,608 and 5,849,317 bytes; 22,626,533 combined), a JavaScript chunk (7,133,941 bytes), an entry JavaScript file (1,054,336 bytes), and component JavaScript (832,922 bytes). The base GLB appeared twice at 284,436 bytes each in the captured responses; check request methods and caching before concluding that it is downloaded twice. The single cold-profile localhost result has no statistical or real-network representativeness and says nothing about the unreleased build. Script: `startup-perf.ts`.

## Compression opportunity

The old staging JavaScript chunk `chunk-DWncerrY.js` is 7,133,941 bytes; Python gzip level 9 produces 1,991,430 bytes, a potential 5,142,511-byte (72%) transfer reduction if compression is negotiated. The localhost server did not compress it; this does not establish whether deployed Pages already does so. Inspect actual `Content-Encoding` before making a hosting change. The 22,626,533-byte WASM parts are already gzip-compressed; generic HTTP gzip is not a comparable opportunity. The current Shooting Vite file delegates to the shared framework configuration; no source-level change is established as safe or necessary by this measurement.

## First decoded preview baseline

The parameterized `startup-perf.ts <base-url>` script measures File menu and scene canvas visibility, then waits for the first icon image to decode. It reads completed, same-origin Resource Timing entries at that point. Set `CHROME_PATH` for installed Chrome, or use Playwright Chromium when provisioned. Run the script through `repo tools exec --light bun --` with the package served over HTTP.

On the existing Pages tree, one fresh headless Chrome run over localhost reached the visibility checks in 1,820 ms and decoded the first preview in 1,941 ms. At that moment Chrome reported 46 entries and 10,298,820 transfer bytes. The base GLB appeared twice but the second entry reported zero transfer bytes. The earlier post-idle body count used a later cutoff and a different measurement. This run establishes a repeatable baseline for the fresh package and does not measure remote hosting or sustained interaction latency.

## Authored component payload check

The authentic App Channel v28 browser generation for source cut `d38f70397820` contains a 98,175,239-byte optimized main core. Independent bounded Python zlib level 6 compression counted 22,860,962 bytes with the same core SHA-256 `bfd66bf5305dc2caa61e800fea621c7fcba7f955f4c2c55601c9c3e4d3589d3e` (`20261228T064546997Z-6579-ntszmn`). This is 234,429 bytes more than the combined three parts in the prior Pages tree. The check did not stage a gzip file or measure when the browser requests or completes this payload. The current distribution loader feeds compressed bytes to gzip decoding in 16 KiB slices and uses WebAssembly streaming compilation. The previous loopback first-decoded-preview measurement remains a historical reference. Cold startup and interaction timing still need measurement on the emitted site.
