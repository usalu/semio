# R205 Chromium performance on Infra-Landscaping

`ifc-infra-r205-performance.ts` ran against the compiled `🗑️generated/r205-ordinary` package and the untouched official `🧪️fixtures/official-cert/Infra-Landscaping.ifc`. The IFC is 2,348,837 bytes, SHA-256 `378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca`. The tested compiled `app.js` SHA-256 is `143d881929a88e86865dd1144acaa5f07dd5a0cc77a50adfd1247c9c23629eb6`, `index.html` is `432ccae47509debfce28c5087e1683849abacec257a26fd783c871d1fff8a852`; the R205 ordinary `render.ts` source is `9912f826c4fd0432e338aa9cd24468354e7dedab529e5c5175d4caf2ea1f5d9c`. Three fresh pages in one Chromium 156.0.8078.4 process produced the following samples, receipt `20261229T161114583Z-56224-ubikj1`.

| Sample | Import to Ready | Import to first stable visible frame | Snap-off orbit redraws | Snap-on orbit redraws | PNG off / on | Entity selection off / on |
| --- | ---: | ---: | --- | --- | --- | --- |
| 1 | 1499 ms | 1591 ms | 70, 62, 69 ms | 67, 67, 68 ms | 61 / 53 ms | 37 / 26 ms |
| 2 | 1473 ms | 1571 ms | 83, 72, 64 ms | 82, 83, 70 ms | 59 / 48 ms | 36 / 27 ms |
| 3 | 1487 ms | 1570 ms | 70, 67, 65 ms | 80, 84, 68 ms | 55 / 50 ms | 24 / 26 ms |

The median Ready and first-stable times were 1487 ms and 1571 ms. Snap-enable and its subsequent stable frame took 64, 69 and 68 ms. The first published frame recorded 19,414 canvas fill calls and 42,643 nontransparent canvas pixels in each run. Each PNG download was checked for the PNG signature. Selection timings cover native Entity selector changes and completion of the next stable frame; they do not measure a mesh-pick or a snap hit. Snap-on runs verified the toggle stayed pressed after selection. Both modes used filled surfaces with edges off and measurement active; the off and on samples were consecutive, used different camera orientations and selected entities, and are not a controlled causal comparison.

**Coverage is incomplete.** The status was `Ready · 1 diagnostics`, without the viewport limit marker, but the diagnostic was `geometry.unsupported-product` for `#752`: `boolean-degenerate-triangle`. The measured frame therefore cannot be described as a complete rendering of the IFC, and fill calls are not an independent total-triangle count.

The host was macOS arm64 on Apple M4 with 10 logical CPUs and 16 GiB physical memory. The OS reported roughly 305 MiB free at report time; other processes and memory pressure were not isolated. Timings are wall-clock Playwright-to-stable-control measurements on a CPU canvas, not browser main-thread blocking time or a performance guarantee. The process did not request a heavy capacity reservation. A prior three-page run, before exposing the diagnostic, gave first-stable times of 1660, 1601 and 1589 ms (`20261229T161017218Z-53797-nj6j2e`). No ordinary source or R204 manifest/test was changed.
