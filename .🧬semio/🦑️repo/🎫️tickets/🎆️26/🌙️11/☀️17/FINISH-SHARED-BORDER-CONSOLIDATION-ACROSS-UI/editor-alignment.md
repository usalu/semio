# Editor alignment and verification

[Earlier work, checks and file inventory](bounded-controls.md) · [Window layout findings](ui-audit-current.md) · [Ownership findings](ownership-current.md)

## Window layout

The original German prompt left 6.39 px between adjacent values. At 528 px only three of six buttons could be activated in the probe, and at 640 px only four. The values now form one shared row. They wrap on narrow screens. The desktop strip scrolls horizontally, follows keyboard focus and enters the tab order only on overflow. Chromium verified all six controls, with no gaps, at 320, 528, 640 and 1024 px. The desktop strip remained 24 px high.

A capped rail previously reserved 120 px through all four changes. The observer now tracks new and removed controls, ignores unrelated canvas mutations and measures at most once per animation frame after mounting. The Chromium probe measured 134, 150, 126 and 120 px in order. Disposing the window cancels scheduled work and disconnects both observers.

## Editor ownership

[Puzzle](puzzle-current.md) and [Lowpoly](lowpoly-current.md) exercise tool and utility precedence in multiple windows. The shell shares tools and commands across each app instance. A window owns its utility, action targets and unfinished local interaction.

## Native checks

The shared build queue lacked available headroom. Local runs used the requested fallback and reused compiled dependencies after host terminations. The graph host publishes palette inserts, wired inserts and deletion requests only when the scene declares them. All five native mark and edit tests passed against the shared JSON corpus, including the blank payloads. The fixture reader now resolves from the repository root.

Paint tool validation runs at deserialization. The filter round trip accepts the declared set and rejects unknown filters. Twelve native plane checks and 145 selection and focus checks passed. Both retained record targets passed the original range and cancellation cases.

## Follow-up verification

The keyboard and pointer checks cover focus after control replacement, overflow tab stops and updates during quick-action resize bursts. The 182 registered UI files passed 3,010 tests. Another 11 Vitest files passed 45 tests and ten Bun files passed 33 tests. The tree sweep follows the contiguous range in its own tree. It excludes disabled actions and checks availability again on release. The SQLite range check and DOM tests cover reversal and cancellation.

The original graph regression showed a wired insertion both in the operations list and in the pending wire slot. Native insertion now consumes the pending drop, leaving undeclared ports available for the chooser. The expanded five native cases and 13 renderer checks passed. The ten focused native record tests passed after funding the admission steps, settling in-flight receives before retirement and comparing the addresses of retained bytes independently of trait metadata.

The document component follows the browser tab’s own protection signature. The shared store changed concurrently from `complete` to `done` and the component and test doubles use that result. The preview keeps its URL across unchanged bytes, with the current shared implementation also bounding retained bytes. All 65 component checks passed, including refused attachment and undo. The recovery path forwards the abort signal and the actual acknowledgement and validates the retirement against the catalogue and head. A simultaneous abort cannot hide a quota failure. The 47 custody tests passed.

## Cross-editor verification

[DWG](dwg-current.md) records the app tool catalogue, local canvas gestures and the separation between a panel’s transient and its linked canvas. [Puzzle](puzzle-current.md) covers separate 2D, 3D and 5D windows. [Lowpoly](lowpoly-current.md) covers the removal of duplicate paint selection across its runtime and schemas.

The Layout canvas uses the shared input projection. Pan gestures do not issue drawing or application cancellation commands. Raster defaults an empty selection to layer selection across the native and React hosts. The focused Rust probes use the production functions with minimal stand-ins for the enclosing types, checked against SQLite. They cover five Layout and six Raster cases. They do not compile the full app crates.

Remodel previously returned lasso when the addressed window selected marquee. Seven Rust and SQLite cases now cover the explicit choice, explicit clear, missing entry and a scoped projection. Fifteen additional files across Procedural, GIS, Shooting, BIM, Process3D, CAD, Energy, Raster viewer, glTF and Block3D now read window utilities through the framework. Both Process3D render paths use the same engagement projection. The placement check uses its actual target, including when a panel addresses the only workpiece. Three two-pane cases verified the production lookup and projection against SQLite with stand-ins for rendering and labels. All 18 checked Rust files parsed with Tree-sitter. The mounted Process3D test remains separate from that isolated check.

## Recovery and layout checks

The Paint2D tests passed 417 checks. An attachment failure and a progress error remain readable. A failed transfer no longer offers cancellation. Chromium checked touch and desktop layouts at 156 × 168, 214 × 210 and 560 × 399. All 23 ChromePanels checks passed. Recovery messages share an edge with their controls and long messages scroll. The save row stayed 24 px high at 144, 312 and 720 px in English and German using the browser probe’s language adapter.

The TSX scan identified six gapped action groups among 695 files. The follow-up found zero matches for that pattern. The tutorial now scrolls and the desktop controls retain a draggable title area. The two component regressions first failed on doubled edges and passed after the fixes. TypeScript checked 129 selected sources with zero errors. The Norms preflight and bundled module now use the same stamped build identifier. The focused Bun test passed all five assertions, including the explicit rebuild override.

## Input and build consistency

An empty utility followed by null caused a second change with empty endpoints. The same issue affected the app tool. The host now normalizes empty IDs before comparing registers and avoids copying an unchanged app tool. The staging method ran against six sequential cases with a SQLite history oracle. The mounted event assertions also cover null followed by an empty ID.

Chromium exercised all ten title and tutorial controls at 176, 320 and 960 px. Consecutive cells had zero gaps. The tutorial strip scrolled at the two smaller sizes and all seven controls followed keyboard focus. The frame compositor is excluded from cell geometry measurements.

The directed graph presentation package imported the entire kernel to name the VCS identity trait through two re-exports. It now imports the trait from its defining crate and drops the unused graph engine dependency. The source test first rejected the previous dependency set. The new dependency fixture and the Ajv port, host-kind and snapshot checks passed. Cargo confirmed the smaller dependency graph without the kernel and UI contract components.

## Release and recovery paths

The full input run admitted 143 suites and 2,110 tests. Another 27 suites could not resolve the shared request activation imported by the browser and WGPU. After restoring one activation per handle, those 27 suites and the new activation suite passed 592 tests together. One additional regression caught an uncancellable wait when a retry arrived while a cancelled request was draining. All six request activation checks now pass. One caller can leave without affecting the others. Retirement settles outstanding callers and hands late actor cleanup to the owning host.

A packed notice imported a missing protocol. The new JSON contract and runtime guard reject invalid stage, counter, operation and failure data. Retry and cancel are tied to the operation and attempt, and stale revisions cannot reopen a finished notice. The progress area scrolls and shares its edges with both controls, including when several loads are in flight. All 24 packed tests passed, including Ajv and two-language DOM checks.

Site navigation and recovery, the partner credits and legal links now use the shared row. A broader TSX scan includes links, popovers and rendered actions. It found two remaining footer groups and then zero candidates across 695 files. The legal dialog keeps Close visible while its text scrolls. A 208 × 188 touch probe exercised both languages, with a stubbed site configuration and a failing storage adapter. All four recovery controls were reachable and the failure message stayed visible.

The storage limit notice used to reload on failed cleanup and matched unrelated document names by suffix. Cleanup now uses the durable outbox’s exact user and document index. Acknowledging an unreplayed edit also checks the claiming writer and the last adopted sequence so later edits survive. The regression initially removed the later edit. All 17 outbox tests, six storage-bound tests and 74 document and site component tests passed. A failed cleanup keeps the unload guard and offers a retry. The ordinary folder revert still intentionally discards the unsaved local edits of the affected document after confirmation.

The final focused type run checked 144 source files. The test harness resolves the two workspace installations of React 19.3 type declarations to a single workspace copy. Without this, TypeScript reported incompatible React ref brands across the demonstrator and UI package. The browser probes use the real controls and theme. jsdom runs also logged multiple Three.js imports, canvas-context limitations and React act warnings.

## Activation and window retirement

The four native directed graph presentation tests passed against the actual crate using the ticket’s isolated Cargo build. A preceding attempt to link earlier dependencies directly could not resolve the manifest. The packed notice also acquired a terminal failure state while work proceeded. Its wire schema, failure messages and stale-event handling now agree. The 24 packed tests passed again.

The browser and WGPU hosts now use one cancellation scope. Closing an instance aborts only its outstanding requests. Finished requests leave the scope, and synchronous abort callbacks can register new calls without losing them. A concurrent change enabled deferred recovery for captured calls. A scoped, reference-counted signal now distinguishes those calls in both hosts. Aborted signals are never treated as captured. A late successful open is cancelled before a replacement starts, and the handle still checks publication before activation. Seven request and retirement files passed 100 tests. Eight independent Bun tests passed, including SQLite comparison of the shared waiter count. WGPU tests now use the actual activation registry and exercise retirement when opening fails.

## Download delivery

The worker previously sent operations the page did not recognize. Both ends now share the bounded stream implementation. The handle routes reads and retirement to the owning actor and rejects an unknown owner. A completion is accepted only from the registered instance. The bridge attaches delivery for eager, lazy and replacement handles. Page teardown releases open sinks. When a write fails before the last chunk, the worker retires the exact guest operation over the declared jobs interface. The terminal read already removes a completed producer.

All 38 WGPU driver tests passed, including SQLite comparison of an operation ID beyond the safe JavaScript integer range. Seven stream tests passed, including file contents, cancellation during writes and rejection of a partial download. The tests use a DOM anchor spy and injected worker ports. They do not prove an installed GPU application can save an operating system file.

The frame worker now identifies Hub generations explicitly, matching the existing Store and local sources. The focused TypeScript check covered 163 files without errors. A further 27 tests passed for worker reload, isolated proof and asset ownership.

## Standalone interfaces

The Acoustic stylesheet sat outside the TSX review. The live German page previously overran 320 px, and the original toolbar, views, dimensions and cards had gaps. The three desktop panes now scroll independently. The three room sections use keyboard-operable disclosures. Replacing the content keeps their state, the band table state, the pane offsets and the focused control. The narrow action strip uses two aligned rows so all four file and history controls remain visible. The coverage and view strips scroll horizontally as needed.

The first border probe caught a two-pixel seam after the gaps were removed. The final Chromium runs measured one border on adjacent cells, no page overflow and no clipped groups at 320, 768, 1152 and 1440 px in both languages. The two desktop sizes restored a 90 px scroll offset and retained the open band table. All 36 Acoustic Node tests passed after reconciling the simulation output schema with the temperature-based speed field. The coordinator language pair previously measured 16 px apart. The isolated stylesheet check verified a shared edge and Tab navigation at 168, 320 and 640 px. It mounted fixture links without running the dashboard.

## Retained editor conventions

The framework added a completion variant for replacing document genesis. The AST check found eight non-exhaustive match blocks including the 5D nested brush. Process3D and Equation edit fixtures now reject unexpected genesis. TIFF, BMP, PNG and WAV tests also distinguish pending work from observed progress. The final Tree-sitter check found no missing variant among the explicit qualified download matches without a fallback. This is a structural check and does not compile those additional editor test crates.

## Static pages and startup

The static playground language pair and editor tiles, IFC document tools, camera movement controls and inspector now share their edges. Chromium measured the production playground markup and the IFC page with the loader disabled and representative button text. At 320, 760 and 1280 px neither page overflowed and the measured controls shared a one-pixel edge. This layout check did not run the IFC engine. The IFC tests use the installed Chromium channel. Source-append checks compare the outputs in memory and no longer depend on a different ticket's output directory. All 64 IFC tests passed from the workspace root. The full site run was interrupted by the host. A focused rerun passed the 12 relevant page and declaration tests.

The release notice keeps progress and text above one scrollable control strip. Keyboard focus brings each control into view. Chromium checked all five controls in English and German at 220 and 640 px widths. All 94 release boot tests passed using Node's TypeScript transform mode.

## Host projections and test routes

An empty tool ID used to survive in the projected app state even though input routing treated it as absent. The Rust and TypeScript host projections now normalize it at the boundary. The shared vectors passed through the TypeScript implementation with SQLite and through an isolated Rust probe using the five production projection functions against a small view type. The probe checked 11 host and input cases. The playground page now derives its editor type from the shared site declaration, including document examples. The expanded TypeScript check passed on 164 sources.

Lowpoly fixtures now send public edits and export through the mounted command registry. Typed multiuser edits use the existing argument decoder. Multiuser transforms preserve the actor's own metadata. Mounted export retains its effects for collection and the paint gesture passes the selected brush through the window context.

The CAD fixture now dispatches app edits without a window ID and keeps gesture metadata on the window. Hosted openings, backbone commits and visibility and clipboard tests use that split. The cross-editor scan initially found 38 CAD calls through the window helper. The rerun found no remaining literal app commands routed through either inspected action helper. Extending that scan to all four command shorthand methods and the full command constructor identified a further 21 calls. Thirteen CAD view and engagement operations now use the action roster shared by the world windows. The assembly keeps the original shortcuts, categories, arguments, icons and Show All write set. The persistent ownership fixture checks window and app membership in the assembled CAD definition.

The shared test harness now dispatches a named app command to the mounted app ID while preserving the original caller metadata and funding the initiating event. Flow, Raster, Wires, FEM, XLSX, mesh and B-rep fixtures use that endpoint. Layout already had an addressed command helper and now names it accordingly.

SQLite compared all 36 selected CAD and Lowpoly routes against their manifests, including bounded-catalog actions. Both directions of the literal fixture call scan passed. Tree-sitter parsed 31 Rust sources. These checks cover declarations and source routing. They do not execute the full CAD or other editor targets.

The octave profile also had a 3 px gap and two border strokes between its six buttons. The group now uses one edge per seam and changes from two rows to one as its own panel widens. Chromium checked all six labels and focus transfers to their matching coefficients at four viewport widths in both languages. All 37 acoustic tests passed.

The last TSX sweep covered 701 files and found zero matching action gaps. The two-way source audit found no conflicting literal command and action IDs across the 122 declaration groups it inspected. It cannot infer computed IDs. The older Tree-sitter grammar flagged three associated type defaults in the separate convention set. The workspace Rust parser accepted all 64 distinct sources from both lists, including those defaults.

Static startup, recovery, second-tab and waiting-update notices use one set of bounded rows. The long error-code probe first failed on horizontal overflow. A Chromium run checked shared seams, 44 px controls, focus and dismissal at 192 × 154, 320 × 480 and 960 × 600 in English, German and the combined-language fallback. The probe simulated low device memory, concurrent tabs and a waiting service worker. All 40 tests across startup, recovery and update passed with 225 assertions.

The four startup sources also passed the focused TypeScript check. On the native side, the full renderer run exited 143 at the actor decoder even with a separate code generation profile. The smaller surface fixture reached the test crate but also exited on a host signal. An isolated run used the actual five editor forwarding methods, their fixture implementations and the original assertions with minimal enclosing types. It passed instance isolation, panel consumption, identity and retry demand using the JSON case read through SQLite. The broader WGPU integration tests remain unverified.

The mixed Lowpoly sequences now identify the armed tool or utility explicitly and the mounted import, cancellation and snapshot cases use their declared command endpoints. Their live viewer controls remain actions. The shared settlement path renews budgets and consumes published pages, including composed events. The original dropped-layer case failed after its local 20-second loop. The refreshed dispatch scan, manifest checks and Rust syntax checks passed after the fixture changes, covering 69 Rust sources.

## Mounted editor and geometry checks

The object and media command tests and the mounted paint drag passed. The first mounted run caught an extra zero-length edge on every one of the forest mesh’s 57 face rings. The shared polygon reader now discards the repeated closing vertex when constructing working corners. It leaves the source untouched. SQLite confirmed 126 paired edges after omitting the self-edges. The extrusion fixture covers both ways to encode a closed perimeter.

Registering the mesh operations suite also exposed a lost UV seam, a bevel that crossed the opposite edge and a full selection that could not shrink. All nine native tests passed after the fixes. Three.js independently checked that the six face centers of the smooth unit cube reach ±0.5, that removing two adjacent cube faces leaves Euler characteristic 1 and that two 0.6 offsets cross on a unit edge.

All fourteen native mutation input tests passed, including automatic discovery of the intrinsic value document used by history. Ajv loaded all ten framework documents and validated the mounted import and export cases. The export case distinguishes a shell record from a committed mutation. The test checks the mesh, history entries, reversible state, mutation count and operation count.

The paired schema audit covers test and editor paths under the framework and plugin trees. Individual-record schemas receive the corresponding rows, including expected refusals. The stream check resolves the same two definitions as the TypeScript test. Thirteen stale schemas now describe the actual records, including the Dock accessibility rules, bounded file selection, Layout picker signatures and the zero-based Flow command ordinal. The Flow command list independently placed evaluate at 13 and flowEvalResolve at 32.

All 691 matched schema and fixture pairs passed. The sixteen Flow scenes had empty expected exports. Each SVG now parses with usvg and renders through Sharp. Poppler read each corresponding one-page PDF. The independent checks preserved the 542 × 542 negative-coordinate page and all fifteen 512 × 512 pages. Following nested transform and viewport groups in the single-path check restored the polyline segment and placement assertions. All 85 native drawing tests passed. The refreshed dock and drag checks passed 19 tests. The UI guide now links the shared components and dispatch helpers and describes the split-window check in English and German.

The pixel selection and pending import suites passed all 150 tests in a focused rerun. Selection, pointer and shortcut tests now wait for React updates. The shared cache lifetime case explicitly represents an unavailable rendering context in jsdom. The rerun emitted no React transaction warnings or canvas implementation errors. The test runner still reports multiple Three.js instances.

The complete input rerun passed all 2,750 tests in 174 suites. One compact panel trial click hit its 1.5-second limit in the original combined browser test. Its isolated rerun passed. The browser cases now reuse one build, use a fresh page per language and anchor combination and share one five-second browser action deadline. All four combinations passed across five host sizes, with focused tabs, both extremes of the scroll area, and the original and alternate branches exercised.

The complete UI rerun passed 3,020 tests across 183 suites. The broader mounted run confirmed history input resolution, stale cancellation rejection, face extrusion with undo, accessible panel names, modal extrusion, UV painting modes and cancellation. The export path may emit a filename-specific loss notice alongside its one download. The persistence check reads the geometry from the live mesh by object ID because the lightweight view snapshot intentionally omits mesh state.

In the multiuser test the transform was decoded into a typed record before reaching the command host. The record carries transform values but drops the gesture and commit markers. Both users now dispatch numeric gestures through the shared command entry point. The check keeps one committed snapshot for each preview wait and uses the framework turn limit. SQLite confirmed all four replay pairs use the same transform for preview and commit, and the renderer and tool protocol agree on all three press argument names.

Both mounted multiuser cases passed, along with history input resolution, in 3.06 seconds. The previous run spent 114 seconds waiting for missing previews. The new path covers provisional edits, all four transform fields, a remote paint operation, convergence, undo and redo. The mounted exporter passed the filename, byte decoding, exact geometry and history checks for OBJ, PLY and STL. The independent layer fixture must pick an object with paint layers and interpret an omitted input kind as text, the UI contract’s serialization default.

The chunked mesh import passed. Snapshot import initially rejected the operation-scoped load that the other mounted host checks already support. The snapshot test now accepts either load representation, verifies the decoded pixels, and checks for editable history changes using the same unapplied-command checks as export.

A late TypeScript check caught the extension timer reading an optional presence array. The timer guard now handles an absent array and still rejects unsolicited updates. The independent TypeScript parser and the three JSON cases covered empty, absent and nonempty presence, both with and without a UI patch. All 24 inbound request tests passed.

The final focused TypeScript check covered 166 sources in 5,791 files and reported zero errors. The isolated Rust check compiled the actual payload construction, input-kind predicate and host-load match with small enclosing types. It passed the forest source against SQLite, all four input-kind cases and both host load representations. This check is separate from the mounted run.

The mounted test confirmed the managed mesh survives pack and JSON round trips, preserves literal source text and restores geometry across undo and redo. Both panel tests passed with the default text kind and an active paint layer. The import and replacement commands are declared as mutations. Their history entries remain unapplied while the host holds the document load. Export is declared as a shell command. The fixtures now pin each declared kind separately. Ajv validated the snapshot, mesh import and export cases.

## Final verification and limits

The final native mounted run passed all 11 selected checks in 13.70 seconds. Both import commands accepted the painted sample and the exact byte limit and rejected one byte over budget. All three multiuser checks passed in their separate run. The history conflict test exercised two mutations and one blocked inverse. The source and test changes used the shared working directory. Native fallback was used where the fleet queue could not admit work.

The full WGPU renderer, DWG registry and Puzzle 2D, 3D and 5D integration runs did not reach the relevant tests before host terminations or repeated rebuilds. The isolated checks described here and in the linked reports cover narrower behavior. The scans cover static patterns and declared IDs. They cannot establish that every runtime-generated interface or every platform has been exercised. The runs were on macOS and Chromium. Windows, Linux and devcontainer execution remain unverified. The file inventory combines previous ticket interactions and linked work records because the earlier temporary inventory was no longer present. It may include reference files and omit paths without surviving records.

## Files

- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🪜️tool-prompt/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🪜️tool-prompt/🟦️.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/⏱️pane-sync/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/⏱️pane-sync/🟦️.ts)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/utility-reserve.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/utility-reserve.json)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/tool-values.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/tool-values.json)
- [audit-tool-prompt.cjs](audit-tool-prompt.cjs)
- [audit-pane-reserve.cjs](audit-pane-reserve.cjs)
- [bounded-controls-types.cjs](bounded-controls-types.cjs)
- [🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs)
- [🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🔬️plane-unit/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🔬️plane-unit/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🏠️host-core-impl/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🏠️host-core-impl/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🧪️tests/🏷️marks/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🧪️tests/🏷️marks/🦀️.rs)
- [🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json)
- [🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/🦀️.rs)
- [🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎟️work/🧪️tests/📥️bank/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎟️work/🧪️tests/📥️bank/🦀️.rs)
- [🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🧪️tests/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🧪️tests/🦀️.rs)
- [🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs)
- [Cargo.lock](../../../../../../../Cargo.lock)
- [🧰️framework/Cargo.lock](../../../../../../../🧰️framework/Cargo.lock)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.test.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.test.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/pane-mutation.test.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/pane-mutation.test.ts)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/keyboard-open.test.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/keyboard-open.test.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🟦️.ts)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🧪️tests/🟦️.test.ts)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🧪️tests/cases.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🧪️tests/cases.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/rename-row-navigation.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/rename-row-navigation.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/change-cancel.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/change-cancel.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/copy-name.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/copy-name.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/rename-composition.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/rename-composition.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/purge-focus.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/purge-focus.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🧹️recovery/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🧹️recovery/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/custody-lock.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/custody-lock.test.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/custody-retirement.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/custody-retirement.test.ts)
- [vitest-additional-ui.config.ts](vitest-additional-ui.config.ts)
- [additional-bun.json](additional-bun.json)
- [vitest-library.config.ts](vitest-library.config.ts)
- [vitest-library-trace.config.ts](vitest-library-trace.config.ts)
- [vitest-input-consistency.config.ts](vitest-input-consistency.config.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/protection.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/protection.ts)
- [✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs)
- [✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📥️envelope-and-scene-laws/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📥️envelope-and-scene-laws/🦀️.rs)
- [✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/gesture-scope.json](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/gesture-scope.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs)
- [raster-ownership.py](raster-ownership.py)
- [✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🦀️.rs)
- [✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-factories/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-factories/🦀️.rs)
- [✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🧪️tests/🚧️declared-action-law/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🧪️tests/🚧️declared-action-law/🦀️.rs)
- [✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🧪️tests/🚧️declared-action-law/canvas-mode.json](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🧪️tests/🚧️declared-action-law/canvas-mode.json)
- [layout-ownership.py](layout-ownership.py)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🚦️render-feedback/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🚦️render-feedback/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🚦️render-feedback/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🚦️render-feedback/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/render-feedback.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/render-feedback.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧩️component/recovery.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧩️component/recovery.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧫️fixtures/recovery.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧫️fixtures/recovery.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/💾️save-state/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/💾️save-state/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪤️stuck-program/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪤️stuck-program/🟦️.tsx)
- [save-strip.cjs](save-strip.cjs)
- [action-spacing.cjs](action-spacing.cjs)
- [action-spacing.json](action-spacing.json)
- [🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🏠️home/🟦️.tsx](../../../../../../../🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🏠️home/🟦️.tsx)
- [🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🎛️viewer/🌬️air/🟦️.tsx](../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🎛️viewer/🌬️air/🟦️.tsx)
- [🏢️semio-tech/📕️norms/🔨️modules/⏳️core-download/⚛️.tsx](../../../../../../../🏢️semio-tech/📕️norms/🔨️modules/⏳️core-download/⚛️.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎥️tutorial-ui/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎥️tutorial-ui/🟦️.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖥️fullscreen/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖥️fullscreen/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🪄️catalogue-spotlight/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🪄️catalogue-spotlight/🟦️.tsx)
- [🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts)
- [🧰️framework/🔨️modules/🎠️kernel/📦️packages/🟦️typescript/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🎠️kernel/📦️packages/🟦️typescript/🟦️.ts)
- [🏢️semio-tech/📕️norms/🧪️tests/📇️scoped-browser.test.ts](../../../../../../../🏢️semio-tech/📕️norms/🧪️tests/📇️scoped-browser.test.ts)
- [🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/bars.test.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/bars.test.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/bars.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/bars.json)
- [vitest-ui-registered.config.ts](vitest-ui-registered.config.ts)
- [✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔺️face-commands/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔺️face-commands/🦀️.rs)
- [✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔺️face-commands/🧪️tests/face-utility.json](../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔺️face-commands/🧪️tests/face-utility.json)
- [face-ownership.py](face-ownership.py)
- [window-utility-consumers.cjs](window-utility-consumers.cjs)
- [window-utility-consumers.json](window-utility-consumers.json)
- [window-utility-consumers.py](window-utility-consumers.py)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/🦀️.rs)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/window-utilities.json](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/window-utilities.json)
- [✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🖼️render-body/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🖼️render-body/🦀️.rs)
- [✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🦀️.rs)
- [✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🦀️.rs)
- [✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs)
- [✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️utilities/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️utilities/🦀️.rs)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play/🪟️editor-impl/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play/🪟️editor-impl/🦀️.rs)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-impl/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-impl/🦀️.rs)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/👆️placement/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/👆️placement/🦀️.rs)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs)
- [✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs)
- [✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gesture-reduce/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gesture-reduce/🦀️.rs)
- [✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs)
- [✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🧪️tests/dependencies.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🧪️tests/dependencies.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/📦️packages/🦀️rust/Cargo.toml](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/📦️packages/🦀️rust/Cargo.toml)
- [🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🧪️tests/🔬️rust-package-commands/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🧪️tests/🔬️rust-package-commands/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📣️host-events/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📣️host-events/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📡️host-events-intents-and-streamed-tick/register-events.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📡️host-events-intents-and-streamed-tick/register-events.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📡️host-events-intents-and-streamed-tick/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📡️host-events-intents-and-streamed-tick/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/🔧️tool-changed-host-event.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/🔧️tool-changed-host-event.json)
- [register-events.py](register-events.py)
- [control-bars.cjs](control-bars.cjs)
- [vitest-input-rerun.config.ts](vitest-input-rerun.config.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🧪️tests/sharing.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🧪️tests/sharing.test.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🧪️tests/sharing.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🧪️tests/sharing.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🔣️.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/notice.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/notice.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/notice.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/notice.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🔁️restore/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🔁️restore/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🧪️tests/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🧪️tests/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🧪️tests/🧫️fixtures/scoped-discard.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🧪️tests/🧫️fixtures/scoped-discard.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🧪️tests/navigation.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🧪️tests/navigation.test.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🧪️tests/navigation.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🧪️tests/navigation.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📨️protocol/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📨️protocol/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/deferred.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/deferred.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/📖️texts/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/📖️texts/🔣️.json)
- [♻️mit-bestand/🧺️demonstrator/⚛️footer.tsx](../../../../../../../♻️mit-bestand/🧺️demonstrator/⚛️footer.tsx)
- [🏢️semio-tech/📕️norms/🔨️modules/📰️notice/⚛️.tsx](../../../../../../../🏢️semio-tech/📕️norms/🔨️modules/📰️notice/⚛️.tsx)
- [legal-storage.cjs](legal-storage.cjs)
- [presentation-test.py](presentation-test.py)
- [presentation-build.py](presentation-build.py)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🪪️descriptor-and-instance-state/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🪪️descriptor-and-instance-state/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🔁️callbacks.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🔁️callbacks.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📥️inbound-request/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📥️inbound-request/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/🔣️.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔌️extension-runtime/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔌️extension-runtime/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛑️extension-io/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛑️extension-io/🟦️.ts)
- [🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🟦️.ts)
- [🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📨️messages/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📨️messages/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📤️segmented-download/bridge.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📤️segmented-download/bridge.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📤️segmented-download/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📤️segmented-download/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🧯️close-and-fault/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🧯️close-and-fault/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/📤️segmented-download/🧪️tests/delivery.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/📤️segmented-download/🧪️tests/delivery.test.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/📤️segmented-download/🧪️tests/delivery.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/📤️segmented-download/🧪️tests/delivery.json)
- [✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/styles.css](../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/styles.css)
- [✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/app.mjs](../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/app.mjs)
- [✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/app.test.mjs](../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/app.test.mjs)
- [✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/simulation.schema.json](../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/simulation.schema.json)
- [✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/layout.fixture.json](../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/layout.fixture.json)
- [acoustic-layout.cjs](acoustic-layout.cjs)
- [🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🖼️shell/🎨️.css](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🖼️shell/🎨️.css)
- [coordinator-links.cjs](coordinator-links.cjs)
- [coordinator-links.json](coordinator-links.json)
- [completion-matches.cjs](completion-matches.cjs)
- [completion-matches.json](completion-matches.json)
- [✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧵️command-surface/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧵️command-surface/🦀️.rs)
- [✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧱️board-events-and-fasteners/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧱️board-events-and-fasteners/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🎮️commands/🔊️edit-audio/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🎮️commands/🔊️edit-audio/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🚀️boot/🟨️.js](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🚀️boot/🟨️.js)
- [release-panel.json](release-panel.json)
- [release-panel.cjs](release-panel.cjs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-append.test.ts](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-append.test.ts)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-store.test.ts](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-store.test.ts)
- [static-layout.cjs](static-layout.cjs)
- [playground-start.ts](playground-start.ts)
- [static-layout.json](static-layout.json)
- [🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs)
- [🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts)
- [🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🟦️.ts)
- [🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🔬️window-view-context/🔣️.json](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🔬️window-view-context/🔣️.json)
- [host-projection.py](host-projection.py)
- [lowpoly-native.py](lowpoly-native.py)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️support/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️support/🦀️.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/🦀️.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗑️object/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗑️object/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/👯️multiuser/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/👯️multiuser/🦀️.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/workflows.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/workflows.json)
- [fixture-routes.py](fixture-routes.py)
- [fixture-syntax.cjs](fixture-syntax.cjs)
- [fixture-routes.json](fixture-routes.json)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📋️visibility-and-clipboard/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📋️visibility-and-clipboard/🦀️.rs)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔌️backbone-commits/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔌️backbone-commits/🦀️.rs)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧱️hosted-openings/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧱️hosted-openings/🦀️.rs)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🪟️verb-ownership/🔣️.json](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🪟️verb-ownership/🔣️.json)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs)
- [✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs)
- [✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs)
- [✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🌱️boot/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🌱️boot/🦀️.rs)
- [✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🧰️context/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🧰️context/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/worksheet-pin.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/worksheet-pin.rs)
- [✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧪️cases.rs](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧪️cases.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/✏️editor/🧪️tests/🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🦀️.rs)
- [check-rust-syntax.py](check-rust-syntax.py)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/📐️layout/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/📐️layout/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🚨️failure/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🚨️failure/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🛡️update/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🛡️update/🟦️.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🛡️update/🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🛡️update/🧪️tests/🟦️.test.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/📐️layout/🧪️tests/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/📐️layout/🧪️tests/🔣️.json)
- [static-boot.cjs](static-boot.cjs)
- [focused-crate.py](focused-crate.py)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🚨️failure/🧪️tests/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🚨️failure/🧪️tests/🟦️.ts)
- [static-types.cjs](static-types.cjs)
- [surface-forwarding.py](surface-forwarding.py)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/effects.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/effects.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import.json)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import.schema.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import.schema.json)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/cancellation.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/cancellation.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/cancellation.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/cancellation.json)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/sequences.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/sequences.rs)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧱️polygon/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧱️polygon/🦀️.rs)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/📦️packages/🦀️rust/Cargo.toml](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/📦️packages/🦀️rust/Cargo.toml)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧪️tests/🧫️fixtures/operations.json](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧪️tests/🧫️fixtures/operations.json)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧪️tests/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧪️tests/🦀️.rs)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🔗️assembly/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🔗️assembly/🦀️.rs)
- [mesh-rings.py](mesh-rings.py)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🪶️decimate/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🪶️decimate/🦀️.rs)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🪚️bevel/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🪚️bevel/🦀️.rs)
- [🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🎯️select/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🎯️select/🦀️.rs)
- [🧰️framework/🔨️modules/🛂️manifest/🔡️mutation-inputs/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🔡️mutation-inputs/🦀️.rs)
- [🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧪️mutation-inputs/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧪️mutation-inputs/🦀️.rs)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export.json)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export.schema.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export.schema.json)
- [mounted-oracle.cjs](mounted-oracle.cjs)
- [paired-fixtures.cjs](paired-fixtures.cjs)
- [✏️s/🔌️plugins/🀄️wfc/⚙️engine/🧿️oracle/🧰️step-context/🧪️tests/contract.schema.json](../../../../../../../✏️s/🔌️plugins/🀄️wfc/⚙️engine/🧿️oracle/🧰️step-context/🧪️tests/contract.schema.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/file-open.schema.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/file-open.schema.json)
- [✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/📡️host-wire/🔣️.schema.json](../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/📡️host-wire/🔣️.schema.json)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧪️tests/dock-aria.schema.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧪️tests/dock-aria.schema.json)
- [✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🧪️tests/projection.schema.json](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🧪️tests/projection.schema.json)
- [🧰️framework/🔨️modules/🌱️value/🛬️decode/📬️outcome/🛬️receiving/📦️effect/🧪️tests/accepted-proof.schema.json](../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/📬️outcome/🛬️receiving/📦️effect/🧪️tests/accepted-proof.schema.json)
- [🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🔗️sealed-shared-receiver/🧪️tests/source-bank.schema.json](../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🔗️sealed-shared-receiver/🧪️tests/source-bank.schema.json)
- [🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🎟️work/🧪️tests/alias.schema.json](../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🎟️work/🧪️tests/alias.schema.json)
- [🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🧪️tests/copy-release.schema.json](../../../../../../../🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🧪️tests/copy-release.schema.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️work/🧪️tests/⏱️opportunity/opportunity.schema.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️work/🧪️tests/⏱️opportunity/opportunity.schema.json)
- [✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🪟️viewport-index/🧪️tests/physical.schema.json](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🪟️viewport-index/🧪️tests/physical.schema.json)
- [✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import-job/picker-signatures.schema.json](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import-job/picker-signatures.schema.json)
- [✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🧵️retained-commands/📸️evaluation-read/🧪️tests/store-read.schema.json](../../../../../../../✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🧵️retained-commands/📸️evaluation-read/🧪️tests/store-read.schema.json)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/scene-style.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/scene-style.json)
- [scene-exports.cjs](scene-exports.cjs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🔬️drawing-kernel/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🔬️drawing-kernel/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🔬️geometry/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🔬️geometry/🦀️.rs)
- [🧰️framework/🔨️modules/🖱️ui/README.md](../../../../../../../🧰️framework/🔨️modules/🖱️ui/README.md)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🫥️pending-import/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🫥️pending-import/🟦️.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/compact.test.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/compact.test.ts)
- [scrub-ownership.py](scrub-ownership.py)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/panels.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/panels.rs)
- [idle-presence.cjs](idle-presence.cjs)
- [idle-presence.json](idle-presence.json)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/🦀️.rs)
- [mounted-contracts.py](mounted-contracts.py)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot.json)
- [✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot.schema.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot.schema.json)
