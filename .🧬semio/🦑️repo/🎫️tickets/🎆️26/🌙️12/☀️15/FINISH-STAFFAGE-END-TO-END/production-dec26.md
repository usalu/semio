# Staffage production release

The [packed release verification](packed-release-dec26.md) records the current Pages artifact. This report preserves the results from the preceding releases.

The local Pages checkout is `~/Documents/staffage.semio-tech.com`. It serves the static archive from the custom domain root. The release includes the runtime, all catalog drawings and models, and the 3D and DWG export dependencies.

## Application checks

- The catalog census found 465 assets, 25 collections, six styles and four scales. Every asset and style has a 2D and a 3D representation at each scale. [Catalog audit](catalog-audit-dec26.md)
- A preview could keep the global loading queue occupied after pause and resume. The regression test completed only one of five axonometric previews before the repair. The queue now requests up to four images at once, keeps each elevation visible while its axonometric preview loads, and resumes only outstanding work. The eight preview liveness tests passed.
- An open export panel now uses the current shared link settings. PDF.js reopened the downloaded seven-page PDF in the regression test. A posed asset also offers frame sequences while thermal flow layers animate, using the same duration calculation as the exporter. All 44 detail and download tests passed.
- The previous Pages build took a real Chrome DWG download through its WebAssembly writer. Keyboard traversal remained in the open pane after navigation. [Browser baseline](browser-audit-dec26.md)
- The current source passed the Chrome smoke suite at 1280 × 800 and 390 × 844, plus the German language selection check. The desktop run changed an already open PDF panel through the address, reopened the seven-page download in PDF.js, enabled the PNG sequence for a thermal pose and resumed throttled house previews with four concurrent requests. [Browser smoke suite](browser-smoke.cjs)
- The six plan-projection cases matched the independent kinematics and geometry oracles. Ten site tests and 21 release-related scenarios passed. The browser-externalization oracle runs Vite with `NODE_ENV=production` so Vite emits the warnings it is intended to compare.
- The full React rerun passed all 53 files and 518 quick tests. The release-backed catalog suite passed all 19 tests, including the long case that loads the entire catalog. The first run encountered a playground cancellation timeout that did not recur in the isolated test or the 26-test playground file. [Playground verification](playground-dec26.md)
- The validator rendered all 1,872 named-pose views of the bathtub and bicycle. The reported drawing failures did not recur. [Model and timing checks](models-dec26.md)
- The 40-second idle test passed after its browser observer distinguished the first arrival of a still SVG from repeated animation updates. The previous observer counted all 55 previews as animated when each had changed once. [Idle browser probe](idle-oracle-probe.cjs)
- The export panel discards any result that arrives after cancellation and shows the active export phase. The new regression reproduced a late download before the repair, and all 15 detail tests passed afterwards.

## Known limits

The site-only TypeScript program passes. The wider owner configuration includes shared builder and test code and still reports errors there. Twenty focused process tests passed after corrections to type declarations, process ports and mount checks. [Typecheck report](framework-types-dec26.md)

On the previous Pages build, two front poses of the bicycle at 1:50 took 341–366 ms to reach the animation frame after SVG replacement. On the candidate they took 349–401 ms under concurrent verification load. Chrome reported long tasks of 329–353 ms and 337–371 ms respectively. The model timing report traces the work through the synchronous detail drawing path. [Browser timing check](browser-view-latency.mjs)

## First Pages build

Vite built 3,228 modules in 10 minutes 29 seconds. The static shell audit passed for the entry files, content security policy, fonts and other links, recovery script, WebAssembly and catalog coverage. All 2,790 catalog payloads matched the source. The build contains 2,898 files totaling 883,831,841 bytes, below the 1 GB site limit. [Catalog and size audit](pages-catalog.mjs) · [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits)

The first candidate passed the same browser suite as the source, with real SVG, PDF, DWG, GLB and PNG sequence downloads. PDF.js counted seven pages, the DWG carried an AC1024 signature, the Khronos GLB validator found zero errors, and the thermal pose ZIP contained both frames. [Browser smoke suite](browser-smoke.cjs)

The local Pages checkout matched all 2,898 candidate files by SHA-256 after copying. The static catalog verifier and browser smoke passed again against the destination. The playground also placed a house in section, fit its plan, exported plan SVG and rendered the 3D model against the destination. Commit and push are left to the developer. [Release details](release-dec26.md)

The shared worktree daemon reports synchronization off with a quarantined peer write. Work on this machine used the live source. The build request through repo MCP timed out during graph planning, and the release run moved to the local repository runner against the same source.

## Final Pages build

The second release includes the accessible names and airflow controls, cancellation of late export results, and reuse of prepared drawing geometry. It built 3,228 modules in 9 minutes 16 seconds. The Pages checkout contains 2,898 verified files totaling 883,832,510 bytes. Every file matched the release by SHA-256, and 10 obsolete generated files were removed from the first build. All 465 assets and 2,790 style payloads matched the source. The bundle graph kept the audited model and export modules out of the initial load. [Pages checkout](/Users/ueli/Documents/staffage.semio-tech.com)

All 519 quick React tests passed across 53 files. The 19 release-backed catalog tests also passed. Chromium opened all 465 final asset routes with rotating scales, styles and viewpoints. The desktop and phone smoke checks passed on the candidate and the Pages checkout, including German language selection. Axe reported zero violations on each of the five audited routes. The final Pages video check decoded and played four frames from each downloaded MP4 and WebM. [Catalog browser sweep](browser-catalog.mjs) · [Accessibility audit](a11y-dec26.md) · [Video checks](video-dec26.md)

The final site TypeScript check passed. The release-backed idle browser test passed against the Pages checkout over two 40-second observation periods. The main probe stayed below the 8,000 live-point budget, peaking at 7,994 with 79,004 retained DOM nodes. The independent observer measured 19 repeatedly updating previews among 55 and a longest task of 78 ms. [Idle browser oracle](idle-oracle-probe.cjs)

The prepared geometry cache returned identical scenes across 192 parity cases. In a release browser sample, the two 1:50 bicycle front poses took 352 and 326 ms to reach the next animation frame in light-solid, down from 384 and 360 ms on the first build. The final dark-line samples took 359 and 329 ms, with 343 and 318 ms long tasks. The figures come from single samples on this Mac. The remaining stalls are in synchronous projection and framing. [Performance investigation](detail-performance-dec26.md)
