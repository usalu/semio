# Layout performance and correctness

## Scope and evidence

The earlier React Chromium journey established one complete edit and archive round trip. It measured baseline and edited SVG exports at 38.2 and 40.1 seconds and PNG exports at 126.1 and 165.5 seconds on the same component. Run the existing activation as the comparison baseline before changing its bytes. Measure elapsed time, useful work, zero-work turns, intermediate progress, cancellation latency and interaction latency under load.

The broader acceptance scope includes both windows, action routing and keyboard access, page and frame editing, selection and transforms, text and style, linked Drawing and assets, preflight, every export format, archive round trips, large pages and dense documents, and multi-client recovery. Track applicable React and WGPU paths with real product behavior and format oracles. The Layout Feature Complete ticket already owns related work on hover, linked assets, large sheets and the transform gumball.

## Initial runtime findings

The shared worker drive already yields with MessageChannel between empty polls. The prior 210 receipts per second alone does not establish a browser timer limit. Receipt and call timings must distinguish decoding, raster, encoding, terminal output collection and repeated zero-work turns. Keep physical budgeting, progress, cancellation and pending-input ordering intact.

The shared embedded component factory schedules a zero-delay timer for every 48 KiB base64 chunk. Evaluate this separate boot path against the actual artifact route and existing factory tests. One separate owner is collecting live export profiles against the published component without rebuilding it.

## Shared activation continuations

The closed component factory now uses the framework macrotask port during core decoding and the framework continuation scheduler during factory generation. This removes one clamped timer per encoded chunk while retaining a real event-loop boundary, per-chunk cancellation checks and storage cleanup. The browser port uses MessageChannel and native hosts use their immediate queue.

The focused cancellation case failed on the earlier factory because its immediate-queue abort was never triggered. The revised factory passed, produced the same export as the native Wasm oracle, and observed cancellation before compilation. All 22 shared continuation tests and the eight Node twin cases passed.

## Export profiling

[Export timing and CPU evidence](export-throughput-2026-12-09.md) records the current browser baseline. SVG transferred about 9.4 KB after 8,511 original receipts. PNG transferred about 803 KB after 27,334 receipts. About half the receipts reported no work. The bridge emits such receipts for some input phases, so this number alone cannot quantify wasted work. PNG's 263 segmented download reads arrived during the final ten seconds of the observed run, leaving most of the latency upstream of download delivery.
