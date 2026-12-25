# 🟦️ TypeScript run, type check and fixes (2026-12-24, 05:15–05:40)

No Rust was compiled or run. Vitest and bun ran one worker at a time. `tsc` ran under a 1450 MB heap cap. Free memory stayed above 50 %. The spatial-session wasm bindings are the ones in the tree; they were not rebuilt.

## Suites (run)

| Suite | Start | End |
|---|---|---|
| CAD editor vitest (`✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config`, 11 files) | 1469 pass, 4 fail, 12 skipped | **1475 pass, 0 fail**, 12 skipped |
| Extension vitest (structure, building, spatial shape, energy) | | 2, 1, 2, 1 pass |
| SQLite projection (bun) | 66 pass, 2 fail | **68 pass** |
| CAD contract oracles (document, view commands, window config, window transient) | 3 pass, 1 fail | **4 pass** |
| Time-travel contract | 8 pass, 1 fail | **9 pass** |
| Geometry ownership | fail | **1 pass** |
| io formats 8, schema references 3, member authority 1+1, demo 1+1, owned target 1, io spatial 3, schema probe 1, activation 1, playground registration 3, construction 13, registry 3, linked editing 12, oriented box 6, footprint helpers 7, vitest routing 3 | | all pass |
| Engagement keys (ui) | | 66 pass |
| Renderer, react config: all `*world*` suites, `surface-document`, everything under `World3dHost/**/🧪️tests` (67 files) | 495 pass, 1 fail, 11 files not loadable | the failure fixed (17 pass alone); gesture oracles 3, keyboard 1, marquee activation 6, byte-file source 2 pass under bun; the other files hold no tests of their own |
| ui: `🎬️scene/🧪️tests`, `Window`, `WindowSearch`, `WindowChrome` (15 files) | 208 pass, 3 fail, 2 files need bun | world3d modelling 11 pass, text splice 71 pass and icon lanes 1 pass under bun; 2 failures open (below) |

The layering suite run directly with bun gives 3 pass, 2 fail for lack of the spatial-session handoff variable; it passes inside the editor vitest run.

## Type check (run)

- The 57 files changed since 04:20 in one program ran out of memory. They were checked in groups with `typecheck-groups.py` (same folder as the ticket scripts, root `tsconfig.json`, `skipLibCheck`).
- **No error in any CAD file, in `World3dHost/📏️modelling` or in the ui files changed today.** CAD schema and io/viewer groups: 0 errors. ui group: 0 errors after the fix below.
- Groups that pull in other areas still report errors in files not changed today: `🕸️NodeGraph/**`, `🎠️kernel/{🎮️playground-boot,🚪️io-router}`, `erasableSyntaxOnly` violations in `ui/🎬️scene/📐️math/🧊️brep` and `ui/…/🔌️host-ports/**`, and the unresolved module `@semio-tech/s-spatial-kernel-semio-session` (generated bindings).

## Defects fixed

1. **TS engine, unbuilt commits.** 29 commit actions of shipped tools had no TypeScript implementation; an action without one could fall through to an empty commit. One table `UNBUILT_ACTIONS` (`🎬️actions/🏃️action-execution`) refuses each explicitly in English and German (it replaces the two single sweep2/network rows).
2. **TS engine, linear array.** `transform.copy` and the other transforms dropped targets given as plain ids (which the shared commit vocabulary prescribes), so the linear array committed nothing. Ids are now resolved against the model.
3. **Assets.** 16 actions listed by new typologies had no action asset. Added under `📐️spatial.shape/🎬️actions/` with English and German labels. That Rust does not read this folder is from a search, not a build.
4. **TS laws.** New: every shipped interaction's commit is built or refused. e2e covers every built interaction (linear array case added). A figures row expecting `committed` for an unbuilt commit now expects `interaction.commitRefused`.
5. **SQLite/schema fixture** lacked the fields `annotations`, `constructionPlanes`, `layers` and 13 mutations that GraphQL and protobuf already declare. Document oracle counts updated to 170 snapshots, 56 diffs.
6. **Stale tests:** wall mode key `1` → `p` (digit keys were removed on purpose); geometry-ownership fixture paths; `surface-document` needs the node environment; world3d modelling picked its annotation case by position (another agent had just prepended cases), now by name; `🧲️world-handle-drag` was in no runner's include list and is now.
7. **Deleted** `⚙️engine/🏗️construction/🧪️tests/🔬️unit/🏘️aec-building-oracle/🟦️.test.ts`: it drove kernel commands `…From2PointsAndHeight` that exist nowhere any more (all cases returned `null`). The interaction-richness placement laws check all 24 placements against the same fixture with three.js.
8. **ui i18n types** lacked keys the dictionaries ship (`restartPlugin`, `previousEntries`, `nextEntries`, `entriesOf`, `allConnections`, six `payload*`); the unused `restartApp` is gone.

## Agreement with Rust (read)

Window config and window transient: every field of the Rust records appears in the TypeScript parsers or schema. App manifests and the other scene records were not compared by hand.

## Open

- Linear array asset (`🚃️arrayLinear.json`): the guard `to_ok` reads the snap of the previous event, so a second pick without a pointer move before it (touch tap) is refused. The e2e case sends a move first. Not checked against the Rust runtime, and other assets with `scene.snap` may share it.
- `ui/🧱️elements/🗂️WindowChrome/shared-border.test.tsx` "keeps the overlay of a table row behind cells added later": order is `overlay` first. Changed today by the chrome work, not CAD.
- `ui/🎬️scene/…/🚚️canvas2d-scene-lanes/raster-roundtrip.test.ts`: the test expects literal `asset`/`source`, the fixture holds real values. Paint area.
- One text-splice law fails under vitest and passes under bun.
- The TypeScript engine builds none of the new modelling, annotation, plane or array tools; it now says so.
- Not run: step-session browser law, production bundle, storybook renderer, the two package-command files, spatial-kernel session suites, the full ui and renderer suites. The 2026-12-21 "managed-browser helpers" suite was not located.

## Scripts added in the ticket

`cad-vitest-files.config.ts` (named files over any base config), `bun-tests.sh`, `bun-cad-contracts.test.ts`, `typecheck-groups.py` with `typecheck-changed.tsconfig.json`.

## Browser host pass on `http://127.0.0.1:6020` (own tab, 06:00–06:40)

The page reloaded often while other agents saved; each observation below is from a reload after the change. No Rust was built by me.

### Scene blanking (cause in Rust)

Measured: the Shape window's `World3dHost` is removed and created again during a tool (2–4 times in 60–90 pointer moves; WebGL context lost, window blank). Cause: `✏️editor/⏳️operation-progress` wrapped the surface in a `<body>.with-progress` column only while an operation ran. Sent to `a70d0b0d47b241d94`, who made the column permanent (not compiled by them or me). **At 06:35 the guest served on :6020 still remounted the surface (6 removals in 60 moves)**, so the fix needs the next guest build and a re-measurement. Nothing in the React host was changed for it.

### Frame times

| | Method | median | p95 | max | long tasks |
|---|---|---|---|---|---|
| before | pointer move + 2 animation frames, 90 and 60 moves | 33.1 / 33.2 ms (two 60 Hz frames) | 46.2 / 52.8 ms | 57 / 73 ms | 0 |
| after | synchronous dispatch time, 90 moves (the pane was hidden, animation frames throttled) | 0.3 ms | 2.3 ms | 18.3 ms | 0 |

The two methods differ, so the rows are **not a comparison**. The "before" method could not run again with a hidden pane.

### Fixed in the host (seen in the browser unless marked)

- Tool values: a text glyph longer than two characters no longer sits in a square icon box (`🔣️Icons`, `⚡️ActionGroup`); the running tool's pane and the search line use the dark active foreground on the red surface.
- Plane switch shows XY, XZ, YZ with the full name as tooltip and accessible name.
- Box preview: the twelve real edges over a light fill, from one shared unit box; segments dispose their geometry.
- Search line: Escape empties it, also from outside and while the program still publishes the old text (test; the last case was found in the browser and only rechecked by test); Enter in the viewport no longer submits the text of an unfocused line.
- Navigation hint: fades after 5 s or the first camera move; moved from the top right to the lower left.
- Shading: the neutral face was the panel colour; now 45 % foreground over panel (theme aware). wgpu twin done by `a70d0b0d47b241d94`.
- Tool prompt: step, written values (clickable) and keys at the bottom centre of the window whenever the Actions pane is folded; written values left the top-left quick actions. Contrast measured 11.9:1.
- Shell notice: error text had the same colour as its background. Now popover background (error 5.9:1, warning 8.9:1, info 11.9:1, measured with the classes in the page), below the title bar, at most 40 rem wide, wraps; fatal is an alert too. **No live notice could be triggered**, so this is checked by test and class probe, not by sight.

Not seen: light theme, German locale.

### New tests

`Engagement/🧪️tests`, `WindowSearch/🧪️tests`, `Window/🧪️tests/🪜️tool-prompt`, `ShellHost/🍞️transient-notice/🧪️tests`, `World3dHost/🧪️tests/🧩️component/{preview-box.test.ts,navigation-hint.test.tsx}` with `🧫️fixtures/📦️preview-box.json`; all registered in the two vitest configs.

### Still to check

The grouped Actions panel of `a70d0b0d47b241d94` (groups, icons, chords, disabled reasons, running tool marked, tree filter) needs the next guest build.

## Guest build 2 (06:55–07:05)

- **Canvas 150 px high.** The new `<body>.with-progress` column has no grow. Rust line: `✏️editor/⏳️operation-progress/🦀️.rs`, `column().try_id(…)` must be `column().grow(true).try_id(…)`. Checked live by setting that flex on the column: 150 → 371 px. Sent to `main` for build 3.
- **Actions panel `null.split`.** The catalogue reader now accepts a null chord and reason (`🛠️ShellHelpers/🪟️window-panes`, test `🧪️tests/🗂️catalogue`). Seen: Draw, Edit, Transform, Measure, View, More with icons and chords; Box starts from a click.
- **Remount still there with the constant column.** The interpreter turned the column into a shared-border row (another element) as soon as the progress group stood in it. A stack holding a surface is never a row now (`🗣️Interpreter/🧱️node-tree`, test `🧪️tests/🪪️surface-stack`). Seen: 90 pointer moves, progress shown twice, 0 canvases removed (before: 2 in 60).
- Prompt at the bottom centre of the window with the panel folded: seen.

## Camera, fast clicks, edges, caps, themes (07:05–07:50)

Seen on :6020 (own tab; the 150 px wrapper stretched by an injected style):

- **Fast clicks are lost in the guest.** Cone, three clicks in 450 ms: all three `worldPointerDown` reached the worker, one did not count (computed from the previous preview, dropped by `outdated_pointer`). The host now sends `rayOrigin`/`rayDirection` with every pointer message (schema and three.js oracle test); `a70d0b0d47b241d94` resolves a stale click from them. **Camera refit on edit** is `world_fit_revision` (hashes object ids); also his. Both in source, not compiled.
- **Theme colours were grey.** A computed `color-mix(in oklab, …)` could not be read, so every such paint became the fallback grey: neutral faces and edges had the same colour, and "45 % foreground" reported earlier was that grey. `cssPaintToHex` now paints a pixel and reads it (styling test).
- **Hidden edges** are depth tested in shaded modes, shown in X-ray and wireframe; faces are offset back so edges on them win. Seen: crisp edges, none shining through. The section cap (poché 70 % foreground, thin outline) seen in the dark theme.

By test only (tab closed for memory):

- Hovered and selected edges 3 px wide (`Line`), marked vertices round dots.
- Edge and vertex clicks: the face mesh stopped the event although the pick filter gave it nothing; fixed, and hidden edges are not picked. `a96589f17c6c7ec91` fixed further losses on the guest side.
- Light theme: notice and prompt moved from the popover colour (mid grey in light: error text 3.5:1, warning 3.4:1) to the background colour (all ≥ 8.5:1). Catalogue rows carry the full label as tooltip where a long German name is cut off.
- Not checked: the whole CAD window by sight in the light theme and in German.
