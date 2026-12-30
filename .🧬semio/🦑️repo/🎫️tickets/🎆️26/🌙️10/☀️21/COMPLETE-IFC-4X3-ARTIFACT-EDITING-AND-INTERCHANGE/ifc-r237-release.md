# IFC editor R237 release evidence

R237 is staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,563,693 bytes with inventory `5c7789b4b76bfe60e2123930ed5f61a201fc01f84bdc574cc0e240c772c7fa32`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Selecting an admitted IFC4.3 reinforcing bar enables a separate opt-in line preview of its authored swept-disk centerline. The renderer follows mapped placements, displays authored lines and arcs, and lets the user fit the selected path. Selection, model changes, section views and incompatible visibility retire the preview. Extraction is bounded and cancellable. Existing body diagnostics remain available, and a bar without rendered body geometry still cannot be isolated. The numeric conditioning threshold is conservative and remains a heuristic.

Chromium rendered the original reinforcing assembly's mapped bars #248 and #261, preserved the existing reference-axis overlay and body diagnostics, and downloaded the original IFC byte for byte. Independent WebIFC and Three.js checked the authored points and 10 µm sampled arc-chord target.

| Verification | Runs |
| --- | --- |
| Independent schema, path, budget, cancellation and publication checks, 11 tests and 1,096 assertions | `20261229T195534885Z-59615-sg452u` |
| Production-composed strict TypeScript and independently built inventory | `20261229T195756376Z-64555-p9ktbi`, `20261229T195802730Z-64741-7z828b` |
| Exact release Chromium, selected and reference overlays, measured property and keyboard modal regressions, 4 tests and 53 assertions | `20261229T195810792Z-64966-v5s2bm` |
| Guarded source install, ordinary build, strict TypeScript and independent byte match | `20261229T195829203Z-65489-c5awyo`, `20261229T195834352Z-65661-tifel9`, `20261229T195834354Z-65660-aegjll`, `20261229T195839353Z-65827-t9xjma` |
| Stock Firefox 162.0.1, both authored paths painted, localized control and exact native download | `20261229T200112689Z-71219-v5ojly` |
| Stage and independent installed byte match | `20261229T195845530Z-66043-5i8nh2`, `20261229T195848808Z-66161-wj5vru` |

The initial exact Chromium sweep `20261229T195834354Z-65659-y22dna` completed all 12 slices with one failed measurement wait. The independent browser probe `20261229T200233579Z-74593-0whxgn` caught the first pointer at viewport y = −19.53 after Playwright auto-scrolled the measurement button into view. It hit outside the canvas. The second pointer landed on the canvas and selected the first measurement point. The rendered frame completed and Chromium reported no page errors. The test now scrolls the actual viewport into view, waits for frame readiness and checks both pointer targets before clicking. Exact R237 then passed all three measurement tests and 26 assertions in `20261229T200328098Z-75958-5qeiuc`. The exact repeat passed 160 tests and 1,633 assertions across 127 files in `20261229T200338039Z-76186-rnbatu`. Independent receipt validation passed in `20261229T200817124Z-83877-ff69lo` using case inventory `5893e83f947394d46ce17ba5a1fe2bd05569a5d3fcd2e17efc18802b83f8a69d`. The two R235 full attempts each had a distinct UI wait timeout and both cases subsequently passed against the same immutable bytes. The browser evidence has yet to identify either cause. [R235 timeouts](ifc-r235-release.md) · [Full directrix validation](ifc-selected-directrix-release-candidate.md) · [Production gates](ifc-production-gates.md)
