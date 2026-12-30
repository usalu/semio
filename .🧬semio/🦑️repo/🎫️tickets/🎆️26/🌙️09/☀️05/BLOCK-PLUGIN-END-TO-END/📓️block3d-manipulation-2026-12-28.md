# Block 3D direct manipulation, view and performance, 2026-12-28

E = `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`
W = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`

No Rust here is verified by a green build yet. The build lane compiled `editor-commands` once (snapshot 20:22) and reported two E0505 errors in `🗃️metadata`, fixed afterwards; editor crates were not reached.

## Built

1. Gumball and surface drag
   - Picked vortices publish `transformMode`, `gumballActive`, `gumballTarget` (their mean) and `gumballConfig` in the selection lane, select utility only.
   - One drag dispatches one `translateSelection` or `rotateSelection` on release (one undo step). New command `rotateSelection` turns positions and directions about the centroid.
   - Vortex records carry `surfaceDropAction: "dropVortex"`. The React host drags such a marker over the mesh (hit point and face normal, live preview, Escape cancels) and dispatches once on release. New command `dropVortex`.
   - Marker preview follows the gumball: markers named by `gumballSelectionIds ?? ids` through `interactionId`, turned about their own centroid.
2. View
   - `f` = `focusSelection` (frames picked vortices; nothing picked returns to the block's pose). Context menu has a focus row.
   - `standardView` top, bottom, front, back, left, right, isometric; keys alt+1 top, alt+2 front, alt+3 right, alt+0 isometric.
   - Fit all and fit selection already existed in the host (Shift+1, Shift+2); Shift+2 now includes picked markers.
3. Performance
   - `Block3dGeometryCache` keys meshes, instances and fit revision on instance, committed content revision, provisional generation, hidden representations, arrangement and spacing. Pointer moves rebuild only camera, selection and markers. The cache holds four window views.
4. Metadata
   - New command `patchMetadata` (representation tags, authors, attributes, compatibility rules, meta description) and an inspector section "Metadata": each row is one line, an emptied line removes the row.
5. Notices (English and German): nothing selected, no vortex kind, unreadable value, unreadable metadata line, download needs the editor window.

## Follow-up work (coordinator list)

- Surface drag index: `W/🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index` (own bounding volume hierarchy; the repo's `three-mesh-bvh` builds in one blocking call, so hover of large meshes still uses it). Built in 5 ms slices; one cast per animation frame; while building the marker follows the pointer on the viewer's plane, with a progress row and cancel. The drag casts the drawn three.js meshes (GLB meshes carry no inline data). `raycastSurfaceHit` uses the index for inline meshes of 100 000 triangles or more once ready.
- Measurement, `🧪️surface-index-timing.ts`, headless Chrome, 500 000 triangles, 3 runs of 600 moves, Apple M4 10 cores, load 18 to 15: per move median below 0.1 ms, p95 0.1 ms, max 0.2 ms; build 229 to 274 ms over 13 to 16 frames, no long task; three.js raycaster 14 ms per ray; worst distance from three.js 1e-14. Timer resolution 0.1 ms. React render and drawing are not included.
- Component test failures: both assertions arrived with commit 9351e548c80 without the code they ask for. `SurfaceControlStack` wrapped the toolbar in an extra element (and switched element type, remounting the canvas when a rig arrived or left); the status rail lacked `data-surface-control`, so the host took focus from its buttons. Both fixed in code.
- World context menu (all 3D worlds): "Fit view" (Shift+1) and "Focus selection" (Shift+2), disabled without a selection. Shown when the app returns at least one row. The Block guest's own focus row was removed.
- alt+1/2/3/0 on macOS: already matched through `event.code` by `chordKeyV1`; fixture test added.
- Marquee: markers that declare an `interactionId` (Block 3D vortices, Block 5D grips) are taken through `interactionSelect`, Shift adds; when none is covered, instances as before. Puzzle markers declare none. One-finger touch still orbits. No Rust change.

## Verified

- Block oracle tests (bun): 43 pass.
- World3dHost bun tests (sliced index, surface drag, view fit, marquee abort and frame, raycast, chords): 33 pass.
- World3dHost component suite (vitest): 46 pass, including the menu rows for 3D and 5D selections, the three marquee cases and the mounted surface drag (press, move, Escape, release over a mesh with no inline data; the DOM stands in for the instance layer's three.js groups).
- Modelling suite (vitest): 48 pass.
- Host locales: camera rig, rest pose, canvas faults, navigation hint and modelling strings read the locale's language (`de-CH` German) and both English and German otherwise. Two existing assertions that expected English with no locale now expect both texts (`🧪️tests/📏️modelling/🟦️.tsx`).

## Written, not run

- `E/🎮️commands/🧪️tests/🦀️.rs` (rotate, drop, camera, metadata)
- world window tests: handles, drop flag, highlighting, geometry build count with 64 large representations
- `E/🧪️tests/🧭️manipulation/🦀️.rs` (context menu, palette hiding, inspector selection rows, camera fallback)

## Unverified or missing

- No browser check of the assembled World: gumball, surface drag, marquee, menu rows, keys, notices.
- The host type check is the build lane's; its 20:30 log predates the index, menu and marquee changes.
- The wgpu shell has no surface drag, marker preview, menu rows or marker marquee.
- The scene lanes still copy the mesh data URL strings on each render.
- A direct command dispatch without a view still answers some export refusals with a code.

## Shared scratchpad

Another agent overwrote a helper script of the same name. The one affected run failed on its first file without changing anything; the edit was redone.

## Surface brush in the browser (2026-12-29)

The React `World3dHost` never sent `worldSurfaceHover`, `worldSurfaceLeave` or `worldSurfacePlace`; only the wgpu world did. Added `World3dHost/🖌️surface-brush` (TypeScript only). Mounted law with a drawn surface and no inline mesh data: hover, leave, click placement, drag, click on empty space, pointer-out.

## Marker colours and the kind colour control

- Markers were white because the guest sends `hsl(h s% l%)` and three.js reads only the comma form. Fixed in the host (`🌪️vortex-markers/🎨️marker-look`). Selected markers are 1.6 times, hovered 1.3 times as large.
- The inspector's "Kind colour" is a colour control (Rust, guest B; dependency `semio-ui-contract-colour`).

## Guest shadow stack on candidate A (limit 4 MiB of 8)

Method: the served shard worker paints the unused stack before each step and reads the lowest overwritten address after it (`🧪️guest-stack-peak.ts`), 1 browser, 1 page.

| Step | Peak |
|---|---|
| boot | 2.03 MiB |
| switch example | 1.93 MiB |
| switch back | 1.92 MiB |
| surface brush hover 10 s | not measured: A shows no preview, the guest is not reached |
| add connection point | 1.91 MiB |
| move by gizmo | 1.91 MiB |
| rename | 1.91 MiB |
| undo | 1.91 MiB |
| redo | 1.91 MiB |
| import 19 MiB OBJ mesh | 1.93 MiB |
| export document | 1.91 MiB |

## World and canvas gaps between the wgpu and React hosts, for the three block editors

Compared: actions, scene fields, marker, instance, selection and interaction fields, canvas layer and meta keys, pointer rules. By code reading; no wgpu run.

### In the wgpu host but not in React (web users)

| Gap | Effect | State |
|---|---|---|
| Surface brush hover, leave, place (3D) | the brush did nothing | fixed |
| While brushing, wgpu publishes no part hover; React still does | one extra hover publication when the pointer crosses to another part; the part highlights under the brush | left as it is |
| `brush_preview_json` scene field not read by React | none: the block editors show the preview as a marker | no action |

Canvas2d (2D and 5D boards): nothing found.

### In React but not in the wgpu host (desktop wgpu users; Rust, not fixed)

| Gap | Effect |
|---|---|
| Canvas meta `pickDrag`, `localDrag`, `localSelect`, `nudge` | 2D and 5D boards: handles and grips cannot be dragged or nudged on the board, no rectangle selection |
| `emptyState`, `keepsView`, `rightDragPans`, `leftDragPans`, `textFraming` | no start button on an empty board, the board view is not kept, pan buttons and label framing differ |
| Marker surface drag and its preview (3D) | connection points move only by gizmo |
| "Fit view" and "Focus selection" context menu rows, marquee over markers (3D, 5D) | keys still work for fit and focus; a marquee takes no connection points |

The canvas rows rest on a search finding none of these keys in any Rust canvas renderer.

## Brush did nothing on candidate B, and the real-browser proof

In the page the canvas has `pointer-events: none`, so the target is react-three-fiber's wrapper `div`. The brush accepted only the pane or a canvas. It now accepts the pane, the renderer canvas or an element containing it. The mounted law has that nesting and a control laid over it; it fails with the old check (49/50) and passes now (50/50). No other new gesture filters by target this way.

`🧪️surface-brush-browser.ts` (headless Chrome, real pointer) on guest B with a shell built from F: preview, leave, reason on empty space, one `b-l` point placed (11 to 12), preview gone under Select, no page error.

Stack peaks on that build: boot 2.03 MiB, surface brush hover 10 s 1.91 MiB, every other step 1.91 to 1.93 MiB, all under 4 MiB.

## The 3D view jumped on the first edit

Seen with `🧪️camera-steady-browser.ts` on guest B: the first edit (a placement) moved the camera, because the guest's camera text went from the example's authored pose to the default `[4,-4,3]`, which the host takes for an outside camera command and refits. Cause: the hosts send `setCamera` as `{ windowId, camera: { position, target, zoom } }`, but the Block 3D bridge read the three fields from the top level and stored a zero camera. It also discarded a camera the person had orbited and lost the kept view. 5D reads the pose correctly: its camera only reports `up` differently after a click.

Fix (Rust, needs a guest rebuild): the bridge reads `camera`. Shared fixture `🎥️set-camera-wire.json`, read by the Rust unit test `command_from_action_reads_the_camera_pose_the_hosts_send` (not yet run) and by a bun test of the web host's arguments (passes). Browser proof is to be done on the next guest.

Still open: the 3D fit revision hashes the object kind and the representations, so adding, removing or importing a representation reframes the view while the camera is untouched.

## Framing rule for guest C (3D and 5D)

The fit revision now hashes the kind, the authored camera and whether any mesh is there. It no longer hashes the representation list (3D, 5D) or the part's rotation and scale (5D). The host frames again after a view was emptied (`worldAutoFitAfterEmptyingV1`, law `🫙️emptied-view`, passes). Two existing assertions expected a reframe after retargeting a mesh (3D) and rescaling the part (5D); the requirement changed, so both now expect the same fit lane.

A camera the person has moved stays when the block is emptied and filled again.

Every `setCamera` reader of the three editors was compared with the hosts: only Block 3D read the wrong form. 2D and 5D read `camera`; the viewers declare no camera command.

Not run: the Rust tests (bridge wire, configuration write and read, fit revision 3D and 5D) and `🧪️camera-steady-browser.ts` on guest C, including its zoom-and-reload step.

## Context menu on connection points (site D)

A right-click on a vortex opened the object menu, because `world3dContextPickV1` picked only geometry. It now takes the marker under the pointer first, by the marker's press target, as a left click does; long press raises the same event; the menu key uses the selection. For scenes whose markers are selectable items, a hovered marker no longer starts the suggestions gesture, and a right-click on empty space clears the selection before the menu. Law: `🖱️item-context-menu.json` in the mounted component test (failed on the old code, now 60/60; `🖱️context-pick` 7/7). TypeScript only; not checked in a browser.

2D board, by reading: the hit test includes handle layers and keeps a selection of several. A right-click on empty space keeps the selection there, so the selection's menu opens instead of the empty-space menu. Not changed.

Rule for empty space (2026-12-29): a pointer menu on empty space clears the selection and shows the empty-space menu, wherever the scene offers selection (an interaction domain, not read-only) and has a context menu; the menu key is unchanged. A hovered reference image is not empty space. A sub-element (component) selection and a running gesture are kept. One pick law that expected the selection to stay was changed with the rule. Mounted file 63/63, `🖱️context-pick` 8/8.

## Three context menu faults found on site E (2026-12-29)

| Fault | Cause | Fix |
|---|---|---|
| Right click on another of several selected markers selected the part | the part's own `onPointerDown` picks on any button, and a marker ignores a secondary button without stopping the event | `world3dPressIsForPartV1`: a part takes neither a secondary button nor a press whose ray meets a marker |
| Lifting the finger after a long press ran the first row (all canvas menus) | the release raises `mousedown`, `mouseup`, `click` on the row under the finger; the shell's held input replays that click | the shared `ContextMenuController` takes a click only when its press began on the open menu (keyboard clicks as before); a menu asked for by touch opens 24 px beside the finger |
| Found while proving B: after one long press no further one opened | the pane's held input swallowed a release, so the long press kept counting that finger | the release is also heard at the window |
| Shift+F10 after hovering dispatched `openVortexSuggestions` | the marker was looked up by `fullId`, the guest's hover names the interaction id | a scene with selectable markers never starts the gesture; leaving the pane forgets the hover |

Checks: mounted World file 72/72 (`menu event order` cases fail on the old behaviour), `🤚️swallowed-release` (failed before), context-pick 8/8, canvas touch 33/33, ContextMenu 38/39 (`viewport.test.ts` cannot start: no Playwright Chromium). Real Chrome on a build from F (`🧪️context-menu-browser.ts`): A in 3D and 5D, B on markers and empty space in 3D, 5D and on the 5D board, C in 3D.

Not covered: on macOS a ctrl click on a marker still toggles it on press before the menu opens. After a touch long press the Escape key does not close the menu (a tap outside does).

## Ctrl click on macOS and Escape after a long press

- One rule in the UI keybinding module: on Apple platforms Ctrl with the primary button counts as the secondary button (`pointerPressButtonV1`), and only ⌘ toggles (`selectionToggleModifierV1`). Used by the 3D marker, part, pane and empty-click handlers, the 2D canvas session, the board and node graph presses, and the marquee and click merge functions.
- Tree rows and the block list act on `click`, which macOS does not raise for a ctrl press; not changed.
- Escape after a long press: the release's compatibility `mousedown` took the focus out of the menu; the open menu now cancels a `mousedown` that has no pointer press of its own.
- Laws (failed on the old code for macOS, passed for Windows): `🖱️context-press.json` in the mounted World file (77/77) and `Canvas2dHost/🧪️tests/🖱️context-press`. Canvas 399/399, board 89/89, node graph 50/50, context-pick 8/8. Not checked in a browser.

## Native 3D failures on the release Rust state (2026-12-29)

| Test | Verdict | Reason |
|---|---|---|
| long rename and large mesh URL | test | it sent a 500 kB mesh URL as `patchRepresentation`; the shell has no such path (read-only row), a large mesh arrives by `importMesh`, which has its own ceiling. A value over 64 KiB is refused with the framework's `plugin.command-wire-exceeds-maximum` notice (en, de) |
| every saved document reopens | test | it sent `importMesh` as a typed command (64 KiB ceiling) instead of the action |
| history edits census | product (from source, not run) | `payload_value()` keeps `"index": null` of an appended row, the leaf schema types `index` as integer, so no other field of that step can be drafted. Seen as `add-compatibility-rule.bidirectional` in 2D, 3D and 5D |
| modes: preview tiny grants | test | the law granted depth 1; preparation requires depth 2 |

Test corrections are in F and live, not compiled.

## History drafts of appended steps (2026-12-29)

The guest builds the draft (`draft_time_travel_input` keeps the payload; the shell sends only path and value), so the web part cannot omit the `null`. Fix: `mutation_input_instance` leaves out every optional `null` member at any depth before validation; the draft itself is unchanged. In live (Rust and its TypeScript twin, fixture `🫥️absent-members.json`); for F as `🩹️history-appended-step-drafts.patch` (applies cleanly, not applied). TypeScript law passes 100/100; the Rust law is not compiled.

Affected are exactly the steps that carry `index: null` (every appended row):

- 3D: add compatibility rule, create vortex, create vortex kind, add author, add representation tag, add attribute, add representation attribute, create representation
- 5D: add compatibility rule, create grip kind, create grip, add author, add representation tag, add attribute, add representation attribute, create representation
- 2D: add compatibility rule, create handle kind, create handle, add author, add attribute

The clearable `new_*` fields accept `null` and are not affected. In such a step only "Position" (the index itself) can be changed. The person is told: the refused input row turns red with the validator's reason (technical English, not translated) and the refusal carries `timeTravel.invalid-input`.

## History refusals in words (for guest G)

`🩹️history-refusal-words.patch` (in live; for F not applied, dry run clean): a refused history-edit input, and a step whose schema describes no inputs, read as a plain English or German sentence instead of the validator's text. The editor keeps the technical reason for diagnostics and records one of `value`, `item`, `rule`, `result`, `unavailable`; the panel words it (`time_travel_refusal_text`, fixture `🚫️history-input-refusals.json`). Not compiled. A range refusal does not name the limit.

Guest G order: `🩹️history-appended-step-drafts.patch`, then this one; they touch different files.
