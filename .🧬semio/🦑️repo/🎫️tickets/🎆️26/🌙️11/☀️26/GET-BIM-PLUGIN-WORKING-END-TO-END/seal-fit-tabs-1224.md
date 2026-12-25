# 3D auto-fit and anchored panel tab strip (24 December)

Applied to `site-1223e/src`, the live repository and `ccx`. TypeScript only; no build, no typecheck, no git change. Patch of the `site-1223e` changes: `seal-fit-tabs-1224.patch`.

## A. 3D camera fitted on a partial mesh roster

Cause confirmed: `WorldAutoFit` measured the mounted scene group once per fit key, and the key leaves out the mesh roster. Field names are `instance.meshId ?? instance.id` and `mesh.id`. A delivered mesh is not always mounted in the same frame (more than 512 meshes are built in slices; GLB records load later), so the extent is now read from delivered data and recorded GLB corners (`⏳️fit-arrival`), not from what is mounted.

- Every shape here: one fit per fit key.
- Still waiting after 1500 ms (large document, or a mesh that never arrives): fit to what is there, then once more on completion, only if the user has not moved the camera.
- A moved or kept camera is never taken. In BIM a kept camera also turns the fit off (`framed`).
- Live and ccx: the arrow and `+`/`-` camera keys now count as moving the camera (1223e has no such keys).

Limit: the instance list itself is taken as complete; nothing says whether more instances are still coming.

## B. Tab strip wider than its panel

Cause: `shrink-0` from the shared frame class. In `site-1223e` the source simply had no `max-w-full`; `cn` does not drop it (live and ccx have it).

The open floating panel now passes `wrap`: the strip is at most as wide as the panel, wraps onto further rows on an opaque ground (`ui-surface`), has no hidden scrolling, and a dragged tab drops on the row under the pointer. Strips in the navbar and footer and the folded panel are unchanged.

Layout check in installed Chrome with the compiled stylesheet, static markup, 300 px panel, 1600 and 1280 wide: English 1 row, German 2 rows, 6/6 tabs inside the panel and hit-testable. The measured top clearance, which the running app computes, was set by hand. Not tried in the running app.

Observed, not changed: with a body of no height and no clearance the window frame clips the second row (`WindowChrome` caps overlay the body unless `capReservesHeight`, which `Panel` does not pass).

## Laws

- `World3dHost/🧪️tests/⏳️fit-arrival` with `🧫️fixtures/⏳️fit-arrival.json`, 8 laws, Three `Box3` as oracle.
- `PanelTabBar/wrap.test.tsx` with `wrap.cases.json`, 9 laws.

## Suites, before and after

Run with vitest one file or module at a time. `site-1223e` and `ccx` resolve bare `@semio-tech/*` imports into the live repository, which explains many of their failures.

| Tree | New laws | Existing suites |
|---|---|---|
| site-1223e | 17/17 | World3d engine failures identical before and after; `🧩️component/🟦️.tsx` 19 failed both times (the first baseline run hit the 150 s limit, so it was repeated). Panel, tab bar, class name: 66/66 before, 75/75 after. Wider UI set: the same 20 failures before and after |
| live | pass | World3d engine: 3 failures, all in `section-and-edges.test.ts` (`world3dSegmentPoints`, `world3dFaceHandles` are not exported in the live `instance-node`; not touched here). UI: 75/75; wider set: the same 17 failures as the unchanged ccx |
| ccx | pass | `🧩️component/🟦️.tsx`: the same 20 failures before and after. Panel, tab bar, class name: 75/75 |

The live engine vitest config was edited by another worker during the run and no longer includes the lighting, surface-look and merged-chunks suites; they were run in ccx instead. One lighting law (Chromium WebGPU) and one render-quality law (`drives the canvas of a scene without a sun`) fail there; the render-quality one also failed before the change.

## Failing laws in site-1223e (all failed before the change)

World3d engine:

- a selection of {"engagementCycle":true} under wall shows the bar after a touch: true
- a selection of {"engagementGesture":true} under wall shows the bar after a touch: true
- a selection of {"ids":["a"]} under select shows the bar after a touch: true
- a selection of {"ids":["a"]} under wall shows the bar after a touch: false
- a selection of {} under select shows the bar after a touch: false
- a selection of {} under wall shows the bar after a touch: false
- exact analytic component interaction targets > clears the local preview and serializes a live abort after its in-flight stream
- exact analytic component interaction targets > dispatches current analytic component hits and clears malformed or stale source targets through mounted handlers
- exact analytic component interaction targets > keeps a hover-only gumball mounted through pointer leave until release
- exact analytic component interaction targets > paints object-mode points with and without topology labels
- exact analytic component interaction targets > paints primary point and wire objects with the existing selection and hover palette
- exact analytic component interaction targets > pins live component gumball across a guest mesh and source refresh
- exact analytic component interaction targets > pins live component gumball targets and waits for guest completion before the next stream
- exact analytic component interaction targets > projects exact analytic component selections across instances
- exact analytic component interaction targets > selects a curve-only wire through the same mounted line the hover answers
- paints all coincident authored lines on local viewport pointer moves
- paints and clears the full scene hover group without replacing shared geometry
- world compute explicit locale > mounts localized progress and dispatches the current cancellation button
- world compute explicit locale > requires an explicit supported language without choosing a default
- world context menus hide old actions while a newer selection request is pending
- {"key":"ContextMenu"} asks for the context menu of the selection
- {"key":"F10","shiftKey":true} asks for the context menu of the selection
- 🎬️ world 3d host tool run trace mount > keeps passive scenes navigable without publishing hover or selection
- 🎬️ world 3d host tool run trace mount > keeps the camera local and syncs only to declared poses for 's.norm-eurocode.en1990@1/*#editor'
- 🎬️ world 3d host tool run trace mount > keeps the camera local and syncs only to declared poses for 'viewport-with-pose-action'
- 🎬️ world 3d host tool run trace mount > mounts one instanced mesh per (mesh, verdict) from the scene's toolRunTrace lane and publishes its counters
- 🎬️ world 3d host tool run trace mount > prints one gated accepted-frame receipt and only repeats when the live camera changes
- 🖱️ world 3d host gestures on a domain-bound scene > clears catalogue placement on 'cancel' without a stray placement
- 🖱️ world 3d host gestures on a domain-bound scene > clears catalogue placement on 'release' without a stray placement
- 🖱️ world 3d host gestures on a domain-bound scene > clears the domain selection when a click hits no instance
- 🖱️ world 3d host gestures on a domain-bound scene > coalesces the unbound vortex hover to the latest marker until the guest settles
- 🖱️ world 3d host gestures on a domain-bound scene > debounces a completed orbit gesture into exactly one setCamera carrying the final pose
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionHover with the resolved target on instance-hover
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionHover with the resolved target on instance-hover-override
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionSelect for the topology target on instance-pick-additive
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionSelect for the topology target on instance-pick-invertive
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionSelect for the topology target on instance-pick-replaces
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionSelect for the topology target on instance-pick-subtractive
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionSelect for the topology target on instance-pick-subtractive-on-command
- 🖱️ world 3d host gestures on a domain-bound scene > dispatches interactionSelect for the topology target on second-instance-of-one-topology-id-pick
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a relative relocate preview through pointermove and 'blur'
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a relative relocate preview through pointermove and 'cancel'
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a relative relocate preview through pointermove and 'escape'
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a relative relocate preview through pointermove and 'pinch'
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a relative relocate preview through pointermove and 'release'
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a relative relocate preview through pointermove and 'unmount'
- 🖱️ world 3d host gestures on a domain-bound scene > keeps a spawned viewport when the primary owner retires and drops the retired owner's boot seed
- 🖱️ world 3d host gestures on a domain-bound scene > keeps native catalogue placement separate from pointer release and clears a departing ghost
- 🖱️ world 3d host gestures on a domain-bound scene > keeps secondary context gestures out of primary marquee selection
- 🖱️ world 3d host gestures on a domain-bound scene > names its own window instance on every pane of one document surface
- 🖱️ world 3d host gestures on a domain-bound scene > preserves the authored 'Perspective' title while applying its initial projection
- 🖱️ world 3d host gestures on a domain-bound scene > preserves the authored 'Top' title while applying its initial projection
- 🖱️ world 3d host gestures on a domain-bound scene > publishes the mounted orbit camera through the canonical document view and clears it on owner retirement
- 🖱️ world 3d host gestures on a domain-bound scene > renders exactly one pickable mesh per scene instance
- 🖱️ world 3d host gestures on a domain-bound scene > replaces the selection with the deduplicated topology targets on a marquee release
- 🖱️ world 3d host gestures on a domain-bound scene > resolves every declared modifier chord to its schema merge word and never to range
- 🖱️ world 3d host gestures on a domain-bound scene > retains a projection transition through snap start until its final camera is accepted
- 🖱️ world 3d host gestures on a domain-bound scene > retains the FEM element target when the canvas misses its hovered instance
- 🖱️ world 3d host gestures on a domain-bound scene > retains the FEM load glyph target when the canvas misses its hovered instance
- 🖱️ world 3d host gestures on a domain-bound scene > retains the FEM node target when the canvas misses its hovered instance
- 🖱️ world 3d host gestures on a domain-bound scene > retains the arbitrary generic target target when the canvas misses its hovered instance
- 🖱️ world 3d host gestures on a domain-bound scene > retains the puzzle object target when the canvas misses its hovered instance
- 🖱️ world 3d host gestures on a domain-bound scene > retains the selected projection and camera across a live window remount, then retires them with the window
- 🤏️ world 3d host multi-touch > a second contact abandons the in-flight marquee instead of growing it under the pinch
- 🤏️ world 3d host multi-touch > a single contact still starts the marquee lane
- 🤏️ world 3d host multi-touch > declares touch-action: none so the browser cannot steal the second contact for a page scroll
- 🤏️ world 3d host multi-touch > lifting the second finger ends the pinch without replaying it as a selection click
- 🧭️ the host mounts the modelling lanes > announces the section state and mounts the cap plane only when capped
- 🧭️ the host mounts the modelling lanes > constrains the published selection to the 'edge' filter
- 🧭️ the host mounts the modelling lanes > constrains the published selection to the 'face' filter
- 🧭️ the host mounts the modelling lanes > constrains the published selection to the 'shape' filter
- 🧭️ the host mounts the modelling lanes > constrains the published selection to the 'vertex' filter
- 🧭️ the host mounts the modelling lanes > projects the layer on a played frame and only again when the camera moves
- 🧭️ the host mounts the modelling lanes > says so, instead of painting a wrong heatmap, when the field does not fit the mesh
- 🧭️ the host mounts the modelling lanes > shows the legend, announces the heatmap and renders the annotation region
- 🧲️ world 3d host marquee per frame > cancels the pending frame without committing when the pointer is cancelled
- 🧲️ world 3d host marquee per frame > commits an empty marquee selection on release before its preview frame
- 🧲️ world 3d host marquee per frame > schedules at most one animation frame for any number of pointer moves of a frame, and no frame without a press

UI:

- Layout canvas beneath the bands > contains the entire 'mobile' touch control inside each chrome band
- Layout canvas beneath the bands > contains the entire 'tablet' touch control inside each chrome band
- Layout canvas beneath the bands > runs the canvas from the top to the bottom client edge under the glass bands: 'desktop short page'
- Layout canvas beneath the bands > runs the canvas from the top to the bottom client edge under the glass bands: 'mobile short page'
- Layout docked windows between the bands > keeps every chip of 1 docked window(s) outside both bands and hit-testable
- Layout docked windows between the bands > keeps every chip of 2 docked window(s) outside both bands and hit-testable
- Layout scroll canvas > keeps tinted bars in reach as the canvas scrolls underneath them
- Shared native panel overlay contract > keeps the window canvas full width under every open panel
- Shell components > Panel stack clips its payload and the cap row reserves its own height, for tabBarHost="chrome" and a hosted-in-panel stack alike
- Shell components > chromeHostedOpenPanelPositionStyle aligns top and bottom caps with their respective chrome bands and leaves side-middle canvas insets alone
- control chrome > panel chip-cap paints glass above a transparent payload without unused controls
- icon hover animations > gives every vendored icon id and non-catalog kind a hover keyframes block and animation assignment
- tree helpers > GhostProvider dims navbar/footer PanelChromeTabBar toggles and open panels including borders on interaction
- tree helpers > GhostProvider dims open and folded pane toggles, borders, chrome, and body on interaction
- tree helpers > GhostProvider ends an automatic canvas drag session whose pointer release was missed (released-outside)
- tree helpers > GhostProvider ends an automatic canvas drag session whose pointer release was missed (window-blur)
- tree helpers > gives tree property sliders enough width for the track, not just the thumb
- tree helpers > renders Stepper with undefined value inside a Label property row with muted opacity and full opacity when value is defined
- tree helpers > renders empty Input inside a Label property row with muted opacity and full opacity when value is present
- tree helpers > renders empty Textarea inside a Label property row with muted opacity and full opacity when value is present

## Failing laws in live

- the three of `section-and-edges.test.ts` (`takes two ends per segment`, `lets the event pass a face that takes nothing`, `refuses an edge hidden behind a surface and takes one on it`)
- Layout canvas beneath the bands > contains the entire 'mobile' touch control inside each chrome band
- Layout canvas beneath the bands > contains the entire 'tablet' touch control inside each chrome band
- Layout canvas beneath the bands > runs the canvas from the top to the bottom client edge under the glass bands: 'desktop short page'
- Layout canvas beneath the bands > runs the canvas from the top to the bottom client edge under the glass bands: 'mobile short page'
- Layout docked windows between the bands > keeps every chip of 1 docked window(s) outside both bands and hit-testable
- Layout docked windows between the bands > keeps every chip of 2 docked window(s) outside both bands and hit-testable
- Layout scroll canvas > keeps tinted bars in reach as the canvas scrolls underneath them
- Shared native panel overlay contract > keeps the window canvas full width under every open panel
- Shell components > Panel marks the active tab with hover fill and emphasized icon above the emphasized frame
- Shell components > Panel stack clips its payload and the cap row reserves its own height, for tabBarHost="chrome" and a hosted-in-panel stack alike
- control chrome > panel chip-cap paints glass above a transparent payload without unused controls
- icon hover animations > gives every vendored icon id and non-catalog kind a hover keyframes block and animation assignment
- tree helpers > GhostProvider dims navbar/footer PanelChromeTabBar toggles and open panels including borders on interaction
- tree helpers > GhostProvider dims open and folded pane toggles, borders, chrome, and body on interaction
- tree helpers > GhostProvider ends an automatic canvas drag session whose pointer release was missed (released-outside)
- tree helpers > GhostProvider ends an automatic canvas drag session whose pointer release was missed (window-blur)
- tree helpers > gives tree property sliders enough width for the track, not just the thumb

## Second round: close-up on a first visit (built site, 4 of 4)

Cause, by reading the code (not observed in a browser):

1. The BIM world window publishes a camera with a projection, `fit_json` with `boundsMin`/`boundsMax` (the 1223e component too; the first note was wrong there), and pages of instances and meshes. The fit is inline, so it can apply before any instance is there.
2. A camera with a projection made the host mount `WorldProjectionContentFrame` as well. It frames `contentBounds`, which is built from instance **placements** only, not mesh extents.
3. On a first visit the empty document has nothing to frame; the example then arrives, the fit applies on the published bounds, and the first instances to arrive let the content frame replace the camera with a box around their placements: the wall corner. It takes the viewport (`viewportOwned`), and the fit key is already applied, so nothing refits. A reload delivers both at once (the fit runs last); drawing changes the bounds, so it refits.

The first round's "all shapes arrived" rule was not reached on this path: published bounds count as the whole.

Fix (`paint-and-projection`, `World3dHost`): while the scene's fit lane is enabled it alone frames the scene's camera, zoom included (parallel projections too); the content frame stays for a projection the window itself asked for. A camera the user moved is kept as before.

Law: `⏳️fit-arrival`, `firstVisit` in the fixture (empty document, example replaces it, shapes in three portions; perspective and parallel, with and without published bounds; untouched: all eight corners visible, checked with Three; moved: camera stays). It runs the real `useWorldPaintAndProjection` hook; the frame and fit steps are replayed in commit order, not mounted in a canvas. Before the fix 3 laws failed (1 or 0 corners visible); after it 16/16 in all three trees.

Suites in site-1223e / live: camera-and-paint 40/40, camera-framing 5/5, projection-pane 1/1; `🧩️component/🟦️.tsx` 19 failed (as before) / 26 passed; world3d-interaction 36 failed (as before) / 38 passed.

Patch: `seal-fit-first-visit-1224.patch`.
