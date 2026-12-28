# XLSX production readiness, December 27

## Changes

- The browser document band calls the normal in-page New command. It no longer clears remembered workbook bindings when creating a workbook. The saved-document count and dialog use the local catalog across browser folders. The active attachment tracks the folder that actually owns the workbook.
- The base editor registers the existing two-sheet demo as an example and preserves the blank-workbook path. The example's existing Calamine comparison now reads the registered example body.
- The viewer renders cached formula results using cell number formats and avoids edit-authority and revision hashing while projecting visible styles. The worksheet-name command refuses XML-illegal U+FFFE and U+FFFF for both add and rename. The linked ticket notes document the individual changes.
- The missing split Vite release builder and its companion sources were recovered from fleet peers. The builder resolves both catalog aliases and component selection from the prepared session's own catalog. The contribution notice, Canvas tool-choice and gesture watch, and browser store reader were recovered from matching peer sources.
- Canvas pointer batches now use the current overflow policy. A stalled drawing path keeps all samples, and ordinary pointer updates keep the latest batch. The release linkage check also follows statically named browser workers, so their unresolved dependencies appear in preflight.
- Folder outbox replay now uses the current folder-binding selector. This removed a worker bundle error caused by a stale export name.
- English and German runtime browser guidance now includes browsers that support WebAssembly JSPI. See [WebAssembly browser support](https://webassembly.org/features/?categories=browsers) and [MDN's JSPI documentation](https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/promising_static).

## Verification

- 13 browser-document component tests passed under Vitest and jsdom. The 13 browser-document state and attachment tests also passed, including SQLite comparisons. The full browser-document journey has not passed against a new build.
- 10 XLSX variant tests passed for the site, component selection, boot catalog and public route. The route test was rerun after coupling Vite component selection to the prepared catalog. Two framework Vite tests and six site schema, accessibility and startup tests passed. Six linkage tests passed, with esbuild as the independent oracle. The Canvas pointer and input ledger suites passed 64 tests.
- All 16 browser outbox tests passed, including offline reload, replay ordering, cross-tab ownership and folder acknowledgement. The current browser code also completed a Vite prototype build, staging 106 runtime files from 12 already available artifacts. The final source linkage check followed 2,217 renderer and worker modules and reported zero unresolved files or exports.
- Independent openpyxl verification of the authored demo found Sheet1 and Totals, the Name header, and the SUM formula and cached 95.5 in Sheet1 B3. The edited Rust code has not been compiled or run. The dedicated Cargo workspace and hub package are both discoverable.
- Chromium against the existing Pages checkout passed file import, edits, undo, download checked by openpyxl, and reload. The first visit transferred 32,234,816 bytes and the reload transferred 285,735 bytes. The browser then failed to reopen the original workbook after New. The revised journey now verifies that New creates an empty grid and that both workbooks can be reopened through the catalog, including after reload.
- German Chromium opened the existing Pages build in 18 seconds with no alerts, HTTP 404s or browser faults. With JSPI disabled it displayed the German compatibility message without HTTP 404s. The older build also showed redundant failure notices and transferred about 3.85 MB on that path.
- The current publisher dry-ran successfully against the local Pages checkout using the historical candidate. That candidate has an older XLSX component and was used only to validate the publication interface. No fresh accepted candidate is in the Pages checkout.

## Release status

The local release build waits for host capacity. The shared Cargo store refuses a new lane with the current reservations. The isolated fallback refreshed 53 missing dependencies and then queued at compiler admission. Remote graph and Cargo requests rejected the local replica cut as stale.

The compiled diagnostic prototype uses previously cached WebAssembly and descriptors. Chromium reached the shell and refused the cached `stdio` descriptor with `plugin.descriptor-invalid: malformed io entry declaration: IO contract fields do not match`. Consequently the XLSX program's dependency could not mount. Fresh component artifacts are required before the new workbook journey can run. The Pages checkout retains the existing build.

The fresh graph, local-site release target, and isolated XLSX tests remain queued. The Pages checkout is clean. The diagnostic bundle, browser captures, and command logs created under this ticket for this pass were removed after recording their results.

The release is still open pending a fresh complete bundle, the current Rust and browser verification, and promotion to the local Pages checkout. The command audit's delayed repaint findings, cross-browser and mobile behavior, and full workbook style and chart preview fidelity remain open verification areas. See [production audit](./production-audit-1227.md), [viewer changes](./viewer-presentation-1227.md), [worksheet-name validation](./worksheet-name-xml.md), [Vite recovery](./vite-release-recovery.md), [contribution notice recovery](./contribution-notice-recovery.md) and [store reader recovery](./worker-readable-recovery.md).


## Release session recovery and startup follow-up

- The local release target's registry linked to a missing static-site session producer. The producer, resolver and schema matched the copies on fleet peers. The three restored files came from g1-m08. Their SHA-256 digests are respectively `4ae154780a4ed230b68de4e2472d57b5143aa4ae1b26a29430e17627a526dd83`, `514ee0d294e845c13ab53b9348ab3f2ce4c099c1be54cf3f7bae48c1bd557137`, and `6e682443e9077604f81cfb641838ccb603d26b6a3aa091102117aaa68e2559e2`. The real producer and its imports loaded under the workspace Bun runtime. Its artifact staging still requires fresh release component receipts.
- The editor site and boot progress now share the capability failure state before startup recovery can show. A browser without JSPI gets one localized alert, including when a module fails before the document finishes parsing. The test originally found three visible alerts in jsdom. Chrome independently caught a second timing case with the plain site shell, which is covered by the final fix.
- Three site tests and two packed-runtime notice tests passed. Real Chrome in German verified all three capability fixtures, covering the progress overlay, the plain shell, and a failure before parsing completed. The test used the freshly rendered site HTML with browser JSPI disabled. It did not load fresh XLSX components or measure their transfers.
- LibreOffice matched six custom numeric formatting cases and seven date and time cases, including quoted units, cached values, the 1904 workbook epoch and midnight rounding. The viewer Rust tests remain pending. See [viewer presentation](./viewer-presentation-1227.md).
- Sheet removal now refuses to delete the last visible sheet when other sheets are hidden or very hidden. The seven-case neutral fixture parses. Cargo admission prevented the planned Rust execution and Calamine comparison. See [sheet removal](./visible-sheet-removal.md).
- A bounded check for a genuinely recent replica cut never saw the required freshness. The release build and fresh graph remain queued locally, and the fleet refusal was reported as blocker `g1-m11-914`. The Pages checkout is still clean.


All 57 tests in the site publication and packed-runtime suites then passed together. Running from a nested test directory exceeded the existing 256-character installation path guard for the fixture font. Using the ticket's generated root as the temporary parent kept both test staging and publication paths within the guard.

The retained `xlsx-next` stage contains Fill Down and Fill Right code, fixtures and an independent Python oracle. The implementation is absent from the live tree and four fleet peers. The current integration is being developed against the live command and selection contracts, with separate attention to disjoint selections.

The exact local-site target is now queued with an explicit release configuration and parallelism of one. The earlier less-specific release request and redundant dry run were cancelled. The graph and isolated Rust check requests remain queued.


## Browser download gate and release component path

- The published editor now keeps its entry module and module preloads inert until browser capability checks finish. Compatibility failures leave the startup page and localized notice available and skip those requests. Supporting browsers activate the original release URLs and keep their crossorigin attributes, including in an unsaved session. Publication still validates the referenced files and keeps the previous release assets available to open pages.
- The release-site and packed-runtime suites passed all 58 tests. The [Chrome request test](./site-module-delivery.ts) verified that the editor started with JSPI and both with and without IndexedDB, and that Chrome requested neither script with JSPI disabled. These measurements exercise the freshly rendered release HTML with representative modules. The updated XLSX runtime and cold-load size still require a fresh component build.
- The static site session requires current release artifacts and receipts for both `stdio` and the authored production `stdio-office` component. The XLSX alternate used by the prototype plan has the same plugin identity but does not replace the authored release model for this session. The supported direct `repo components describe stdio stdio-office --profile release --facet browser` command reached the host admission queue. The original Rust check, exact release target and fresh graph are also still live and queued.
- [Openpyxl's independent visibility oracle](./visible-sheet-oracle.py) matched all seven worksheet removal fixture cases. Its output verifies the expected OOXML workbook behavior. The application's Rust law and Calamine comparison still need admission.
- LibreOffice independently confirmed five row and column number-format precedence cases for the viewer. The current Rust grid tests remain queued. See [viewer presentation](./viewer-presentation-1227.md).
- Fill Down and Fill Right still lack a complete live command path. A selection law now checks contiguous rectangular geometry against SQLite. Work continues on an atomic retained calculation path that preserves the selection and handles validation and cancellation. See [live fill integration](./fill-live-integration.md).


## Formula coverage follow-up

The existing workbook browser journey expects `SUBTOTAL(109,B2:B5)`. The current evaluator dispatches it to a scalar-only implementation, so cell and range references remain unsupported. The calculation projection carries worksheet names and cells but discards row properties. The current unchanged-cache check also skips visibility. A correct range implementation needs to carry worksheet visibility and filter information into both the evaluator and dependency checks and inspect nested formula cells before summing their caches. Excel distinguishes manually hidden rows from rows excluded by filters. [Microsoft SUBTOTAL documentation](https://support.microsoft.com/en-us/excel/functions/subtotal-function)

The [neutral workbook fixture](./subtotal-ranges.json) and [LibreOffice oracle](./subtotal-oracle.py) verified nine range cases, including nested subtotals, manually hidden rows, filtered rows, and error propagation. A separate single-cell nested reference returned a different result in LibreOffice from the initial interpretation of Microsoft's documentation, so it remains a separate Excel compatibility case. No application formula behavior changed in this pass.


## Authored subtotal ranges and fleet retry

- The live workbook cache recalculation path now evaluates sparse SUBTOTAL references against the saved worksheet row flags. It uses the referenced worksheet rather than the formula's home sheet and excludes nested subtotals before reading their cached values. Supported summary codes cover sums, counts, averages, extrema, products, and variance and standard deviation. Model-only evaluation has no raw worksheet visibility and still defers range subtotals. The live inline draft preview has not been wired to this new source-backed path.
- For codes 101–111, physically hidden rows are excluded. For codes 1–11, manually hidden rows can be included outside a filter, but hidden rows inside a filter are ambiguous without evaluating the filter criteria. A newly affected cache in that case defers to the spreadsheet. Existing caches can be retained when the referenced cells, relevant row flags, and worksheet filter definition are unchanged. Table filter ownership remains conservative.
- LibreOffice matched all nine expectations in the active [range fixture and oracle](./subtotal-oracle.py). The Rust law also covers deferral of ambiguous filter membership and retention of an existing unchanged cache. The pinned Rustfmt parsed the edited calculator, workbook projection, recalculation wrapper and tests. The Cargo test reached lane allocation but the shared compiler volume repeatedly refused a lane. No Rust execution or fresh browser result is claimed.
- The live replica cut briefly refreshed. The fleet client accepted it, uploaded an operation for both authored release components, and put that operation into the worker queue after its first worker declined for headroom. The scheduler handle is live. The independent local release, components, and fresh graph commands remain live, and the Pages checkout has no new build.
- The mixed-domain worksheet refresh change was withdrawn after tracing normal dispatch. The existing logic already requests a full refresh for every reachable mixed-domain operation. See [selection refresh investigation](./mixed-selection-refresh.md).
- The Fill work now has a private resumable value planner, with formula translation and typed-value preservation checked against openpyxl. Fill Down and Fill Right still need retained execution, formatting, recalculation, undo, and cancellation before exposing commands.
- The viewer now projects accessible descriptions and cell anchors for internal embedded pictures. Openpyxl verified the package metadata and Ajv verified its schema. Rust verification and actual visual rendering are still in progress.


The viewer subsequently wired bounded internal PNG bytes to the existing retained image surface. The image appears below the worksheet grid with an accessible localized caption and cell anchor. Oversized, unsupported, external, or unavailable pictures fall back to text. Openpyxl verified image bytes and placement metadata, Ajv validated the schema, and Rustfmt parsed the changes. Browser rendering of the new component, aligned worksheet overlays and chart previews still require work.


## Worksheet restore, table subtotals and chart previews

- Editor and viewer now fall back to the workbook's saved active tab when no navigator selection or pin overrides it. Hidden, invalid and out-of-range workbook tabs use the visible fallback. Clipboard placement without a selection follows the same choice. Openpyxl matched the six selection cases. Rustfmt parsed the changes and the exact Rust tests are queued. See [saved active worksheet](./saved-active-worksheet.md).
- SUBTOTAL now resolves internal worksheet table parts and distinguishes a table with ordinary filter controls from one with filter columns. Manual hidden rows in a table without active criteria can be included by low SUBTOTAL codes. Worksheet-level filter ranges and active table filters still defer low-code calculations when the saved row flags do not distinguish filter exclusions from manual hiding.
- LibreOffice matched 13 results in the updated [subtotal oracle](./subtotal-oracle.py), including the worksheet-controls case, a table with inactive filters, and both codes on a table with authored filters. The low-code result for the authored table filter differs from the worksheet-filter result in LibreOffice. The application law expects deferral in ambiguous cases and does not treat the LibreOffice result as an Excel compatibility guarantee. The shared Cargo lane kept refusing on compiler-volume headroom, so an isolated targeted run is also open.
- The viewer now previews a single clustered column series from a complete, bounded authored numeric cache as locally generated SVG. The localized caption describes the cell anchor, cached values, and potential staleness. Openpyxl verified the generated XLSX and Ajv verified its schema. Multi-series charts, other chart types, and uncached values still need implementation. See [viewer presentation](./viewer-presentation-1227.md).
- The browser journey sources audit passed 17 checks and exposed five failures. The CLI-order fixture was stale and now verifies all 29 journeys, including the three typing journeys. Its targeted test passes. The other failures concern missing German formula notation, editor labels and shortcuts, and data, find, and rules panel declarations. They remain release gaps. German formula-entry and Find implementation work is active.
- The worker request for the two release components remains in the fleet scheduler after eleven minutes with no worker assigned. Local release commands remain live. A fleet collector dry run could not read the shared fleet store. No new build has been staged in Pages.


Both local release requests captured source digest `485fb034ef6f` and progressed to their native host-capacity grant. The first fleet request reached its queue deadline without assignment. The watcher then obtained a new genuine replica cut and started a new operation. Worker logs reported scheduler and cache connection failures, and these were recorded as blocker `g1-m11-919`. One worker's pinned replica also lacked `pending-restores/🟦️.ts`; three peers held matching bytes, but the live local replica importer does not reference that module. No replica source or service was changed. The repeatedly refused shared subtotal test request was cancelled after the targeted isolated request had started. The isolated test has reached host-capacity admission.


## Descriptor admission and release publication

- The browser failure reproduced with earlier components also exists in the authored `stdio` descriptor. All 162 IO rows use the earlier `owner/counterpart/direction` shape. Current browser admission uses `from/into/fidelity/sniffs`. It validates each row against the shared IO contract and refuses to mount the component. Regenerating the descriptor requires the matching component build. The release issue is tracked as `g1-m11-921`.
- Browser admission and site publication now use the same IO row parser. Publication checks browser plugin and extension descriptors before installation and checks the static-local staging tree before packing. A schema fixture verified with Ajv reproduces the earlier failure and tests both routes, static-local staging, and a packer that changes valid descriptor bytes. All 59 publication and packed-runtime tests pass. No component binaries or authored descriptors were replaced by this check.
- The bounded fleet monitor tried again with a 7.4-second-old replica cut. Both eligible workers had zero headroom against the 2,048 MB operation requirement, and the monitor ended without a release. The local release and descriptor commands are still queued. A current host sample showed 4,733 MB available with 2,116 MB negative admission headroom after reserves and the floor. The Pages checkout is clean.
- The independent German formula test matched the canonical output for 21 expressions with openpyxl tokenization and checked 30 names against Microsoft's reference. The live editor formula entry and display are wired to the shared formula vocabulary with 394 function names and nine error names. The Rust execution and actual browser interaction remain unverified. Array creation input and external clipboard are separate paths that still need coverage.
- The bounded Find matcher has native Rust checks across scan grants of one, two, and seven characters, with an independent Python/openpyxl fixture. A complete user path still requires a resumable workbook text reader and retained job wiring. See blocker `g1-m11-920`.


The retained cell-text source reader and its Xstring decoder are now in place for Find. The openpyxl oracle verifies 16 source-cell cases, including decoded-test exceptions recorded explicitly in the fixture. The new workbook Rust law reached host admission. A release request targeted at g1-m10 refused a stale replica cut, and a fresh-cut retry watcher is active. The shift-new-sheet route remains open because the generic key action dispatch does not pass session locale. See [worksheet cell text](./worksheet-cell-text.md) and [shortcut locale](./worksheet-shortcut-locale.md).


## Release metadata recovery

- Fresh replica cuts finally reached the hub release's Cargo metadata step. Resolution failed on a missing inherited glTF examples crate. The live glTF editor owns the examples and viewer as Rust modules, and the hub lock already uses that layout. Both stray crate references were removed. The owning glTF workspace now declares the real UI contract it consumes.
- The standalone glTF manifest closure also linked to unused declarations for a missing split Draco crate and a missing material rename crate. The source and hub lock have no references to either crate. Removing the two stray dependency edges permits native read-only Cargo metadata to load all 51 standalone glTF members and 380 hub members. Python's independent TOML check confirmed the missing inherited dependencies before the fix and succeeded after it. Full validation of the standalone glTF lock and release resolution requires Cargo admission. Release blocker `g1-m11-923` remains open.
- The most recent fresh-cut fleet attempt could not read the divergence report within five seconds. The bounded watcher ended without new component artifacts. Local release commands remain in capacity admission, the authored descriptor still has the earlier 162 IO rows, and the Pages checkout is clean.
- The native Find cursor probe passed independent grants of 1, 2, 3, 7, and 100 using the live name, namespace, and escape cursors with a minimal XML type. The retained editor scanner now meters up to 64 work units per turn and implements a single row-major wrap. The complete user-facing action, retained job registration and selection publication are still in progress. See [streaming Xstring](./streaming-xstring.md) and [cell text](./worksheet-cell-text.md).


## Find custody and release validation follow-up

- The Find discovery owner captures the exact current Store read, locates the named worksheet without hashing its content, and lends the confirmed worksheet relationship ID and canonical workbook path. One original-source effect at a time admits allocation, bounded byte initialization, traversal, transfer, and retirement. A native probe of the live source with modeled Store/effect interfaces passed one-step initialization, insufficient grants, changing extent, source mismatch, unused-capture cancellation, and close ordering. The mounted Store and browser still need verification. See [discovery probe](./find-discovery-native-probe.md).
- The shared snapshot editor macro now accepts more than one native factory, registers and proves all of them, and invokes a factory only for its declared tool IDs. Before the fix a second native block failed at Rust macro expansion. The current macro passed three native probe tests and an independent SQLite oracle matched all eight neutral routing cases. The native probe invokes actual macro expansion against narrow contract stand-ins. See [route fixture](./native-factory-routes.json) and [native probe runner](./native-factories-probe.mjs).
- Publication now streams module descriptors through the browser's shared byte and decoded-text limits before parsing their IO declarations. The oversized-descriptor fixture stays within its test site's declared budget and still fails before any output is installed. All 60 site and packed-runtime tests pass.
- Both supported standalone glTF lock queries timed out during host admission. Its lockfile was not changed. The third post-fix fleet retry again stopped at the divergence report without compiler artifacts. The standalone fleet Cargo operation only returns raw Wasm with verified digests. The release producer still requires successful compiler observations and source provenance. The native build and component description remain queued. See [lock reconciliation](./gltf-lock-reconciliation.md) and [component handoff](./fleet-component-handoff-1227.md).


Find is now wired in the Base, Strict and Transitional editor sources. Its action, localized panel, original worksheet scan, and worksheet/cell selection publication are present. The mounted tests and offscreen viewport behavior remain outstanding. German Array Formula input now carries its engagement locale and canonicalizes at command intake. The normal direct action without locale still takes invariant notation. The viewer now previews a bounded standard line chart in addition to the cached column chart and PNG pictures. These have independent source-level verification. Full release and browser validation remain open. See [retained Find](./find-retained-1227.md) and [viewer presentation](./viewer-presentation-1227.md).

## Browser dependencies and native build at 08:25 UTC

The live browser dependency walk resolves all six entry points with zero missing exports or unresolved imports across 1,958 sources. The activity component, scoped gesture routing and mounted typed-entry tests passed. Numeric batch targeting and exact inverse passed the isolated actual-planner tests and the independent workbook oracle. Full Rust mutation tests reached the scheduler and remain queued. See [browser links](./browser-release-source-links-1227.md) and [numeric batches](./numeric-batch-targeting-1227.md).

The native Pages release advanced to graph planning. Its current graph slice is waiting for additional host memory, and the separate release component description remains active. The Pages checkout was verified clean at 08:24 UTC. Staging and end-to-end testing need a fresh catalog-admitted release artifact. See [release target routing](./release-playground-target-routing-1227.md).

## Clipboard and release recovery at 08:42 UTC

Plain-text paste and the funded collector now share one bounded, source-bound grammar. Strict quoted-field handling and the sparse selection-origin scan passed their independent TSV/openpyxl checks. Full native clipboard verification is still pending. [Clipboard verification](./clipboard-grammar-and-placement-1227.md)

The native Drawing registry now matches all 51 live Cargo workspace members. The original Pages build ended on the graph-image publication floor. The guarded collector brought graph-image free space back to roughly 2 GiB and the replacement native release is live in admission. The Pages checkout is clean and still awaits the new artifact. [Drawing catalog](./drawing-catalog-release-recovery-1227.md) · [Graph cache and retry](./graph-headroom-release-retry-1227.md)

## Native clipboard, frozen panes and release at 08:55 UTC

Native clipboard paste now decodes bounded, rectangular packets with duplicate-field, source-grid and array-anchor checks. Native copy writes borrowed values to a capped buffer before expanding the full packet. The two isolated oracles passed in run 20261227T085529457Z-60992-75qfpe, which includes the real JSON lexer for input and a serializer stand-in for the output writer. The full workbook clipboard laws are queued. [Native packet](./native-packet-clipboard-1227.md) · [Copy budget](./clipboard-copy-byte-budget-1227.md)

Worksheet editor and viewer source now emit supported frozen bands with absolute coordinates. The authored fixture and independent openpyxl checks passed. The full native tree tests and mounted browser behavior remain unverified. Chart source gained independently checked reversed value axes for the supported cached column shape. [Frozen viewer](./frozen-viewer-emission.md) · [Chart previews](./viewer-presentation-1227.md)

The native Pages retry and release component-provenance process were independently observed alive. The Pages checkout was verified clean at 08:54 UTC and staging still awaits current release bytes. The local drawing lock check returned a concrete Cargo lockfile mismatch and the offline reconciliation is queued. A targeted fleet clipboard test refused a stale replica cut before dispatch. [Release retry](./graph-headroom-release-retry-1227.md) · [Automatic graph recovery](./graph-writer-headroom-1227.md)

## Worksheet navigator and cached chart bounds at 09:02 UTC

The navigator now finds unused localized worksheet names in one pass over the existing names. The isolated 4,096-collision probe went from 299.904 ms to 0.194 ms. Native fixtures and the independent openpyxl oracle passed. Integrated navigator verification remains outstanding. [Worksheet name performance](./worksheet-name-performance-1227.md)

The cached column preview now supports paired authored linear value bounds under the verified single-series contract. Its source probe and independent openpyxl and SVG geometry checks passed. Integrated viewer rendering still needs verification. [Chart preview](./viewer-presentation-1227.md)

The Pages build and component-provenance jobs were both alive at 09:01 UTC. The host sample observed 15 running grants and 30 requests waiting, and a fleet query could not read the store. The Pages checkout was verified clean at 09:01 UTC and no new release has been staged. [Release capacity inspection](./release-capacity-0900.md)

Editor and viewer now use the selected sheet's saved pane scroll position as the initial view offset. Each axis uses its explicit host request once it has one. The independent openpyxl fixture covers workbook coordinates and sheet identity. Integrated grid and viewport tests are authored and still need execution. [Saved frozen viewport](./frozen-viewport-projection.md)

## Worksheet mutation name validation at 09:07 UTC

The editor and canonical worksheet create and rename operations now share name validation. Authored inserts recheck current names before applying. Case-only renames are allowed, and a rename that cannot be reversed because its source name already violates the rules is refused. The live Rust validator and independent oracles passed 24 cases. Full mutation and browser verification remain outstanding. The release and component-provenance handles were still live on the latest poll. [Worksheet mutation name policy](./worksheet-name-policy-1227.md)

## Worksheet creation and grid keyboard at 09:11 UTC

Worksheet creation now indexes occupied sheet identifiers and XML and opaque OPC paths in one pass. The isolated 4,096-sheet case went from 18.431 ms to 0.581 ms. Six Rust and independent SQLite/XLSX fixture cases passed. The full insertion law is queued. [Worksheet slot allocation](./worksheet-slot-performance-1227.md)

Frozen grid keyboard navigation now authenticates published bindings and rows before moving across the fixed and scrollable bands. The isolated source and independent workbook checks passed, and the mounted WGPU law remains unrun. The chart viewer now applies supported authored bounds and reversal to multiple cached clustered-column series. Its isolated Rust and openpyxl geometry checks passed, with mounted rendering pending. [Frozen input authority](./frozen-input-authority.md) · [Chart previews](./viewer-presentation-1227.md)

The local release and component-provenance jobs were both still live on the latest poll. The older worksheet pin test progressed from tooling promotion to position four in the test scheduler. The latest release artifact has not been staged.

## Worksheet focus and preview interaction at 09:17 UTC

Add Worksheet now publishes the new sheet's local navigator selection after its document mutation, using the final stored worksheet ID. The real source and shared declaration macro passed an isolated native probe, and openpyxl matched the six-step lifecycle fixture. The mounted palette and navigator laws are submitted. [Worksheet add focus](./worksheet-add-focus-1227.md)

Frozen native pointer handling now authenticates clipped cell rectangles and rejects drags through an unmaterialized gap. The source probe and independent workbook oracle passed, and the mounted pointer and keyboard laws were submitted together. Cached XY scatter now previews a single supported series as straight lines and circle markers in authored point order. Its source, schema and openpyxl geometry checks passed. [Frozen input authority](./frozen-input-authority.md) · [Chart previews](./viewer-presentation-1227.md)

The native release and component-provenance jobs were both still live. The latest release artifact has not been staged. The exact candidate, receipt-pinned promotion and browser smoke sequence has been confirmed against current repository sources. [Release verification handoff](./release-stage-verification-audit.md)

## Shortcut source and Drawing dependency recovery at 09:22 UTC

The browser and WGPU dispatch traces both carry the active locale into the retained command context. The new workbook-name cursor passed an isolated native and independent lxml oracle across four work budgets. Shift+F11 still needs a retained command to select the localized name, create the sheet, and publish its focus. [Worksheet shortcut and locale](./worksheet-shortcut-locale.md)

The standalone Drawing offline lock reconciliation reached Cargo and failed on a missing cache entry. The managed online retry is live and waiting for host admission. The main release and component-provenance jobs were both still live, and a new Pages build has not been staged. [Drawing catalog recovery](./drawing-catalog-release-recovery-1227.md)

## Exact workbook source, JPEG previews, and test routing at 09:27 UTC

The worksheet identity cursor now locates the actual workbook's sheet list before scanning its entries. Each discovered name stays borrowed until consumed. Twenty-five isolated cases matched lxml, including strict namespace lookalikes and missing lists. The pending integrated law will exercise packaged workbook lookup. [Worksheet shortcut and locale](./worksheet-shortcut-locale.md)

The viewer can now preview supported baseline JPEG pictures in the existing retained image surface. The actual metadata probe and independent openpyxl/Pillow checks passed. Standalone headless Chrome decoded the original workbook bytes, with mounted viewer and WGPU verification still pending. [Viewer presentation](./viewer-presentation-1227.md)

The earlier lifecycle test submission targeted the umbrella XLSX package and was interpreted as a library selector. The Base package owns those tests. A corrected grouped submission includes the two mounted lifecycle checks and four mutation and discovery laws. It is still waiting for tooling promotion. The release, component provenance and online Drawing lock reconciliation were all live on the latest poll. [Integration test routing](./test-rust-editor-laws-routing.md)

## Worksheet insertion diffs, retained naming and picture placement at 09:32 UTC

Worksheet inventory and retained name discovery share a metered sheet-ID decoder. Native and independent XML checks matched 60 fixture/grant combinations. Sheet insertion now emits sparse positional metadata edits, and its four native and lxml fixture cases passed. The retained localized name collector also passed its grant and cancellation oracles. Shift+F11 still needs whole worksheet insertion publication and mounted verification. [Worksheet insertion boundary](./worksheet-slot-retained-boundary.md)

The viewer now describes authored worksheet picture placement with validated start and end cells and localized offsets where present. Source and openpyxl/XML checks passed. The image remains in the accessible preview below the grid because the renderer has no worksheet-positioned image layer. [Viewer presentation](./viewer-presentation-1227.md)

The release and component-provenance jobs were both still live on the latest poll. The fleet readiness query could not read its store. The WGPU pointer and keyboard laws reached position five in the native test scheduler. No new Pages build has been staged.

## Worksheet removal and mounted test routing at 09:36 UTC

Forward worksheet removal now skips copying the removed sheet into an unused structural inverse. Exact undo still captures the worksheet and workbook metadata. Formula follow-up undo groups are reversed once. The isolated native clone witness and independent 4,096-row workbook fixture passed. The full mutation and undo law remains unrun. [Worksheet removal](./worksheet-removal-forward-1227.md)

The combined integration invocation was refused because the runner requires one target name per call. The editor and mutation groups were resubmitted separately and remain live in tooling admission. The native release, component provenance and online Drawing lock reconciliation were also still live on the latest poll. No new Pages build has been staged. [Integration test routing](./test-rust-editor-laws-routing.md)

## Formula preview, horizontal chart previews, and test admission at 09:41 UTC

Worksheet recalculation now keeps a borrowed preview when caches stay unchanged, including empty edit sequences. The focused native ownership probe and independent LibreOffice workbook oracle passed all four cases. Full mutation and undo tests were submitted together and remain pending. [Formula cache preview](./worksheet-cache-preview-1227.md)

The viewer now previews supported cached horizontal clustered bar charts with aligned categories, normal or reversed value axes, and a zero baseline. Actual-source and independent openpyxl/SVG checks passed. Integrated viewer rendering remains unverified. [Viewer presentation](./viewer-presentation-1227.md)

The corrected mutation and editor test groups both reached the native scheduler, at positions two and six respectively when last checked. The exact XLSX release and provenance processes were still alive. The 1,792 MB catalog waiter was confirmed to belong to a separate Lowpoly release, and the Pages checkout was verified clean at 09:40 UTC. [Release capacity inspection](./release-catalog-capacity-0939.md)

## Cache publication, mounted reveal, and release startup at 09:48 UTC

Worksheet recalculation now keeps each admitted cache diff and its inverse from the same preview pass, avoiding the normal cache replay. The actual capture helper passed the isolated ownership and inverse-order tests, and LibreOffice matched five workbook cases. The full mutation law is still pending. [Formula cache preview](./worksheet-cache-preview-1227.md)

Mounted React Find and Go To verification passed 26 tests, including actual offscreen row and column requests and stale scope/window refusal. Frozen WGPU reveal excludes measured fixed rows from the scrolling viewport and passed its isolated checks, with the mounted engine law pending. Up to four clustered horizontal bar series passed isolated and independent chart geometry checks. [Frozen reveal](./frozen-find-reveal.md) · [Viewer presentation](./viewer-presentation-1227.md)

The original release process was verified parked before runtime startup and then interrupted. The same release target is now directly waiting for its tracked startup reservation through `repo capacity run`. The current checkout still awaits a fresh release artifact. [Release startup handoff](./release-native-parking-0948.md)

### Worksheet insertion and release queue at 09:54 UTC

The canonical edit now validates the worksheet slot against current workbook package identity before applying the edit. The extracted native validator matched all 13 openpyxl/lxml cases. The repository apply-and-undo law remains pending. See [worksheet insertion package validation](worksheet-slot-authority-1227.md).

The mounted React find reveal tests passed 26 of 26. The scatter preview now handles two to four cached series with independent lengths and localized legends. Its extracted implementation passed the workbook and geometry checks. The mounted viewer remains pending.

The release capacity run 20261227T094829468Z-58123-tdp2i3 was live with 27 requests ahead at the last inspection. The worksheet mutation tests had merged at position two in their test queue. Pages staging remains pending on the release artifact and browser verification.

Worksheet insertion also preserves workbook relationship namespaces across three prefix layouts. The release identity audit confirms that candidate publication must be bound to the managed release receipt and that the Pages checkout currently holds an older receipt. See [release runtime identity](release-runtime-identity-0955.md).

### Browser drag and release at 10:00 UTC

The browser grid now ends an in-progress drag when the host replaces its published state, including a replacement that reuses the same revision number. The focused browser suite passed 27 of 27 and an independent openpyxl/jsonschema oracle checked the rectangle and worksheet IDs.

The worksheet allocation probe and SQLite/XlsxWriter oracle passed all seven path cases. The authority and namespace probes passed 16 cases. The two additional integrated Rust slot laws were submitted against the existing Base mutation suite in run 20261227T100024891Z-16832-qalyvw and await results.

At 10:00 UTC the release run was live with 27 ahead, 14 active grants and varying startup headroom. The expected managed Vite output had yet to appear. The Pages checkout was clean at 09:59 UTC and retains its prior build.

The exact worksheet undo payload now contains the complete sheet XML node. Two independent lxml/openpyxl and schema cases passed. The browser receipt guard now covers both the general journey suite and the static EN/DE smoke. The loopback server confirmed fresh receipt reads, and the static browser smoke requires a candidate digest. The viewer agent's focused validations covered up to four chart previews/notices per worksheet, including incomplete caches. Integrated Rust viewer and mutation runs and verification of the new static candidate remain pending.

At 10:09 UTC the managed release was still running in admission, with an earlier request holding priority after 1,189 seconds. The managed Vite output was absent. The exact candidate still needs a successful release build, receipt identity verification, EN and DE browser coverage, and Pages promotion. The build remains live.

### Worksheet authority, navigation and previews at 10:19 UTC

The authored worksheet relationship update now resolves the real namespace before changing the ID. The focused Rust and independent workbook namespace checks passed. The exact restoration law also exercises populated-slot text and binary encodings. The test job for the first two slot laws reached the existing mutation queue at position two. The newer integrated assertions await the owning suite.

The current worksheet ID minter and the resumable allocator share a bounded occupancy bitmap. The cold Rust and SQLite/XlsxWriter checks passed all seven fixtures. The numeric stream and allocation probe passed all 25 fixture/grant combinations, including a dense worksheet inventory and a reused workspace. See [retained worksheet insertion work](worksheet-slot-retained-boundary.md).

The mounted browser suite passed all 30 focused tests. The latest fixes preserve an active pointer selection when older delayed cell or row navigation reaches the viewport. Sparse chart caches now show the localized incomplete-data notice. The viewer discloses a fifth picture and a drawing scan stopped after 128 anchors. The viewer's source and independent workbook checks passed. Its mounted renderer remains pending.

The exact release capacity waiter was confirmed live at 10:19 UTC. Its 512 MB startup request remained behind an earlier request after 1,814 seconds. The fleet readiness query still could not read the fleet store. Pages staging and the new artifact's browser verification remain pending. See [release capacity](release-capacity-1016.md).

### Retained worksheet seed and release at 10:32 UTC

The editor now owns a source-bound worksheet seed that builds the localized name and numeric ID under bounded turns. Its focused source and independent workbook probe passed 12 modeled-turn cases. The mounted Store law remains pending. The live cold sheet minter uses a bounded lexical part ordinal reader. It passed 56 grant cases and seven end-to-end allocator fixtures in the focused native probe. See [retained worksheet insertion work](worksheet-slot-retained-boundary.md).

The release process was live in the global startup queue at 10:31 UTC after 2,546 seconds of waiting. The expected release output was absent. The exact candidate still needs production browser verification and then GitHub Pages staging.

### Current source and release at 10:46 UTC

The worksheet seed now resolves available part and relationship IDs under bounded grants. Both the existing minter and retained seed use the same allocators. Focused source and independent SQLite/openpyxl checks passed. The mounted Store test and multi-owner worksheet publication are pending. See [retained worksheet insertion work](worksheet-slot-retained-boundary.md).

The mounted browser suite passed all 31 tests after restoring both delayed-focus protections alongside ordered table-pointer replay. That replay has no full guest or native clipboard test. The viewer's localized authored chart titles and corrected clustered gap width passed source and independent workbook/LibreOffice checks. Integrated viewer verification remains pending.

The managed release was live at 10:45 UTC after 3,410 seconds waiting for startup admission. The host reported negative headroom and the expected release output was absent. The Pages checkout was clean. Browser verification of the new artifact and Pages staging remain pending.

## 10:58 browser entrypoint recovery

Six browser entrypoints and 1,968 modules passed named-import and path resolution. The shell's root-scoped publication, keyboard, gesture and document services and the focused results are recorded in [browser-root-migration-1227.md](./browser-root-migration-1227.md). The managed local release remains in admission and Pages still holds the previous receipt.

## 11:09 worksheet append preparation

The initiating Store read now supplies the sheet-list, workbook relationship, XML part and content-type insertion coordinates using bounded discovery and paid path retirement. Openpyxl/lxml and modeled grants passed; mounted verification is queued. See [worksheet-append-target-1227.md](./worksheet-append-target-1227.md). The last source-import scan remained clean across all six browser entries. Fleet cross-check found no verified remote owner artifact. The sole managed release is still in admission.

## 11:14 authoring and clipboard checks

Cold and retained worksheet identity selection now share target path formatting and the paid workbook-parent selection. The cold named route carries the logical sheet count and propagates slot selection failures. The source probes and independent oracle passed. Native formula copy preserves defined names that resemble out-of-grid cell references, with a red/green Rust probe and an openpyxl oracle. See [worksheet-append-target-1227.md](./worksheet-append-target-1227.md) and [clipboard-defined-name-shift.md](./clipboard-defined-name-shift.md). The mounted Cargo and Pages release are still waiting for host memory.

## 11:19 metadata and package compatibility

The append target now verifies workbook positional metadata and carries counts for the eventual sparse edit. The shared authoring policy uses a locally declared relationship prefix that keeps the sheet element in its original SpreadsheetML namespace. Focused native and independent XML/openpyxl checks passed. The reader now honors explicit binary content types for custom .xml-named package parts. See [worksheet-append-target-1227.md](./worksheet-append-target-1227.md) and [xlsx-opaque-part-import.md](./xlsx-opaque-part-import.md). Integrated native and Pages build verification remain pending.

## 11:24 verification refresh

The color-vision browser module now links to its Rust contract twin. Latest local browser closure checked 1,975 files across six entries with zero faults or unresolved imports, and the keyboard suite was still 7/7. The retained worksheet oracle covers exact relationship URI dialect selection and leading-zero metadata edits. The viewer now preserves a localized unavailable-image caption when an embedded drawing relationship cannot be resolved. The worksheet mounted test reached scheduler position 7 after preflight switched to the last coherent repo tooling group. The release waiter was still before startup at the latest poll. [Fleet inbox audit](./fleet-agent-inbox-audit.md) records replication evidence that limits claims about other replicas.

## 12:03 structural preflight and UTF-16

The bounded worksheet insertion verifier now composes exact four-lane shape, relative-link, original package, sheet-location, blank document, title/ID, roster and metadata checks. The current native probe compiled the production cursor source and passed all 268 fixture or grant cases. The original-read localized payload builders have independent XML/openpyxl and modeled retirement tests. The Store apply and formula cache transaction remain open. See [worksheet-append-preflight-1227.md](./worksheet-append-preflight-1227.md).

Cold and controlled UTF-16 XLSX and OPC ingestion are wired in source, with bounded write batching, transport/declaration normalization and cancellation coverage registered. The independent openpyxl workbook/OPC fixture passed in 20261227T115503114Z-21416-fysqiu. The actual integrated import, cancellation and ownership tests are awaiting the Cargo host gate. See [utf16-controlled-codec.md](./utf16-controlled-codec.md).

The current browser source scan passed six entries and 1,975 files in 20261227T120306932Z-64313-hmvo7e. The Pages release owner still lacks its index and provenance. The managed release and grouped verification remain queued.
