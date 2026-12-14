# Layout Performance Evidence — 2026-12-12

Read-only review; no measurements were run. No current authenticated signed Layout browser journey or mounted native desktop playthrough is recorded as completed, so there is no current signed/native end-to-end performance baseline or verified journey latency threshold in the reviewed ticket evidence. The supported native entry is `repo dev playground layout native prototype`; signed entry is `repo ./📜️script.ts dev playground layout react release --signed-layout-fixture --source-cut`. These launch paths require authentic current inputs and are not benchmark results.

Historical, scoped measurements:

- [React page-switch benchmark](performance-2026-12-09.md), entry `react-page-latency.mjs`: 20 valid switches after four warmups; in-page published value 333.7 ms p50 / 349.3 ms p95, host locator 375.8 / 854.6 ms, canvas screenshot observation 472.0 / 959.1 ms. Historical published React component; the canvas figure includes screenshot work.
- [Exact React publication gate](layout-exact-browser-verification-2026-12-10.md): individual candidate SVG 36.634 s and PNG 119.405 s versus baseline 38.996 s and 128.517 s; pixel equality independently checked. STEP 10.523 s, IDML 8.710 s, PDF 51.391 s. This was an earlier React prototype, not the current signed fixture. Its cancellation trace did not establish terminal retirement.
- [React line-diff microbenchmark](layout-line-diff-performance-2026-12-12.md): 2,048 overlapping lines 8.726 ms median total, 2.204 ms longest turn across eight turns, historical scalar 18.757 ms. Local Bun samples, not mounted user latency or a product guarantee.
- [WGPU camera trace](wgpu-camera-frame-preparation-audit-2026-12-10.md): browser report wheel camera 8,298.9 ms / stable paint 10,180.3 ms and pan 10,054.8 / 11,783.5 ms. Frame timing is empty and generation is not correlated with actual GPU presentation; this is a historical WGPU browser diagnostic, not native desktop acceptance. [Wheel audit](wgpu-wheel-latency-trace.md) explicitly rejects interpreting an unrelated 9,245 ms log separation as latency.
- [Build admission budget](layout-activation-budget.md) records 1,142 graph owners with a target cap of 1,200; [browser verification](layout-exact-browser-verification-2026-12-10.md) records a 6,239 MB final-link peak against a 4,096 MB report-only planning budget. These are build-resource thresholds, not interactive performance SLOs.

Existing harness deadlines such as the 15 s `waitFrame` default or 50 ms projection polling in [browser source audit](browser-current-source-audit.md) are test mechanics, not established product latency thresholds. [Delivery status](LAYOUT-DELIVERY-STATUS-20261212-2009.md) proposes measuring first/full image, redraw work and cancelled work, but supplies no values or pass limits. To establish authentic comparable performance, bind each run to the cut, artifact, device and owner; correlate input, operation, scene generation and first presented pixels; record first/full original, page switch, redraw, export and cancellation settlement under explicit workload and sample count. Set thresholds from agreed workload baselines; do not treat timeout, fuel quantum or a single historical sample as an SLO.

## Read-only follow-up — 2026-12-13

Historical React page results are described above. WGPU browser camera measurements are browser observations and have no joined presented generation; they do not supply native desktop latency. The 64 MiB original upload framing harness recorded 23.574 s for numeric arrays versus 2.640 s and 1.646 s for byte pages in local samples; the last used a simulated Hub. These are transport microbenchmarks, not real Hub-to-visible-original measurements. `CANVAS-ORIGINAL-SELECTOR.md` documents tile key, staged tile and independent codec geometry cases; its older numeric caps describe historical cuts and should not be assumed to be the current native decode policy. No current live first-tile/full-image, edit-to-pixel, page-to-pixel, redraw or cancellation latency distributions were established.

A supported small existing correctness and work-budget verifier is `repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🆚️line-diff/🧪️tests/🟦️.test.mjs`. It tests neutral ordering and bounded work, including 2,048-line input; it is not a mounted Layout performance benchmark. The historical ticket reports the run as passing, but its currently retained run metadata now says `abandoned` and its output no longer substantiates that old verdict; rerun before relying on it. The small Shell/Hub original diagnostic digest fixture is `repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/🧪️tests/🟦️diagnostic.ts`; its prior run passed independently but it verifies correlation/digest, not decoder speed. These commands were not rerun in this preflight, to avoid competing with the active runtime build.

## Current controls — 13 December 2026

The neutral line-diff and original authorization controls passed 14 tests and 15,986 assertions in run `20261213T000322257Z-46035-aolegh`. The workload distributions below came from the same current implementation under Bun 1.4.2 with four warmups and 21 samples per workload. The overlapping case yielded seven times. The recorded p95 of the longest overlapping work turn was 1.056 ms. Run `20261213T000436597Z-47267-k9n387` recorded the exact implementation SHA-256 and sampling output.

| Workload | Median | p95 |
| --- | ---: | ---: |
| 2,048 overlapping lines | 2.915 ms | 3.445 ms |
| 1,601 lines with a common prefix | 0.208 ms | 0.338 ms |
| 400 disjoint lines | 0.110 ms | 0.198 ms |

These measurements cover local generator work. Browser and native input, runtime scheduling, rendering, and screen observation still require live samples. [Reproducible control](layout-line-diff-controls.mjs)
