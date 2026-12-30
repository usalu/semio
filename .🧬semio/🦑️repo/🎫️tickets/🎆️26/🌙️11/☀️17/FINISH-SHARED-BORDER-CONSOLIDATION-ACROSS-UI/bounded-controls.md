# Bounded controls and editor ownership

## Related checks

- [App tools and commands, window actions and utilities](mode-scopes.md)
- [Window routing, draft isolation and imports](review-window-ownership.md)
- [Shortcut ownership across app replacement](shortcut-lifetime.md)
- [Shared frame transfer between nested editors](scope-ownership.md)
- [Selection, menus and editor focus](editor-menu-focus.md)
- [Review controls and keyboard ownership](review-input.md)
- [Scrolling and pinned edges](dynamic-scroll.md)

## Layout

Percentage heights on an inner scroller were measured against an auto-sized frame. A toolbar limited to 40% of a 200 px pane took 200 px. Chromium now measures 80 px. The shared row places the limit on the stationary frame. A wrapped or vertical group scrolls inside it, keeping the outer edges in place. The control can receive keyboard focus while overflowing and leaves the tab order once it fits. The map retry button travels with the message. Completion menus observe the available pane and keep the active item visible.

## Input and ownership

A pending picture can be dismissed after a new operation takes ownership. Only a current picture may cancel the operation. Service refusals now use the localized contract for unavailable, busy and shared-document cases. The document library's concurrent storage change was present on reinspection and passed the reload checks.

## World, map and panel checks

Ink and 3D windows use the shared input hook in window-only mode. Clearing a utility returns the pane to selection, even with an active app tool. Consumers of the combined input still see the shared tool when no window utility takes precedence.

Chromium measured the terrain fold control extending to 311 px in a 240 px touch pane. The progress rail now scrolls inside a half-height frame and keeps all four actions reachable. The terrain test explicitly supplies the English locale for its English keyboard assertions. The map uses the same fixed frame for touch targets, contrast and bounds. Its portable contract checks credit, progress, legend and action scrolling.

A folded panel now observes its border box and releases its parked width when the window resizes. Both folded hosts use the same closed tab state. The search focus test mounts a tree large enough to have a search field and checks the actual focused element and Escape. The shot guide test checks the existing container-relative aspect constraint.

At 150 × 180 the map had just 24.83 px for a 44 px button. The action and readout rows now participate directly in the overlay column layout. The column can scroll when expanded search and credits need more space. The Chromium test checks 150 × 180, 256 × 320 and 480 × 400 in English and German, including expanded search at the smallest size.

## Task manager and chat

The running task list stays mounted when the actor table folds. Folding detaches the runtime metrics subscription. The transcript follows incoming messages only while the reader stays at its end. Chat and approval actions wrap in a shared frame. Chromium checked all three approval choices in a 164 × 200 German pane and a 320 × 480 English pane.

## Documents and recovery

Both browser and local lists use named scroll regions inside fixed frames. Short lists no longer add an extra tab stop. The local list uses connected rows with full-width file buttons.

The worker referenced a missing archive event contract and coverage fixture. The restored contract checks the event kind, receipt, client and scope. The artifact decoder validates the packed bytes. The missing guest inspection module now uses a disposable app instance and the plugin's optional replay coverage reader. It checks the archive and document before accepting coverage and after disposal. The current archive API returns an inspection operation. Both replay and local coverage now pass that same operation and signal to the reader. A fractional ID is rejected before the first read. The SQLite cases exercise late progress callbacks after disposal, with 70 assertions in ten tests. Stale operations cannot update progress. The adapter now has a reader. The tests inject a plugin and verify that neither a different document nor a different app instance can establish ownership. These checks do not prove live plugin support.

## Closing a document

A folder close now seals the attached app instance, waits for its work, persists under the same owner and asks the worker to prepare and commit. A cached saved indication cannot stand in for the worker receipt. Repeated closes cannot take the original seal. On both the first attempt and retry, cancellation during commit waits for the worker. A closed receipt detaches that instance and a cancelled receipt leaves it attached. A regression test caught a retry releasing the seal too early.

The dialog starts on Stay. Its content and wrapped actions share one bounded scroll area. Only a successful file export from the current prompt enables discard. Two quick presses start one export. Tests switch between identically named documents and complete the older save last, in both success orders. The lifecycle and retirement fixtures now supply the shell session and language. The recovery double allocates distinct IDs for the inspector and replacement instance, so tests can observe which of them is retired.

## Search and CAD

The REPL and shell search use the same label keys. CAD leaves the placeholder to the shared activity state and renders matching suggestions in a scrollable section below the input. The button exposes its expanded state and the menu it controls. Removed the unused English string export. Tests render both languages through the real UI provider. CAD and the shell now share the same keyboard decision. Only unmodified Tab with an available inline suffix completes text. An open list, Shift+Tab, other modifiers, composing input and an already complete name do not trigger completion or execute a command. Alt+Down and Alt+Up control suggestion visibility. The four modified Tab cases failed before the change. All 68 focused search tests passed after the routing changes. The capturing CAD listener now checks the origin against its own mounted editor before handling undo, deletion or engagement input. The active pane owns the search field even if another shell holds focus. A standalone editor cannot borrow a nearby shell’s only search field. Inactive hosts, nested editors, controls and unrelated targets are covered. Removed the synthetic Tab that moved focus and discarded modifiers. A disabled nested editor retains its boundary so its parent cannot capture its keys. Nested window tests caught an inactive child borrowing its parent’s active state, a shell without its own pane borrowing the outer editor’s search and Escape returning to a nested viewport. Lookups now compare both the registered shell and the DOM shell marker. Chromium verified Escape with a nested viewport before the editor’s own canvas.

## Interpreted controls and layout

Rust ContainerRole, the generated TypeScript contract and the retained wire reader agree on all nine roles, including cardStack and card. Activatable plain containers had independent borders and the parent stack left visible gaps. They also dispatched disabled clicks and lacked keyboard activation. The interpreter now includes those controls in the shared row, preserves the authored accessible name and disabled state, and handles Enter and Space once. All six portable activation cases and all 355 interpreter suite checks passed.

One Chromium layout case timed out while polling the initial PageDown during a full run. It passed in isolation. The test now waits for each real scrollend event and checks the final offset before the next key or wheel gesture. All 56 focused layout checks and the complete UI rerun passed.

## Canvas redraws

The renderer previously constructed a new Path2D on every clip and fill. The private canvas drawing path now reuses the same geometry for the lifetime of the read-only segment array. Editing geometry requires a new array, as specified by the scene contract. Public path construction still returns independent mutable paths. Three.js checked the SVG geometry, and Chromium compared every pixel with freshly constructed paths in four nonempty frames. Panning and changing opacity reused a path. Changing geometry created a second path. Returning to the original reused its path.

The 10,000-layer script benchmark before reuse recorded a median of 10.34 ms and a worst frame of 24.29 ms. The combined run after reuse measured 15.77 ms on the first frame, 2.12 ms median and 4.60 ms worst across the next 29 frames. The separate final run measured 15.12 ms, 0.87 ms and 2.40 ms respectively. Another isolated run took 16.35 ms on first paint. These are host-dependent measurements with a simulated canvas. They do not prove a 16 ms first-frame bound or GPU performance.

## Editor conventions

[Initial Rust review](editor-conventions.md) covers app plugins, OS and framework modules. The scan lists candidate references, including independent reads. It is not a defect count.

Both shell reducers used to clear the other register. A tool now stays selected across every window and each utility stays with its own window. Repeating a choice keeps the register unchanged. Explicitly clearing a window utility differs from leaving it unwritten. The new sequence exercises two windows and a shared tool. The TypeScript suite exercised 81 single-step fixtures and the sequence. Both prior exclusion cases were replaced.

Raster, Puzzle and Lowpoly use the manifest's gesture selection rule. Only the addressed utility takes precedence over a shared tool. A panel can follow focus. Waiting for the app tool no longer stalls a window with a published utility. The tool-run panel and implicit start now choose from app tools alone, even when a window utility has the same identifier. A declared tool in the active mode and then the first declared tool are the fallback choices.

The shared builder, GIS and Remodel no longer request token gaps between adjacent controls. The interpreter now respects the declared direction and wrapping for groups. The vector, colour and reference list wire examples exercise the same layout in the renderer.

## Ownership and layout regressions

The addressed window takes precedence even if its exact ID also names a window kind. Previously a published choice of snap was replaced with measure from a focused sibling. Both implementations now avoid the roster scan when the request already identifies the current pane.

An eight-step draft sequence shares a name across an app command and two window actions. It checks resets, stable previous state and ordinary IDs such as constructor. The TypeScript reducer now uses own entries and one state copy per accepted transition. The extra-window fixture checks that removing a window drops its title, icon, action expansion, fold preference, staged arguments and utility, while retaining fixed panes and app choices.

Chromium mounted interpreter output with the UI theme. Vector fields wrap at 160 px and share a horizontal row at 480 px. Colour and reference controls also stayed inside the pane. The response fixture uses representative Forms nodes, the interpreter and the actual response stylesheet. The German pane had 208 px of horizontal content in 160 px and a 480 px document height in a 180 px pane. The form now has no padding or row gap, uses the shared borders and scrolls inside its pane. Keyboard traversal reached the last button at 160 × 180 and 520 × 340. This test injects the stylesheet directly and does not boot the Forms plugin.

Table drag and menu controls share a continuous row. The space title and live status stack inside their cell. Sync status text wraps within the available width. Icon-to-label spacing inside a single control, text readability and badge separation remain intentional.

## Folding and gesture routing

Labeled sections now open by default in both renderers. An explicit disclosure setting on a labeled group gives it the same control. An ordinary horizontal group stays a row. The browser uses Collapsible to preserve the mounted subtree. Its button exposes expanded state and a reference to the content and keeps focus through a toggle. A portable English and German fixture is shared with the native accessibility projection test.

The Lowpoly command worker considered a staged paint fill before dispatching UV input. Its admission and dispatch paths now consult the same window utility predicate. The fixture covers five UV tools and an explicit clear while fill remains armed.

## Media controls

The browser media overlay used a hidden-overflow column with 4 px gaps, padded on all sides. Its progress bar exceeded the narrow pane and a tall control stack could collapse the video. Controls now scroll inside a stationary frame, using the same cell markers as other shared rows. When video is present the controls can use up to half of the slot. The browser check at 120 × 54 and 420 × 220 exercises loading, cancellation, occlusion, disposal, a focused selection slider and video bounds. The video transport supplies empty test bytes to exercise host geometry before decoding. Playback quality is outside that test.

## Reducer and gesture ownership

The shell and the agent now replay the same action and command drafts, utility and tool changes, and expanded pane sequence. The first explicit null for an action pane must survive projection. Subsequent identical writes preserve the state reference. Empty identifiers are rejected before host lookup. One reducer path now handles argument staging and reset in both scopes. The independent database comparison checks the projected values per app and window.

Canvas and world gestures follow the surface document. Moving focus to a descendant leaves the gesture intact. Moving outside cancels it. A 3D selection tracks only the initiating pointer. Releases, cancellation and lost capture for a different contact leave the selection untouched. An abort suppresses the matching pending release while preserving the window contact counter. The shared input guard also recognizes a control adopted by a different document. Clean interpreted fields yield history to the app and dirty drafts keep their text history.

## Document boundaries

Shell focus, registration counts and activity listeners follow the owning document. The last release detaches that page’s listeners. Keyboard delivery, deferred button activation, viewport replay and touch menus recognize adopted controls. Held input cannot follow a surface into another document. A long press counts movement only from the contact that started it. Other contacts can still cancel a long press by starting a pinch.

Chromium reproduced foreign window and document events cancelling a selection and a late capture throwing NotFoundError on an expired pointer. The document check compares document identity, including in browser test environments that wrap the global window. The narrower check restored pending Board menu dismissal by Escape. Unexpected capture exceptions still propagate.

## Native payload alignment

The native Paint2D writer reserved the key press and used an undefined variable for emission. It now writes press for fills, brush strokes and masks, including every phase of a streamed stroke. The React and Rust tests share an explicit JSON contract for the key and reject gesture as a second name. The plane benchmark calls the same local layer chunker as the random-edit law. This avoids creating a dependency on the umbrella scene crate.

## Native verification follow-up

The plugin test reader keeps its payload alive while reading the progress bytes. The glTF projection declares its fallible byte slice type. Puzzle’s workspace refresh locked zero package upgrades. The render path already requested a per-panel update from a mounted owner, but the app and editor contracts lacked the two methods. Both declare the request and its acknowledgement. EditorApp forwards both with the original instance owner. The new JSON cases check rejection of a foreign instance and a different panel before consuming the matching request.

The native record tests used obsolete grant-only entry points. The tests now use the shared finite effect bank and decoder session, conditional receipt checks, and controlled retirement. Checks for denied steps, unchanged demand, heap accounting, explicit output and closure still run against the original JSON examples. Separate framework UI and record jobs keep their results independent.

## Texture placement

Lowpoly run 20261229T202240356Z-99073-ff69if reached the paint commands after the glTF correction. Its scanline PNG reader imported a missing PictureFit type. The original full-image calculation is now shared with that reader. Both use the same nearest-centre coordinates, aspect fit and transparent margins. The native run requests the model, command and editor checks, including validation of a damaged PNG ending.

## Visible shared borders

A hidden child could keep a line-ending marker, leaving a divider on the wrong side of an edge. Switching a wrapped toolbar between a div and a section could also leave measurement attached to the detached node. The same geometry observer now serves nested wrapping rows without one owner unregistering another. Only visible cells participate in placement. Changing the host tag reattaches the observer. The row still reads geometry in batches before applying border attributes.

The four remaining explicit gaps found in renderer TSX are within labels, swatches, status messages and name/count pairs. Spacing inside a single control is intentional. Adjacent controls retain shared boundaries.

## Verification

- The failing hidden-cell and replacement-host regression now passes. All 12 wrap checks passed. Chromium verified 10 layouts with both CSS hiding and HTML hidden state, including touching rectangles. All 11 scroll keyboard paths passed again. The registered UI run passed 3,009 checks in 182 files. The selected TypeScript run passed for 93 sources.
- The six native requests were polled again. All still waited for capacity. The plugin and Puzzle jobs reported waits of 4,699 and 4,048 seconds respectively. The host reported negative memory headroom after the UI run. No request was duplicated or taken out of the queue.


- Independently evaluated the fit formula on the committed Pillow outputs for 8×4 into 16, 48×16 into 16, 96×32 into 64 and 5×9 into 64. All four byte arrays matched.
- Framework 20261229T204840342Z-67033-cb155v passed 11 checks including randomized canvas layer updates, default window selection, UI recipe conformance and eight text overlay cases. The only failing assertion compared filterAmount 0.0 to 0 in a JSON value. The shared fixture now expresses zero filter amounts as floating point values. Parsed numeric values are unchanged and the 145 Paint2D tests passed again.
- Native reruns remain pending for framework UI, renderer and mounted surfaces, tool-run plugin, Puzzle, Lowpoly and packed records. Admission headroom measured 626 MB with 12 waiting requests after the last 15 minutes without an admission for those six jobs. The earlier isolated register probe was superseded by the full successful shell checks.


- Earlier compile failures and the corrections submitted for verification include Lowpoly 20261229T184846705Z-57625-nazdui (glTF error type), plugin 20261229T173040242Z-67795-s4odoa (borrowed payload), renderer 20261229T193716013Z-76670-uffjs0 (mounted panel contract), and framework 20261229T193718304Z-78568-q46gmv (29 record test API errors).
- The expanded Tree-sitter check parsed 32 of 34 Rust sources without errors. Its grammar reports three existing associated type defaults in the two declaration traits. The native compiler is the deciding check for those declarations.


- All 16 native shell checks passed in 20261229T190333966Z-92931-u8d5dw. The independent fixture constructor, schema, app and window registers, and draft scopes were included.
- Renderer 20261229T181733048Z-89109-5veo1y identified the undeclared Paint2D key. Framework 20261229T170734351Z-19082-kd9yg9 found the stale plane benchmark import. Both were corrected and resubmitted with focused tests. All 145 browser host Paint2D checks passed with the shared wire contract. The TypeScript check passed for 92 selected sources.
- Puzzle 20261229T170801850Z-19158-4wat3w stopped before compilation on a stale locked workspace. An offline workspace refresh was requested.


- After the document and touch changes all 2,616 input checks in 165 files and 3,008 registered UI checks in 182 files passed. The React and Three.js warnings remained nonfatal.
- Shell rerun 20261229T175238974Z-27578-q6h3lh exited before testing. The store engine required ScopedTransitionRowComparison. Its defining crate and the current replication package both export the type through the OS protocol path. A fresh shell run was submitted.


- Both native disclosure and accessibility checks passed in 20261229T173803540Z-91642-vvr5pb.
- All six document cases and adopted Escape passed in Chromium. All 14 Bun input cases passed, including propagation of InvalidStateError. All 27 Board cases passed. The combined input run passed 2,612 checks in 165 files. After adding four touch cases the focused shell and held-control run passed 54 tests. The selected TypeScript check passed for 91 sources.


- All 150 agent checks passed. Eleven scope checks passed with 52 assertions, including the SQLite comparison. Thirteen editor input tests passed in Bun with JSDOM.
- The focused canvas checks passed 55 tests. The 3D selection checks passed 24 cases and all 637 tests in the 56 world and input files passed. All 42 history route tests passed after four cross-document cases failed on constructor checks. TypeScript found zero errors in 84 selected sources.
- The Lowpoly locked check initially rejected the workspace lock. The offline refresh succeeded and the editor check was submitted again.

- Five shell tests including 81 fixtures and both cross-window sequences passed. Ten Bun checks compared the manifest and React input reader against the portable cases, projected drafts using SQLite and independently checked app offer ordering.
- All 359 interpreter checks passed. Chromium passed the six composite sizes and two response sizes. Table, SpaceBrowser and ShellSync passed 6, 36 and 40 tests respectively. Three additional syntax-tree checks passed.
- The Rust parser accepted 22 files. Native execution is recorded separately.

- The combined editor run passed 2,533 checks in 162 files, including both opt-in paint benchmarks. A separate rerun of both benchmark cases passed after the fixture was typed against the scene contract.

- All 113 close, retirement and recovery checks passed. Chromium reached Save and Discard at 122 × 88, 220 × 154 and 510 × 330 without horizontal overflow.
- Six CAD structure checks and two rendered translation checks passed. TypeScript found no errors in 16 selected CAD and UI sources.

- Chromium mounted two search windows side by side and verified that viewport keys reached their own field, sliders kept their keys, Shift+Tab went back, Tab completed a partial name and another Tab moved focus without submitting. Chromium passed 11 dynamic scroll and keyboard cases and four completion layouts.
- Vitest passed 362 bounded controls checks, 165 ink checks, 65 import checks, 353 graph checks and 64 text window checks. These suites overlap. React emitted test-environment warnings.
- Bun passed 15 checks including SQLite comparisons. The focused TypeScript check found no errors in 70 selected files.
- All 3,008 registered UI tests in 182 files passed with three workers. All 626 checks in the 56 world and input suites passed, as did 188 shell checks in seven files. The smaller panel run passed 604 checks. Chromium and React passed ten focused world tests after the sizing, locale and input changes.
- All 102 grid and document checks passed. All ten guest ownership checks and five archive wire checks passed, including SQLite and Ajv comparisons.
- The missing replay sources arrived after the first native checks. Both offline Cargo workspace updates exited successfully with zero packages upgraded. The native shell compiled. Fifteen of sixteen checks passed in 20261229T170514876Z-11859-h8v0mh, including replaying the JSON corpus, command drafts and the two-window sequence. The independent Rust setup still constructed the old empty extra-window case. The setup now supplies the removed and surviving windows. A rerun was submitted.
- Renderer build 20261229T165344970Z-84131-xgsruh reached the retained-command crate after 936 compilation messages and reported that OriginalTurnFailure lacked into_plain_refusal. The current job source already defines the consuming method, so the build was resubmitted. The implicit tool-run selection check, disclosure accessibility, framework, Lowpoly and Puzzle checks also requested capacity. The isolated check was submitted before the tool-run correction. The fleet declined the Puzzle request after 3,600 seconds with all candidate workers drained. The local test remains queued.

## Files

- [📚️DocumentLibrary/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx)
- [🪝️shell/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx)
- [✏️TextEditor/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🟦️.tsx)
- [🪟️ink-overlays/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🪟️ink-overlays/🟦️.tsx)
- [🕸️NodeGraph/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🟦️.tsx)
- [🧭️TiledMapHost/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🟦️.tsx)
- [🫥️pending-picture/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx)
- [📝️staged-args/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx)
- [🔤️completions-rename-and-menu/choices.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🔤️completions-rename-and-menu/choices.tsx)
- [🪢️SharedBorderRow/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx)
- [🪢️SharedBorderRow/bounded.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/bounded.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/dynamic-scroll-browser.cjs](dynamic-scroll-browser.cjs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-bounded-controls.config.ts](vitest-bounded-controls.config.ts)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/bounded-controls-types.cjs](bounded-controls-types.cjs)
- [🩹️gpu-recovery/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🩹️gpu-recovery/🟦️.tsx)
- [🫥️pending-picture/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.ts)
- [🗣️refusal/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts)
- [🖱️viewport/window-utility.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/window-utility.ts)
- [🧰️ink-session-state/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧰️ink-session-state/🟦️.ts)
- [🪢️SharedBorderRow/shared-border.test.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/shared-border.test.tsx)
- [🧪️tests/sentence.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🧪️tests/sentence.test.ts)
- [🧪️tests/sentence-cases.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🧪️tests/sentence-cases.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-world-bounds.config.ts](vitest-world-bounds.config.ts)
- [🌍️scene-lanes/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌍️scene-lanes/🟦️.ts)
- [🏔️terrain-hud/🟦️.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🏔️terrain-hud/🟦️.test.tsx)
- [🪟️status-rail/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🪟️status-rail/🟦️.tsx)
- [🪟️status-rail/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🪟️status-rail/🟦️.tsx)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-folded-controls.config.ts](vitest-folded-controls.config.ts)
- [📑️panel-chrome-tab-bar/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📑️panel-chrome-tab-bar/🟦️.tsx)
- [🖼️Panel/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx)
- [🎞️introductiondemoarcpoint-and-more/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧪️owned-locale-detector-retirement/🎞️introductiondemoarcpoint-and-more/🟦️.tsx)
- [🎛️map-actions/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🎛️map-actions/🟦️.tsx)
- [🛠️map-editing/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🛠️map-editing/🟦️.tsx)
- [🕹️map-controls/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🕹️map-controls/🟦️.tsx)
- [🚦️tile-notice/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🚦️tile-notice/🟦️.tsx)
- [🧾️map-attribution/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧾️map-attribution/🟦️.tsx)
- [🫵️map-input/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🫵️map-input/🟦️.ts)
- [👆️touch-pen/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/👆️touch-pen/🟦️.tsx)
- [🧪️tests/overlay-layout.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/overlay-layout.json)
- [🗺️interaction/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🗺️interaction/🟦️.tsx)
- [📨️worker-messages/📬️archive-event.schema.json](../../../../../../../🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/📬️archive-event.schema.json)
- [📨️worker-messages/📬️archive-coverage.json](../../../../../../../🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/📬️archive-coverage.json)
- [🗃️browser-documents/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🟦️.tsx)
- [📂️files/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/📂️files/🟦️.tsx)
- [📖️stories/🧪️.story.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📖️stories/🧪️.story.tsx)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/🧩️component/🟦️.tsx)
- [🧩️component/bounds.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/🧩️component/bounds.json)
- [🧰️framework/Cargo.lock](../../../../../../../🧰️framework/Cargo.lock)
- [🧊️3d/Cargo.lock](../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock)
- [📦️archive-proof/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/📦️archive-proof/🟦️.ts)
- [🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/📦️archive-proof/🧪️tests/🟦️.test.ts)
- [🧪️tests/ownership.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/📦️archive-proof/🧪️tests/ownership.json)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/🟦️.tsx)
- [🔍️place-finder/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🔍️place-finder/🟦️.tsx)
- [🔎️place-search/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🔎️place-search/🟦️.tsx)
- [🧵️TaskManager/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/🟦️.tsx)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/🧪️tests/🧩️component/🟦️.tsx)
- [🧩️component/bands.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/🧪️tests/🧩️component/bands.json)
- [💬️AgentChatPanel/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💬️AgentChatPanel/🟦️.tsx)
- [🤖️AgentApprovals/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/🟦️.tsx)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💬️AgentChatPanel/🧪️tests/🧩️component/🟦️.tsx)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/🧪️tests/🧩️component/🟦️.tsx)
- [🧩️component/transcript.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💬️AgentChatPanel/🧪️tests/🧩️component/transcript.json)
- [🧩️component/panes.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💬️AgentChatPanel/🧪️tests/🧩️component/panes.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-input-consistency.config.ts](vitest-input-consistency.config.ts)
- [💾️saved-state/🚪️lifecycle.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/🚪️lifecycle.tsx)
- [🚪️program-retirement/🏛️host.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🏛️host.tsx)
- [💾️saved-state/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/🟦️.tsx)
- [💾️saved-state/close-actions.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/close-actions.json)
- [🔁️notice-retry/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🔁️notice-retry/🟦️.tsx)
- [🚪️close-guard/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️close-guard/🟦️.tsx)
- [🟠️close-document/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts)
- [🗣️labels/🟦️.ts](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🗣️labels/🟦️.ts)
- [🧱️repl-aside-frame/suggestions.json](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧪️tests/🧱️repl-aside-frame/suggestions.json)
- [🧱️repl-aside-frame/🟦️.ts](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧪️tests/🧱️repl-aside-frame/🟦️.ts)
- [🔎️window-search/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔎️window-search/🟦️.ts)
- [📺️renderer/🟦️.tsx](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🟦️.tsx)
- [🎛️repl/🟦️.tsx](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🎛️repl/🟦️.tsx)
- [🧾️repl-model/🟦️.tsx](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧾️repl-model/🟦️.tsx)
- [🎒️test-dependencies/🟦️.ts](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🎒️test-dependencies/🟦️.ts)
- [🧰️repl-test-kit/🟦️.tsx](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧪️tests/🧪️repluserfacingsuggestiondetail/🧰️repl-test-kit/🟦️.tsx)
- [🔎️repl-engagement-and-search/🟦️.tsx](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧪️tests/🧪️repluserfacingsuggestiondetail/🔎️repl-engagement-and-search/🟦️.tsx)
- [⚛️react/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🟦️.tsx)
- [📥️source/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/📥️source/🟦️.ts)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/cad-search-types.cjs](cad-search-types.cjs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/close-browser.cjs](close-browser.cjs)
- [🧱️repl-aside-frame/labels.test.tsx](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧪️tests/🧱️repl-aside-frame/labels.test.tsx)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-cad-labels.config.ts](vitest-cad-labels.config.ts)
- [🔍️WindowSearch/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/🟦️.tsx)
- [🧩️component/completion-keys.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/completion-keys.json)
- [🧾️command-palette/🟦️.ts](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🎛️repl/🧾️command-palette/🟦️.ts)
- [🗿️framework-exports/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🗿️framework-exports/🟦️.ts)
- [🤝️engagement-keys/🟦️.ts](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🎛️repl/🤝️engagement-keys/🟦️.ts)
- [🧩️component/key-owners.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/key-owners.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/search-browser.cjs](search-browser.cjs)
- [🧩️component/nested-search.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/nested-search.json)
- [🎛️control-port/container.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/container.tsx)
- [🧱️node-tree/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx)
- [🪪️container-node-ids/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪪️container-node-ids/🟦️.tsx)
- [🪪️container-node-ids/activation.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪪️container-node-ids/activation.json)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx)
- [🎨️paint/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts)
- [🖊️path/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖊️path/🟦️.ts)
- [🖊️path/repaint.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖊️path/repaint.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/path-browser.cjs](path-browser.cjs)
- [🏋️paint-bench/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🏋️paint-bench/🟦️.ts)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/editor-conventions.py](editor-conventions.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/editor-conventions.md](editor-conventions.md)
- [🖥️shell/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🔬️unit/🦀️.rs)
- [🐚️shell/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🐚️shell/🟦️.ts)
- [📣️events-and-errors/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/📣️events-and-errors/🦀️.rs)
- [🧪️semio-tech-framework-os-shell-reduce/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/🟦️.ts)
- Removed 🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/🖊️mode-tool-exclusion-tool-clears-utility.json
- Removed 🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/🧰️mode-tool-exclusion-utility-clears-tool.json
- [🧫️fixtures/🖊️tool-keeps-window-utility.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/🖊️tool-keeps-window-utility.json)
- [🧫️fixtures/🧰️utility-keeps-app-tool.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/🧰️utility-keeps-app-tool.json)
- [🧫️fixtures/✏️set-active-tool.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/✏️set-active-tool.json)
- [🧫️fixtures/🔬️set-active-utility.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/🔬️set-active-utility.json)
- [🧪️semio-tech-framework-os-shell-reduce/registers.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/registers.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-registers.config.ts](vitest-registers.config.ts)
- [🔬️window-view-context/🔣️.json](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🔬️window-view-context/🔣️.json)
- [👁️view-state-and-public-invocation/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts)
- [🔬️window-view-context/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🟦️.ts)
- [🖼️view-model/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs)
- [🔬️window-view-context/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🧪️tests/🔬️unit/🦀️.rs)
- [🖥️app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs)
- [🪟️window/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🦀️.rs)
- [🕹️play-app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs)
- [🧵️retained-commands/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs)
- [✏️editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/window-registers.test.ts](window-registers.test.ts)
- [🧭️vector-reference-and-colour-input-builders/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/🧭️vector-reference-and-colour-input-builders/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/🧪️tests/🔬️unit/🦀️.rs)
- [🖼️frames/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🦀️.rs)
- [📊️table/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📊️table/🦀️.rs)
- [🧫️fixtures/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🟦️.ts)
- [🧭️vector-input/📸️snapshot.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🖥️composite/🧭️vector-input/📸️snapshot.json)
- [🎨️color-input/📸️snapshot.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🖥️composite/🎨️color-input/📸️snapshot.json)
- [🧷️reference-list/📸️snapshot.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🖥️composite/🧷️reference-list/📸️snapshot.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/editor-conventions.cjs](editor-conventions.cjs)
- [🧪️tests/pending.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/🧪️tests/pending.json)
- [🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/🧪️tests/🟦️.test.ts)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/register-contracts.py](register-contracts.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-composite.config.ts](vitest-composite.config.ts)
- [🏷️action-outcome-and-labels/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🏷️action-outcome-and-labels/🦀️.rs)
- [📖️reader-windows-and-panel-fixtures/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️tool-run-part-1/📖️reader-windows-and-panel-fixtures/🦀️.rs)
- [⏯️tool-run/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/⏯️tool-run/🔣️.json)
- [🚀️action-dispatch-and-start/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs)
- [🔌️ref-reads-and-extension/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs)
- [🧪️semio-tech-framework-os-shell-reduce/drafts.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/drafts.json)
- [🧫️fixtures/🪟️set-extra-windows.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/🪟️set-extra-windows.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/responses.json](responses.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/vitest-responses.config.ts](vitest-responses.config.ts)
- [📨️responses/🎨️.css](../../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📨️responses/🎨️.css)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/joined-content.json](joined-content.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/joined-content.test.ts](joined-content.test.ts)
- [📊️Table/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📊️Table/🟦️.tsx)
- [🏘️SpaceBrowser/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏘️SpaceBrowser/🟦️.tsx)
- [🔄️ShellSync/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔄️ShellSync/🟦️.tsx)
- [🧩️row-menu/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📊️Table/🧪️tests/🧩️row-menu/🟦️.tsx)
- [🎛️host/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🎛️host/🟦️.ts)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/media-frame.cjs](media-frame.cjs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/media-frame.json](media-frame.json)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🔬️unit/🦀️.rs)
- [🧫️fixtures/uv-before-fill.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🧫️fixtures/uv-before-fill.json)
- [🪗️retained-section-collapse/disclosure.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🪗️retained-section-collapse/disclosure.json)
- [♿️retained-section-accessibility/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/♿️retained-section-accessibility/🦀️.rs)
- [🎞️media-transport-and-node-from-record/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🎞️media-transport-and-node-from-record/🦀️.rs)
- [🗃️state-shapes/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts)
- [♻️slice-reducers/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/♻️slice-reducers/🟦️.ts)
- [🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts)
- [🧪️semio-tech-framework-os-shell-reduce/expansion.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/expansion.json)
- [🧪️semio-tech-framework-os-shell-reduce/invalid-owners.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/invalid-owners.json)
- [🪞️agent-shell-state/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts)
- [💠️lowpoly/Cargo.lock](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock)
- [🎛️editor-controls/surface-focus.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/surface-focus.json)
- [📐️Canvas2dHost/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx)
- [🖱️input-contract/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract/🟦️.tsx)
- [🌫️marquee-abort/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🌫️marquee-abort/🟦️.ts)
- [🔶️active-utility/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts)
- [⌨️gesture-keys/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts)
- [⌨️editor-input/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts)
- [🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🧪️tests/🟦️.test.ts)
- [🔸️handle-pointer-up/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts)
- [🎛️editor-controls/marquee-pointer.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/marquee-pointer.json)
- [⌨️keyboard-chords/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts)
- [⌨️history-key-route/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️history-key-route/🟦️.ts)
- [🎛️editor-controls/keyboard-document.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/keyboard-document.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/input-document.cjs](input-document.cjs)
- [🎛️editor-controls/document-events.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/document-events.json)
- [🐚️ShellScope/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx)
- [🐚️shell-input/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🟦️.ts)
- [🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🧪️tests/🟦️.test.ts)
- [🧪️tests/🔣️.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🧪️tests/🔣️.json)
- [🚦️input-order/document.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/document.json)
- [🚦️held-controls/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts)
- [🚦️input-order/held-controls.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx)
- [🖱️viewport/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/🟦️.ts)
- [👆️long-press/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/👆️long-press/🟦️.ts)
- [🚦️input-order/touch-owner.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/touch-owner.json)
- [🖌️paint2d/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs)
- [🪣️host-retirement-fill-and-stroke-laws/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🪣️host-retirement-fill-and-stroke-laws/🦀️.rs)
- [🪣️host-retirement-fill-and-stroke-laws/press.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🪣️host-retirement-fill-and-stroke-laws/press.json)
- [🔬️plane-unit/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🔬️plane-unit/🦀️.rs)
- [🖱️selection-focus/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx)
- [🌐️retained-uri/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧳️snapshot-root/🌐️retained-uri/🦀️.rs)
- [🧬️mutation-fixtures-surface/🧫️mounted-refresh.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🧫️mounted-refresh.json)
- [🧬️mutation-fixtures-surface/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🦀️.rs)
- [🎛️artifact-app-trait/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs)
- [✏️artifact-editor-trait/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs)
- [🖊️editor-app/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs)
- [🧪️tests/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs)
- [📥️bank/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎟️work/🧪️tests/📥️bank/🦀️.rs)
- [🧪️tests/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🧪️tests/🦀️.rs)
- [🧪️tests/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🛬️receiving/🧪️tests/🦀️.rs)
- [🎨️texture/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️texture/🦀️.rs)
- [🎚️paint2d-editing/🔣️.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎚️paint2d-editing/🔣️.json)
- [🪢️SharedBorderRow/wrap.test.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/wrap.test.tsx)
- [🪢️SharedBorderRow/wrap-layout.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/wrap-layout.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/wrap-layout.cjs](wrap-layout.cjs)
