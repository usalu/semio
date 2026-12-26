# BEM Energy Pages release verification

## Staged build

The local Pages checkout is `/Users/ueli/Documents/bem.semio-tech.com`. The release reuses the previously linked Energy component and pairs it with its original interface and descriptor. The exporter regenerated the Pages startup code, recompressed all three WebAssembly cores, and retained the previous hashed asset trees for existing browser sessions. The checkout contains the verified candidate. The remaining release gates below prevent a production sign-off.

The first-visit transfer estimate fell from 57.5 MB to 54.5 MB. The largest gzip payload fell from 54,952,070 to 52,010,050 bytes. SHA-256 verification against the raw distribution found identical decompressed bytes for all three cores. The exported release contained 1,494 files and occupied 267,203,740 bytes, including the previous release trees. Chromium mounted the model and table in about 3 seconds on a local cold run. This measurement excludes public network latency.

## Verified workflows

- The Playwright acceptance test reproduced the blank screen after an entry module failed. It now verifies a German retry notice, keyboard activation, and recovery after a failed preload without a page reload. With WebAssembly JSPI disabled, it verifies the missing browser feature is shown before any engine request.
- Final startup acceptance on the staged checkout passed all eight checks. The browser opened the example and mounted its 3D model and table without a failed request, a console error, or a request to another host.
- The compressed release booted on a plain Pages-like static server and opened the example without requests to other hosts. The English and German upgrade tests each drew a zone, kept it over deployment, drew another zone, then verified both remained after reload. They reported no refused requests and no browser errors.
- The release before recompression passed the local persistence checks, including undo after reload and recovery from an interrupted asset response. That run reported 18 passes and one missing first-click inspector check.
- The broader 71-check smoke run passed both annual simulations, simulation cancellation, 3D result colours, and model download. It detected missing EPW chooser interaction and first-click inspector behaviour. The German pass rendered charts, sections, and decimal commas but also reported surface and fenestration inspector failures and a language scan that includes German text among its matches.
- The results case passed its first annual run when the acceptance test fronted the Simulation window. It verified the monthly and hourly charts, the duration curve, cost and emissions inputs, the HTML report and CSV downloads. The 8,760 exported hourly values matched the heating and cooling totals. The second-model comparison still failed. The scenario saw the first model's result in both saved comparison columns.
- The staged build ran BESTEST 600, 640, 900 and 940 in about eight seconds per annual run. All 16 annual and peak heating and cooling figures were within the committed EnergyPlus comparison tolerances. The largest observed annual difference was 5.55 percent for case 940 heating. Its setback heating peak differed by 17.75 percent.
- The combined authoring and drawing suite recorded 481 passes out of 486 checks across 42 authoring families and the geometry workflow. A follow-up drawing run waited for the tree to publish the complete shape and verified all four walls, the floor, and the roof. The final drawing run passed 41 of 49 checks, including preview, footprint creation, window placement, window ratio, adjacency, undo, and redo. The crossing-outline message, zone and corner drags, typed movement, and typed height, commit, and cancellation still failed. The schedule rerun verified annual-schedule deletion and undo after a refused edit. The holiday daily schedule field still failed to change.
- The two unit suites passed the shared gzip and generated-loader tests and the static-site validation tests. The manifest regression verifies that a referenced hashed directory must exist.

## Remaining release gates

The source build has to complete and be tested before the Pages checkout can include the source-only viewer and keyboard accessibility fixes. The local project build waited over 13 minutes for an initial grant, then exited during project-graph planning with `plan-grant-unfundable` (`c023a0f5`). The minimum slice measured 1,645 MB, while the broker capped its grant at 891 MB. The pinned Vite rebundle reached the 4,096 MB script cap under the local fallback and later exceeded its 5,120 MB scheduled limit by 30 MB. A 6,400 MB retry entered the scheduler. The fleet declined the first component build because its eligible workers were below the requested 5,500 MB headroom, then accepted a second request whose worker was still catching up to the source cut. The capacity issue is tracked as `g1-m15-515`. The missing sealed Rust partition is tracked under `g1-m11-854`.

The longer-running shell retry is `20261226T150405084Z-50480-svj0j1`. The fleet component request accepted by `g1-m02` is `20261226T144449407Z-4494-w058rr`.

The Pages build still needs the personal EPW import workflow, single-click inspector activation, the pending localized inspector checks, and a fresh engine and shell build to qualify as production-ready. The largest compressed payload is still 52 MB. A cold-load improvement beyond the gzip change depends primarily on reducing or splitting the component's code section.

The authoring suite also exercised models whose editor reports limited simulation coverage. Examples include thermal enclosures, room air models, humidistats, setpoint managers, air loops, outdoor-air systems, and parts of daylight, zone-equipment and plant-loop behaviour. The four exterior-load benchmark cases exercise a narrower set of model features.

Source-only changes and their verification limits are recorded in [viewer preview notice](viewer-preview-notice.md) and [navbar and keyboard focus](📓️navbar-panel-clearance.md). Ajv validated the menu test fixture, and TypeScript transpiled the three changed shell components. The [linked weather route audit](📓️linked-weather-route-audit.md) identifies the missing shell support for retaining an EPW and binding it to the still-open model, and the separate model export portability gap. The [drawing topology check](drawing-topology-check.md) documents the existing six-face mutation and the crossing-outline diagnostic in live source.

## Offline use and concurrent startup

The Pages checkout now contains the updated worker and startup page. The worker serves the installed release entry on offline reload or on an HTTP server error. Startup asks the worker whether its assets are present, with a bounded fallback when the reply is unavailable. Two tabs share the same in-progress download for each immutable cache key. The checkout passed the static release validator after staging and its release manifest matches the tested candidate byte for byte.

Chromium reproduced the blank offline reload on the prior release. The final candidate reopened from the installed worker, preserved a new zone across subsequent offline reload, recovered an evicted engine asset on an online visit, and made zero redundant main-page engine prefetches on a warm visit. A second test opened two tabs against a deliberately delayed immutable asset. Both received the exact bytes and the host counted one request. The earlier checkout served two requests. The startup recovery and static-site unit suites also passed. The candidate contains 1,494 files and occupies 267,231,200 bytes including the retained previous release trees.

The focused comparison test passed all 16 checks. It started actual BESTEST 600 and 900 runs through the Simulation window and waited for each run to finalize. The retained Ideal loads figures were 10,288.7 and 4,208.6 kWh. The combined results and comparison run passed 83 of 85 checks. Its broad results scenario still failed to show a second kept run and to locate the zone name field after simulation. The preceding assertion could pass without a second column and has been tightened. See [comparison trace](📓️comparison-trace.md).

The fleet component build ended with HTTP 503 while waiting for the worker source cut. The failure is tracked under `g1-m15-529`. The native component fallback is queued for memory, and the 6,400 MB shell rebundle is still queued. No fresh component or shell binaries are in the staged checkout.

## Responsive and authoring follow-up

Chromium loaded the 3D model and opened Results at 1440 × 900 with a mouse viewport and at 390 × 844 and 820 × 1180 with touch-enabled viewports. Each body fit its viewport width. The compact menu appeared at both touch sizes. The model and Results mounted without browser errors. This verifies initial navigation and presentation at the three sizes.

Independent browser checks confirmed both typed and pointer-created zones can be moved by the requested geometry. The stronger acceptance helper now waits for the intended tree row to be selected before it accepts the inspector panel. The previous helper could accept the delete control of a different selected entity. See [drawing topology check](drawing-topology-check.md).

The results follow-up confirmed the zone name edit reaches the model and marks the result outdated. Its captured comparison table contained the correct current BESTEST 900 figure and the saved BESTEST 600 figure, but the second snapshot was absent after the click. The focused two-run scenario remains green. The broader test now checks the second result in the comparison itself before pressing Keep.

The source-only linked weather prerequisite writes a given program instance independently of the visible session. Its focused native test was queued for host resources and did not run. The browser wgpu shell still needs local link resolution and bounded snapshot export before it can persist and bind a usable personal EPW reference. See [linked weather route](📓️linked-weather-route-audit.md) and [weather resolution contract](📓️weather-resolution-contract.md). The holiday schedule source trace and added cases are recorded in [holiday selector trace](📓️holiday-selector-trace.md). Its native test was also queued and did not run.

## Release-byte validation

The static-site validator now checks the digest of each large file listed in the active and retained manifests. A fixture reproduces the former acceptance of altered bytes and verifies refusal for both changed bytes and a malformed digest. The existing @noble/hashes test dependency independently checked the fixture digest. The static-site suite passed all four tests, and all 131 listed file digests matched the staged Pages checkout.

The broader results rerun waited for the comparison table to show the finalized second model before attempting to keep it. The table showed both correct figures, the second Keep attempt still did not add a snapshot, and the zone rename and outdated notice passed. The separate active-run results test passed its eight checks, including keep and discard during an active run.

## Engine transfer under a bandwidth cap

A local Pages-like proxy capped only the main engine response at 45 Mbit/s. Chromium mounted the model after 13.703 seconds on the cold visit with one host core request. The warm visit mounted after 3.110 seconds with zero host core requests. Neither visit logged browser errors. This is a controlled transport measurement using the local checkout.

The [payload audit](📓️payload-audit-2026-12-26.md) attributed 320,508,313 of the uncompressed 353,111,421 core bytes to code. The only custom section occupied 92 bytes. A new fleet request uses the optimized release profile, selects an eligible worker with 5,500 MB headroom, and was preparing the source pins on run `20261226T153322519Z-22004-moivif`. The prototype native retry and shell rebundle remain queued.

An isolated browser replay pinned the move failure to a newly drawn zone with an authored window. The unglazed case moved by the exact vector. The glazed case previewed the move but the committed coordinates stayed unchanged. See [glazed zone move](📓️glazed-zone-move.md).

The German inspector replay used exact labels and target-aware selection. It opened the selected zone and found Bezeichnung and Volumen (m³), plus the Modell, Struktur, Energiesimulation and Ergebnisse tabs, with no browser errors. See [the acceptance replay](acceptance/german-inspection.ts).

The two-run test also passed with price and factor edits and all three result exports when the test allowed the window transitions to settle. It reported 28 checks, distinct snapshots and zero browser errors. The broader rapid interaction remains a separate reproducible failure.

The shared linked snapshot reader now has exercised cancellation coverage for in-flight submit, poll and page retrieval. The focused renderer test passed with independent Ajv and Buffer checks. The browser wgpu adapter and complete personal weather picker are still pending.

The settled comparison replay passed with both mouse and keyboard activation of the second Keep. Each variant completed 28 checks. The rapid comparison case is still under investigation.

The independent Three.js oracle confirmed coplanar host and aperture polygons at both endpoints of the glazed move. Each intermediate order violates coplanarity. Exact undo and the retained commit transaction remain open. The Pages checkout still contains the pinned prototype and the verified startup and storage changes.

The typed model workflow passed on the staged site after dismissing the shell editing panels. It verified each footprint corner, an exact four-metre roof and cancellation without modifying the model. The same replay rejected a crossing footprint without creating a zone. Its expected explanation is still missing. See [typed footprint verification](📓️typed-footprint.md).

## Staged shell rebundle

The local Pages checkout now serves `🧶️bundles.25f75b307ca6ccf7`. The stage retained the preceding shell bundle and reused the same plugin, renderer and asset trees. The staged manifest validation passed. The English and German upgrade checks verified the same decoded engine cores and saved zones across the upgrade and subsequent reload. Offline reload, engine-asset recovery and the warm prefetch check passed. The controlled first-visit transfer estimate remains 54.5 MB.

The rebundled shell passed 13 of 14 language and keyboard checks, including English and German selection, menu keyboard entry and navigation, overflow scrolling and accessible focus names. The remaining pointer check could not open the menu while the Artifact panel covered its viewport corner. The current source already contains a paired MenuBar and panel-anchor clearance change. A second rebundle adding both files is queued on run `20261226T160203778Z-94282-lmvvbn`.

Full results case 80 passed all 74 checks with zero browser errors after waiting for the new simulation identity and its own terminal state. See [comparison trace](📓️comparison-trace.md). The guarded typed drawing replay passed the positive workflow on the staged shell. It also reproduced the prototype engine explaining a zero-area crossing as a shape that was too small. Live geometry already prioritizes the self-intersection check. The exact symmetric case is now in the existing language-agnostic Rust fixture. Three.js independently verified the zero signed area and the two edges crossing at [31, 7, 0]. See [typed footprint verification](📓️typed-footprint.md).

The optimized fleet request ended with a launcher refusal on g1-m18 and no alternate from the scheduler. This is tracked under `g1-m15-539`. The local prototype request reached Cargo and failed on the locked Hub dependency graph. A scoped repository dependency lock operation completed, while inspection still found four obsolete Rust path-dependency edges. A dedicated Hub Cargo lock regeneration and locked metadata validation are queued.

The active staged shell accepted an IDF drop and retained its local archive across reload. Target highlighting and automatic return to the imported model remain open on the pinned shell. See [file drop verification](📓️file-drop-verification.md). Cargo successfully regenerated the Hub lock and matched the affected manifest edges. The native optimized build is waiting for compiler admission. See [Hub lock audit](cargo-lock-audit.md).

## Menu and upgrade verification, December 26

The local Pages checkout now serves `🧶️bundles.e74a0f536880d5db`. Static digest validation passed on the candidate and the installed checkout. The previous shell remains in the checkout for open tabs. The plugin, renderer, and asset trees retain their previous digests. The candidate passed all 14 keyboard and language checks, including pointer access to the menu with the Artifact panel open. English and German both retained their drawings through an upgrade and another reload. Offline editing, reload, and cached asset recovery passed against the installed checkout itself. The first-visit transfer estimate remains 54.5 MB.

The optimized Hub component passed the lockfile gate and compiled dependencies. The repository memory warden stopped it after seven minutes on compressed-memory pressure, with signal 15. Run `20261226T161542012Z-60398-me80d4` recorded 1,871 MB resident against a 1,549 MB grant. The next invocation uses the shared release store, the Cargo gate’s explicit `--parallelism=1`, and a capture file in ticket-generated storage. The installed Pages checkout still uses the verified prototype engine.

The deployed weather chooser opens and accepts an EPW selection. A distinct station reproduced the precise refusal `no surface registered for s.stdio.epw@energyplus/*#editor`. The pinned release contains Energy and Shard. The custom station did not attach and the simulation input remained on built-in Denver.

The exporter now uses the declared startup patterns for the browser prefetch list and the estimated transfer bytes. A neutral fixture covers a prefetched file and a deferred file that remains available in the release. The regression failed before the change and all five exporter tests passed after it. The default Pages startup patterns are unchanged. See [browser component release chain](release-browser-chain.md) for the supported release packaging stages.

Release validation now recomputes each active tree digest, including modules below the service worker’s individual-file digest threshold. A fixture reproduces the previous false pass with a deleted small entry module. All six exporter checks passed after the change, and the installed Pages checkout passed full tree and file validation. The change leaves the published manifest format intact.

The second standalone Cargo run remained in host admission and was cancelled before it compiled. The supported browser component driver is now running for Energy, Stdio Binary, and Stdio together under run `20261226T163622642Z-83328-gxfr3z`. It recorded source digest `sha256:04ca71ae9d97` for its project graph and is waiting for the graph service’s host-capacity request. The browser descriptor and optimized cores have yet to be produced.

The current static startup recipe limits plugin prefetch to Energy and keeps the shared Shard and vendor files. Its synthetic release fixture reproduces the previous behavior of prefetching an optional Stdio Binary core and descriptor at launch. All seven exporter tests passed after narrowing the recipe. Deferred EPW activation still needs a candidate with matching component receipts and a browser test. The browser file-drop candidate passed the marker lifecycle but lacked the styling in its transitive stylesheet bundle, so the existing verified Pages shell remains staged. See [file drop verification](📓️file-drop-verification.md) and [file exchange acceptance](📓️file-exchange-82.md).

Static export accepts one `--descriptor` argument for each shipped plugin and verifies every descriptor against its own source. The Energy actions are checked against the Energy descriptor. The active component tree determines interface and descriptor checks on an installed site, so stored prior releases do not invalidate a new release. All nine tests passed. The installed Pages checkout passed active tree, descriptor, and channel validation, and the same bundle exported again through the CLI at a 54.5 MB initial estimate. The existing active checkout remains staged.

Case 94 now opens a blank document through File before evaluating empty-model guidance. The current Pages checkout enters Demo and fails the blank-document step. The live renderer’s eight New-document tests passed. See [empty-model guidance acceptance](📓️empty-model-guidance.md).
