# Browser findings, 2026-12-23

Component: plan B on 6320 (`bim-component-1223b`, without the `groups` and empty-model fixes). Tool: `browser-acceptance/session.ts` (one browser that stays open and runs posted steps; `trace.ts` profiles every thread).

Columns: fixed = in the live tree; retested = seen working in the browser. Kind: S shell/TypeScript, B BIM Rust, F framework Rust.

| # | Kind | Finding | Cause | Fixed | Retested |
| --- | --- | --- | --- | --- | --- |
| 1 | S+B+F | Everything answers too late: tool key to status line 260 to 460 ms, a new material in the catalogue 0.9 to 1.7 s, undo 0.6 to 1.0 s, in an almost empty model on a loaded machine. Fast typing of tool keys queues up. | see "Speed" | no | - |
| 2 | S | On an open left panel (Artifact, Catalogue) the menu bar File to Help is covered and cannot be clicked | the open panel's tab row is laid over the navbar from x = 0, where the menu bar stands since it was added | yes: while the menu bar is mounted it sets `--navbar-leading-band` to 0 on the shell root and an open top-left panel starts below the navbar (`panel-anchor`, `MenuBar`). The wgpu shell has no such rule (F, not done) | yes, all six menus with the catalogue open |
| 3 | S | Every start shows "A change the program requested was not applied because its window changed meanwhile." | the first `analyseModel` is asked for before the document is mounted; its owner had no document, so the shell dropped it once one was there, and the first check never ran. Behind it a second notice (`interactive-job.stale`) for background work a newer document overtook | yes: `dialog-origin` `shellOwnerAfterFirstMountV1` (only passes made of `dispatchAction`), `operation-settle` `backgroundWorkOvertakenV1`, `host-effects`, `operation-subscriptions` | yes, twice |
| 4 | S | Menus show raw keys: `mod+shift+z,mod+y`, `alt+m,space` | `MenuBar` passes the declared keys on without `formatKeybindingShortcut` | yes: `MenuBar`; page keys also got a short form (`keybinding-text-interpretation`) | yes |
| 5 | S | "No problems" in all four windows on the red ground of an active control, and over the open Utilities pane | `Window` draws every check result with `bg-active-base`, centred | yes: neutral ground; moves under the tool line while the Utilities pane is open (moving it to the right was not enough in a narrow window) (`Window`) | yes, covers no control with the pane open |
| 6 | B | "No plan view to show" / "No section or elevation to show" is not centred and is cut off in the default layout | text record at (0, 0), left aligned (plan) or wider than the window (section) | host input does it (`WindowKindDefinition.emptyStateActions`) | - |
| 7 | S | Schedule list: every row action is drawn twice (two plus signs). It concerns every table in every app. The table is also wider than its window in the default layout (open) | the table gave `Button` its icon and drew the same icon again as a child | yes: `Table` (icon once, name as `aria-label`) | yes, one icon and a name on all 14 buttons |
| 8 | S/F | Actions menu: 110 rows in one list, longer than the screen; two entries "Mirror Tool"; "Set View…", "Set Tool Option…", "Arm Place View" first | no groups (host input works on it) | - | - |
| 9 | S | Settings: "Reveal delay (ms" and History: "Checkout Check" cut off by their field | label column too narrow | no | - |
| 10 | S | With a left panel open over a narrow plan the tool line starts under the panel ("cation line" is left of it) and the tool options lose their labels ("E", "H", "L") | the tool line did not keep clear of open panels; an option gave its control a fixed 104 px and the name what was left | yes: `WindowToolStep` keeps clear of panels; in a narrow pane the control moves below its name (`ui/🎨️styling/🖌️ui/🎨️.css`) | tool line yes; labels with the rule added in the browser, since the server keeps its stylesheet until it restarts |
| 11 | S | Every command was sent with the scroll state of all library folders; the guest decodes and clones it field by field. This stays so after the panel is closed | `buildDispatchViewState` attached it, only a refresh that draws a tree reads it | yes: no tree state in a command (`dispatch-target-and-view-state`) | yes, see "First gain" |
| 12 | S | After a re-render (seen after undo) a tool key armed its tool and was also typed into the entry field; from then on every tool key was typed (`mcw`) | tool keys and the typing handler sat on the same target, so their order was the order of registration | yes: `useShellKeydown` has a stage `typing` that listens on `window`, behind every shortcut | yes |
| 13 | S | A typed length got its first digit twice: `5` became `55`, a 5 m wall 55 m | two handlers routed printable keys, one in the layout, one in the window | yes: the layout routes while the field is shown, the window while it is folded | yes, `5.25` stays `5.25`, Escape clears, then cancels |
| 14 | S | A window closed and opened again from the Window menu takes half of the screen; the plan shrinks from 448 to 266 px of 1600 | an opened window was put in as one half of a new split over everything | yes: `openedWindowLayoutV1` gives it its share of the default layout, the others keep their proportions | yes, 448, 608, 288, 256 before and after; a sheet the layout lacks gets an even fifth |
| 15 | S | Command panel, "Set Layout…" and the other preference commands: the list beside the form has no name, the field shows "Layout" instead of the layout in use | the list section had no label; the commands knew no value in use | yes, 48 of 48 in `shell-option-locks` (run on plan B's sources): `buildOsCommands` takes the values in use as defaults, the list is called "Other commands" / "Weitere Befehle" | yes, the field shows "Desktop layout" |
| 16 | B | A right click or long press in the 3D window ends the guest with `unknown action id "pasteInPlace"`; after that every input is refused | known, fixed for the next component | yes | next component |
| 17 | S | 21 of 82 controls are under 24 px in one direction (22 px buttons, 16 px high window tabs), small for a finger | the dense desktop chrome | yes: an invisible box behind each of them takes the missing pixels (`ui/🎨️styling/🖌️ui/🎨️.css`). Not 44 px: rows of 24 and 29 px lie directly above each other, so larger boxes would take clicks from the neighbours; the tablet device already has finger sizes | yes, 22 controls hit over 24 by 24 px, none loses its centre, same look |
| 18 | S | There is no File > New, in no language. An empty model can only be had by choosing "No example" in the playground's list | no such command exists in the shell | no | - |

Works: start in 3 s, all six menus open, all ten panels open and close, all 50 tool keys tried arm the tool they name (median 277 ms, at most 372; `V` and `Shift+V` are not in this count), wall preview with length and angle, refusal text without a storey, Library adds, undo and redo by key and menu, history list, German, dark, 1280 to 2560 wide without controls off screen (except 2), no unnamed control except the three canvases (their surface carries the name), no page error.

## Speed

One tool key, idle, from the shell's own trace spans: guest command 80 ms, shell render 76 ms, window refresh and paint about 40 ms, second shell render 37 ms, text visible at 260 ms. One "Add Material": 766 ms of guest time in 156 turns up to the visible row; before it the click itself (`hostEvent`) takes 250 ms in the guest. The shell renders the whole tree 4 to 6 times per edit (18 to 24 ms each, React development build).

The build level is not the cause: `component-optimised-1223.md` shows "s" with hot crates at 2 or 3. Next: profile the guest during one edit.

## State of the tests for these fixes

Run with `browser-acceptance/unit.ts` (one worker, the repository's own policy, no test selected is a failure). `baseline.config.ts` runs the same files with the edits taken back while loading, so old failures can be told from new ones.

| File | Result | Old failures, also without the edits |
| --- | --- | --- |
| `menu-bar` | 7 of 7 | |
| `dialog-origin` | 18 of 19 | 1 (deferred dispatch, Grid 2D) |
| `operation-settle/🧪️tests` | 6 of 6; no runner included this file until now | |
| `command-categories-and-dispatch` | 35 of 35 | |
| `spawned-layout-projection` | 13 of 13 | |
| `settings-general-layout` | 10 of 11 | 1 (token-backed value column) |
| `Table/button-accessibility` | 3 of 4 | 1, the test's Chromium is not installed under `~/Library/Caches` |
| `Window/component` | 28 of 28 | |
| `owned-locale-detector-retirement` | 570 of 578 | 8, the same eight |

The new tests for the start notice, the panel position and the key order fail without their fixes. That was not checked for the others.

Not from this work: `engine/🧪️tests/🏁️operation-settle-waiters` cannot load, it imports `createOperationTickLanesV1`, which no module exports, in the live tree and in the snapshot.

## Scenarios adapted to the new start

- New check `plan-menu` (group `gaps-groups`): the plan's right-click menu on a wall and on empty ground; duplicate, paste in place, delete, each undone.
- Driver: `addStorey` presses the plan's own button (`bim.measure.plan.storey`); `drawStoreys` uses it; the wall type is no longer created by hand; a selected panel tab is not clicked again (that folded the panel); the label audit skips texts for screen readers only.
- `model-from-scratch`: new steps `first-tool` (one typed wall must bring site, building, storey, view, material, wall type) and `first-tool-undo` (one undo must remove all of it).
- Unit tests of the scripts: 7 of 7 and 12 of 12. Not run in a browser yet, they need the next component.
- Open question for the first run: which storey the plan shows after "Add storey above".

## Where the guest time goes (05:33 to 05:41, component 1223b, empty model plus a few materials)

Machine under load 11 to 15 (a compile running), so the absolute times are too high and vary by a factor of 1.5. The shares are the useful part. To be repeated on a quiet machine.

### Repeats

"Add Material" five times in a row: visible after 966, 1038, 925, 729, 923 ms; guest 527, 755, 615, 482, 660 ms in 45 to 66 turns before it shows, about 155 turns in all. Undo three times: 496, 713, 581 ms; guest 364, 598, 479 ms in 24 to 26 turns, 144 in all. The first run is not the slow one, so it is no warm-up cost.

### Shares, from CPU samples of the plugin worker

| Phase | Add Material (588 ms) | Undo (458 ms) | Tool key (188 ms) |
| --- | --- | --- | --- |
| Clone retained values | 137 (118 of it below a `ViewModel` clone) | 112 (100) | 32 (27) |
| Receive: decode the request | 109 | 92 | 27 |
| Functions without a name | 103 | 76 | 50 |
| Named, in no phase (mostly the metering of work and allocations) | 79 | 54 | 34 |
| JavaScript of the worker | 55 | 51 | 14 |
| Serialize and publish patches | 50 | 23 | 10 |
| Retire old values | 50 | 44 | 18 |
| Store, history, mutation | 3 | 3 | 1 |
| Render: scene, tree, surfaces | 2 | 3 | 2 |
| Inference | under 1 | under 1 | under 1 |

- On this model the time is not in BIM. The mutation, the inference and building the scenes together are about 1 %. A large model may look different, this says nothing about it.
- Hot family: `fw:value_retained_clone` (`RetainedRecordRows<ViewModel>::drive`, `record::query`, `RetainedFieldCursor::advance_selected_`) and `fw:value_native_decoding` with `NativeReceiveSlot`, all run through `with_original_invocation`, `RetainedAllocationEffect` and `OriginalWorkLoan`, which account for every step. For "Add Material", `with_original_invocation` has 505 ms of 1765 ms below it (three edits).
- The biggest turns are the first ones after the click: about 80, 150, 60 ms.

- Corrected at 06:05: the tool key column held one bad sample. A gap of 70.6 ms in the recording was booked on a 66-byte function below the close maintenance (18 ms per key over four keys). **It is no spinning cleanup step**: in three new traces of six keys each, the same key and different ones, that function has 0, 0 and 0.3 ms in total. Sampling cannot count calls.

### What is sent

- One edit sends 8.8 kB of command pages (undo as well).
- One tool key sends 9 to 10 messages with a full copy of the window state, 16 to 18 kB together: the command and one refresh per window. In one capture that began with the click's own messages there were 17.
- Each copy holds the ids of all windows and utilities and the scroll state of 16 library folders (`treeWindows`). It is there with the library closed too, so closing the panel saves almost nothing (16.6 against 18.4 kB). Four rounds with the panel open and closed showed no pattern; the controlled comparison below did.

### How sure this is

- Names come from exact body matches against 4469 archives of the unit store. Of 3692 functions in the traces, 577 have exactly one name, 1443 several, 1672 none. Named functions hold 59 % of the own time in "Add Material".
- Several names for one body mostly means the same generic code for different types: the family is right, the type in it is not proof. Bodies under 60 bytes were ignored.
- A sample goes to the first phase its stack names from the root, by patterns in `browser-acceptance/phases.py`. "Serialize and publish" is the loosest of them.
- Sampling itself slows the run.

Tools: `browser-acceptance/trace.ts` (record), `symbols.py` (names), `turns.py`, `phases.py`.

### First gain: no tree state in commands

Tool keys on one page, tree state switched on and off in turn, 24 keys each, library opened once and closed again, load about 11 to 14. Median (quartiles):

| | with tree state | without |
| --- | --- | --- |
| command, ms | 207 (206 to 211) | 72 (70 to 77) |
| guest, ms | 272 (261 to 304) | 133 (124 to 151) |
| visible, ms | 366 (355 to 410) | 219 (208 to 261) |

16 rows of state cost about 135 ms per command. After the fix, with the state present: command 94, guest 180, visible 285, the same as without it (95, 170, 268). The refreshes still carry it (15.4 against 5.9 kB) at no measurable cost, so they were left as they are.

"Add Material" afterwards: 874, 644, 547, 894, 705, 570 ms, before 966, 1038, 925, 729, 923. Not measured in turn, so only a rough figure. A folded library folder stays folded after six edits.

What this says about the framework: a small view state costs more to decode and clone than the whole edit. Making that cheaper helps every command, the 100 ms target needs it.

## Turns: guest or waiting (05:57, load 8 to 10, after the tree state fix)

Measured on both sides of the worker (`browser-acceptance/crossings.js`, `crossings.py`). Raw data, one line per crossing, first run and a middle repeat of each action: `edit-turns-1223.tsv` (kind, bytes, guest ms, wait in, wait out, gap before, drive polls, status, patches, effects).

Until the result shows, ms:

| | Add Material, first / repeats | Undo, first / repeats | Tool key, first / repeats |
| --- | --- | --- | --- |
| visible | 528 / 579 | 341 / 335 | 267 / 369 |
| guest | 290 / 358 | 209 / 220 | 120 / 201 |
| request waits for the worker | 7 / 11 | 6 / 5 | 4 / 5 |
| reply waits for the page | 167 / 146 | 56 / 72 | 145 / 152 |
| nothing under way | 73 / 64 | 71 / 46 | 9 / 12 |
| crossings | 46 / 61 | 27 / 24 | 27 / 28 |
| crossings until all is quiet | 157 / 154 | 148 / 146 | 132 / 133 |

Repeats are medians of 5, 4 and 9 runs, taken per row, so the rows do not add up exactly.

- The guest computes about 60 % of the time. Sending costs nothing. The rest is on the page: replies lie there while it is busy. That this is mostly rendering follows from the earlier trace, it was not measured here.
- Few turns carry the guest time: in "Add Material" 12 turns without an event take 210 of about 358 ms, the 19 command pages 83, the 23 surface requests 59.
- **A second full refresh follows the background check** (question of commit-compute): in a middle "Add Material" surface requests go out from 243 to 352 ms, `analyseModel` is sent at 358, and 18 more follow from 490 to 586. The new row shows at 579, so in the second wave. Undo is the same (`analyseModel` at 156, waves from 239 and from 340).
- About 100 crossings run after the result shows; they do not delay it but the next action.
- `names.json` labels with many candidates ("~2484") are noise: a tiny body that thousands of types share.

### View state of a command, bytes per field

About 720 B for a tool key: `treeWindows` 221 (four markers for the paged scenes, no library rows any more), `windowInstances` 185, `activeUtilityByWindowId` 180, `activeWindowKindId` 42, `focusedWindowId` 39, `windowId` 32, `activeUtilityId` 30, `terminology` 28, `activeModeId` 27, `locale` 19. The command itself 112 to 177 B. The first page is 830 to 900 B.

Tool keys, three variants in turn on one page, 24 keys each, median (quartiles):

| | view | command, ms | visible, ms |
| --- | --- | --- | --- |
| all fields | 719 B | 101 (91 to 113) | 317 (288 to 344) |
| without `treeWindows` | 504 B | 90 (67 to 96) | 306 (283 to 363) |
| only the addressed window | 258 B | 64 (59 to 83) | 286 (251 to 331) |

- Nothing left grows with use.
- 460 B less saves about 37 ms per command; what the user sees changes by less than the spread. Not changed: the markers are how the shell tells the guest that it can page scenes, and commands read the window list. Making the decoding cheaper gains the same without that risk.

## Renders per tool key, development and production React (06:08 to 06:11, load 13 to 16)

`browser-acceptance/react-build.js` swaps React's packages in its own browser and times React's scheduler exactly. Medians of two loads with 12 keys each.

| | React work per key, ms | result visible, ms |
| --- | --- | --- |
| development, before | 136 and 144 | 303 and 315 |
| development, after | 113 and 100 | 273 and 231 |
| production, before | 37 and 35 | 199 and 182 |
| production, after | 31 and 30 | 168 and 161 |

- The playground runs the development build. It costs about 100 ms per key more than a user of a production build sees. The numbers in the sections above are all from the development build.
- The change: a window's description is kept while nothing it is built from changed (`mode-windows/♻️descriptor-cache`), and a stack renders its window only when that description or its activity changed (`StackWindow`). A tool key now builds the plan twice (the tool, then its step) and 3D, section and schedule not at all. Before, all four were built every time.
- Before and after were not measured in turn, so the visible times also hold changes in load.
- Left in production per key, from one CPU trace: the shell's own component about 8 ms, drawing the shared window borders about 13 ms. A memo for the navbar would gain little; not done.
- An earlier comparison of mine (165 to 200 ms for development) was wrong: the browser had kept the production files in its cache.
- The 91 ms per key reported at 06:00 counted only frames over 50 ms at load 24.
- `performance.measure` costs nothing noticeable: 364 ms with and without, 32 keys each.

Tests: `♻️descriptor-cache` counts what is built per tool key and per refresh (3 of 3); `Window/component` counts renders and fails without the memo; `focus-window-of-kind` (24 of 24) is in a runner for the first time. No test counts the renders of the whole shell for a real edit. Three ShellHost suites cannot load because files of others are missing: `local-folders` and `open-window` miss `🎞️frame-plan`, `agent-shell-state` a fixture (which of the first two reports which error was not separated).

Checked in the browser for stale windows: switching the active window, a tool in 3D, window options, the action pane, English to German and back.

## Touch (browser input protocol, plan window)

Works: tap to select nothing, tap for the start of a wall, drag for its end with the preview following, pinch, two finger pan, opening a menu by tap. Placing is refused without a storey, as expected here. Not checked: long press menu (finding 16), 3D by touch, a real device.

Also checked: closing and reopening a window, window options of plan and 3D open. Not checked: applying another layout, every single window option.

## Baseline with React's production build (06:22, load 9 to 11): provisional

From now on speed is judged with the production build, and every number names its build. Server: `REACT=production PORT=6321 sh planb-serve.sh` (default stays development on 6320; each build has its own dependency cache, each other port its own documents). Script: `browser-acceptance/baseline.js`.

| production, 1223b, shell of 06:20 | n | visible, ms, median (quartiles) | guest until then, ms |
| --- | --- | --- | --- |
| Add Material | 10 | 201 (190 to 206) | 162 |
| Undo | 10 | 277 (212 to 293) | 217 |
| Tool key | 20 | 221 (174 to 260) | 159 |

- **Provisional:** nothing was saved while these were measured. Cause found: `NODE_ENV=production` also set `import.meta.env.PROD`, so the store's worker (`published-page` `runtimeBasePath`) looked for the document store beside its own module, as in a finished bundle. A side effect of the test switch, no fault users would meet. `serve.mjs` now switches React and JSX only; still to be confirmed on 6321, then the baseline is repeated.
- Saving on 6320 (development, same `serve.mjs`) works: two materials survive a reload, reads and writes of the store answer 200, no store error. So reading the start files from the copy is not to blame.
- "Add Material" used to need about 550 ms and more (development build). The new row now shows after 162 ms of guest time, before about 350. That fits the row fix of commit-compute (row in the first refresh), and was then confirmed.

### After "Add Material" (6320, development, 06:33, five tries)

| | row shows, ms | commands, start ms |
| --- | --- | --- |
| select tool | 295, 285, 264 | `createEntity` at 29 to 36, `analyseModel` at 346, 311, 275 |
| wall tool armed | 375, 417 | `hostEvent` at 19 to 21, `createEntity` at 32 to 34, `analyseModel` at 386, 431 |

- The new row shows before the background check is even sent, so it comes with the first refresh (fix of commit-compute).
- With the select tool no `hostEvent` precedes the command any more; with a wall armed it still does (fix of host-input).
- Not tried: a list longer than its window, a panel whose node budget is full.

## Window borders: measured, left as they are (06:38, 6320, development, load about 10)

16 tool keys, medians: the result shows after 303 ms; until then the border drawing runs 3 times and takes 10.6 ms, over the whole key 6 times and 23.9 ms. Part of it is the browser's layout after a render, which has to happen anyway. So at most about 3 % of the time a person waits is in it.

One thing looks like a fault and is none: `scheduleState` measures everything again although its comment says it paints from the last measurement. `shared-border.test.tsx` asks for exactly that ("a stated frame is never drawn from stale geometry"). Only the comment is out of date.

## Renders for a whole edit (06:46, 6320, development)

`browser-acceptance/renders.js` counts in the page and fails over its limits. Medians of 7, 5 and 5 runs:

| | shell | plan window | other three windows |
| --- | --- | --- | --- |
| Tool key | 6 | 2 | 0 |
| Add Material | 14 (one run 16) | 0 | 0 |
| Undo | 10 | 0 | 0 |

The shell's own component still renders 14 times for one added material; one such render is cheap in the production build (see above).

## Scenarios, state of 06:48

- **Evidence:** every failed step of `model-from-scratch`, `small-house` and the gap checks writes `failures/<step>/` with the screen, the whole console, what the page shows and the model as last saved (`bim-evidence.ts`). The run goes on. Seen working on 6320.
- **New: `small-house`** (`bim-small-house.ts`, runner scenario of that name): a house of 8 by 6 m drawn with the pointer and typed lengths; partition, 2 doors, 4 windows, slab, 2 rooms, stair, dimension, second storey, roof, section, sheet, schedule, five times undo and redo, reload, IFC export, reading it back and exporting it once more, so that the dimensions are measured before and after the way there and back. It reports the missing File > New as a failure of its first step.
- `bim-small-house-ifc.py` measures the exported file: element counts, wall lengths per storey, outline. Tried on a good file (passes) and on one with a wall of 55 instead of 8 m and a missing window (both found).
- **New: `documents`** (`bim-documents.ts`, runner scenario of that name), after the list of host-input: File > New gives an empty document, rename with Shift+F2, Ctrl/Cmd+S and Shift+F2 in a text field, a second document, the list of recent documents (order, current one), reload, switching twice with an edit made just before. Save As and Save a Copy follow with 1223e. Script tests only; needs the shell of the live tree after 07:20 and a server with a data folder.
- **New check `new-item-shown`** (`gaps-editing`): a new material, property template and wall type must be selected and inside the visible part of the list. Then the list is scrolled away by hand and must stay there through two refreshes. **`picked-item-shown`** asks the same of the outliner for two walls and a door picked in the plan; the door is expected to fail until `tree-window-revealed-1223` is in the component (1223e), because the row of its wall stays closed.
- **Corrected:** the element counter read the summary in Properties, which disappears as soon as something is selected. It now drops the selection first. Without this every step would fail once new items are selected.
- Not run yet: any scenario from start to end (needs 1223c), the corrected counter in a browser, a type check of the scripts (one attempt grew to 6 GB and was ended by the memory guard).

## Files changed (type check still to run)

Source:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🍔️MenuBar/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️focus-window/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️focus-window/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/♻️descriptor-cache/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🔤️keybinding-text-interpretation/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/⚓️panel-anchor/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/⚓️dock/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧭️mode-layout-state-and-sync/🟦️.tsx`

Tests and their configuration:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🍔️menu-bar/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗣️dialog-origin/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-layout-projection/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️focus-window-of-kind/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🧪️tests/🔘️button-accessibility/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🧪️tests/♻️descriptor-cache/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧪️owned-locale-detector-retirement/🎨️shell-components-1/🟦️.tsx`

Added at 06:20: `ShellHelpers/🎛️command-registry/🟦️.tsx`, `ShellHost/🎨️theme-driver-settings/🎨️theme-and-driver-state/🟦️.tsx`, `ui/🌐️i18n/⚙️configuration/🟦️.ts`, test `engine/🧪️tests/🔒️shell-option-locks/🎓️introduction-and-os-commands/🟦️.ts`.

Added at 06:35: `ui/🎨️styling/🖌️ui/🎨️.css`.


## Run with the old component, 09:24 to 09:43 (6320, component 1223b, load 10 to 27)

Development React until 09:38, production after that. Content was library materials, because 1223b cannot draw walls. At 09:43 the memory guard ended the server (576 MB used of 512 MB granted, machine under memory pressure). It was not started again.

### Documents

| Step | Result |
|---|---|
| New | Failed at first, works after the fix below. The model is empty, the name is "Untitled 2", then "Untitled 3" |
| Rename (Shift+F2) | Works, the bar shows the new name |
| Ctrl/Cmd+S and Ctrl/Cmd+O in the plan and in the search field | Work, the text in the field stays |
| List | Newest edit first, times correct |
| Two documents, switching right after an edit, three times | No edit lost (1, 2, 2 materials as expected) |
| Reload right after an edit | The edit is kept (3 of 3) |

Still wrong, all in host-input's area:

19. **A reload shows the start document, not the one that was open.** Nothing stores which document was open last.
20. **Shift+F2 does nothing while the list is open.** `LocalDocumentsDialogV1` reads `props.renaming` only in `useState` when it mounts. A `key` made of the document to rename would fix it.
21. **The page title never names the document** ("semio · os" throughout). `useDocumentTitleV1` writes only when the shell owns the page, which defaults to `false`. Whether the entry on 6320 passes it was not checked.
22. **The start document has no name in the bar, and saving it fails** ("could not be saved on this device", `natural-file.archive-not-persisted`). Cause not found. Retest with 1223c, because its example fails to load on 1223b.

### Fixed

- **New.** The view state of the new program had no language, no terminology and no windows. Fixed in `ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, live and plan B. Seen on the page. No unit test yet.
- **23. Searching the library never came to rest.** With text in the field, the list was rebuilt about 9 times a second, the field lost the focus, and one "m" froze the page. Cause: the filtered list reported fewer visible rows, the guest took rows away, the tree then counted as partial and dropped the field and the filter, and the full list started the round again. Now a filtered tree reports nothing (`data-tree-filtered`), and the field stays while it holds text. Files: `ui/🧱️elements/🌳️Tree/🟦️.tsx`, `Interpreter/🪟️tree-windows/🟦️.ts`, live and plan B. Seen on the page: typing, a new row while filtering, clearing, Escape. Test added to `Tree/🧪️tests/🎛️search-box`; that file and `🔎️search` were in no test configuration and are now. The observer's silence is covered only by the page run.
- Plan B only: `🗄️backbone-storage/📜️event-log/🟦️.ts` read `entry.tails`, which its older copy does not have (server error 500).

Unit run of the Tree tests: 122 pass, 3 fail (`🔤️text-flow`, Playwright's Chromium is not installed).

### Labels, new and picked items

- Labels in the wall options: none cut off at 300 px width. Narrower widths did not occur, see 24.
- **24. An open library covers the tool options and the "Utilities" button of the plan** (plan 448 px wide, library 300 px). `chromePanelOpenSafeArea` moves a pane only if its full width fits beside the panel; 148 px are left, the options want 300. Idea, not tried: if nothing fits, grade a 120 px wide box, since the pane already narrows itself to the room left.
- New library row: visible after 150 to 300 ms, selected by 600 ms, stays in place.
- Picked walls: not testable on 1223b.

### Production React, under load

Saving works: 8 materials before the reload, 8 after it, no store errors.

| Action | Median ms (quartiles) | Guest until then | n | Load |
|---|---|---|---|---|
| Add Material | 273 (200 to 339) | 210 | 10 | 19 |
| Undo | 249 (241 to 263) | 189 | 10 | 19 |
| Tool key | 221 (197 to 304) | 151 | 20 | 19 |
| Add Material, select tool, three rounds | 248, 372, 211 | 183, 290, 152 | 8, 7, 7 | 23 to 27 |
| Add Material, wall tool armed, two rounds | 287, 294 | 213, 224 | 7, 7 | 23 to 27 |

The rounds differ by more than the two tools do, so these numbers do not show what the missing `hostEvent` saves. Repeat on a quiet machine.

Files changed in this run: the five named above, plus `ui/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` and `Tree/🧪️tests/🎛️search-box/🟦️.tsx`.


## Component 1223c on 6320, from 10:18 (development React, load 9 to 34)

25. **The program dies while drawing in a new model.** 5 of 5 runs of `model-from-scratch` lost it in the first five steps: three at the first typed wall, two in the grid step. Console: `original-turn.semantic InvariantViolated: presence publication became stale before commit`, then `actor-poll.terminal` for every command, on the page "The input could not be delivered".
   - Place: `os/store/presence/presence-store-and-peers-publication`, `advance_publish_one`. If the generation moved on between begin and commit, it returns an error, and that ends the actor.
   - The caller, `plugin/instance/typed-operations/staging/publication/typed-operation-unit`, checks before each step whether the document or the window configuration is stale and then ends the operation in order (`cancel_stale_publication`). It has no such check for the presence and transient lanes; their error goes up as `Primary`.
   - Trigger not isolated. Not enough on their own, one try each: typing fast or slowly, Escape after 0.8 s or 5 s, Properties open. It looks like a race of two operations that both publish presence. BIM publishes presence for each change of the typed line (`gestures/keep_entry`), for the storey and for the camera.
   - Fix belongs in the framework (not mine, not tried): treat a stale presence generation like a stale document, or better, prepare the presence again on the new generation, so an edit that is already committed is not reported as failed. The tests in `publication-retirement-authority` expect an error from the store itself, so the caller is the place to change.
26. **Family House and Office Building never appear in 3D.** `Credits { items: 4098 }` against `SURFACE_RECONCILE_MAX_ITEMS = 4097`; Family House alone is enough (59 nodes, 7,490,191 bytes). After the demo the old demo house stays in 3D. The live `os/plugin/window` has a guard for this budget (`SceneRoom`), the frozen base of 1223c does not. Whether it cures the fault is untested.
27. **Plugin crash, seen once:** `live original page: retained source original authority is closing or transferred`, `actor/wire-turn/typed-operation`, line 128. After a reload, Family House, 12 wheel steps in 3D, then Office Building. Three later tries with switching and zooming did not repeat it.
28. **Opening an example first time after a reload is slow:** Family House 28 and 33 s, Office Building 34 s (load 11 to 14).
29. "A change the program requested was not applied because its window changed meanwhile" appears at the first start and after Family House. Cause not looked at.

30. **Second plugin crash while drawing:** `a cold quote covers every field`, `os/plugin/window/transient`, line 172 (derive of `WindowTransientAuthority`), 2 of 2 runs with the camera held back and typing at full speed, before finding 31 was fixed. Likely cause, read and not tested: its two reads `snapshot` and `pending_snapshot` are each asked alone whether they can be released cheaply; once the first is released, the second refuses.
31. **Fixed: a space in the entry field submitted the line.** "0, -2" became "0," (refused) and "-2" (a length). `searchSpaceConfirmsLine` in `ui/🧱️elements/🔍️WindowSearch/🟦️.tsx`; after `,` `;` `<` `@` a space is text. Live and plan B, seen on the page, test added.
32. **Fixed: after Escape ended a tool the cursor stayed in the entry field**, so the next tool key was typed as text. The field now gives the focus away when the tool ends. Same file, live and plan B, seen on the page, test added.
33. **Fixed in live BIM source, not compiled, not seen: a press just beside a wall that stands on a grid line picks the grid line.** Outside a cut region only stroked lines counted, not the edge of the region. `plan/🦀️.rs`, `pick` and `PlanPick::at`; test `a_press_just_beside_a_wall_on_a_grid_line_picks_the_wall_and_farther_out_the_grid_line`.
34. Seen once: a typed line refused with `window-transient.admission: transient publication generation is stale`, so an Enter can be lost.

35. **Fixed: Escape, Escape, W typed quickly lost the W.** The tool ends only when the program has answered, until then the field still had the cursor. A letter typed into the empty line right after Escape is now handed on as a shortcut; digits and signs still begin a value. `WindowSearch`, live and plan B, 4 of 4 on the page, test added.
36. **Fixed: the form of an opened command stood below the edge of the panel**, "Execute" out of view. New `ShellHost/🔎️command-bar/👀️form-reveal/🟦️.ts`, called from `🎮️focus-and-input/⌨️registers-and-context-menu`. Live and plan B, seen on the page, test added.
37. **Fixed: selection lists near the lower edge opened downwards** with 2 of 40 entries visible. The list measured its own squeezed height. `ui/🔽️Select`, live and plan B, unit test only.
38. **Finding 24, fix in live only, not seen yet:** an open pane now moves beside a dock and narrows itself while 120 px are left. `chromePanelOpenSafeArea`, test added.
39. In an opened door schedule the headers stand one column off ("Type" above the name, "Width" above the storey). For commit-compute. Seen once, right after opening a kept document; in a later run the same table stood correctly.
40. Opening a kept document leaves the 3D camera inside a wall; after drawing in a new document the model is framed. Cause not looked at.
41. A slab cannot be picked by pressing on its area in the plan. Possibly intended, asked.
42. After Escape the snap label ("Endpoint") can stay in the plan.
43. The notice at the bottom edge covers "Execute" and "Reset" of the command form while it shows.

44. **Fixed: the next tool key after Escape, Escape was lost in 3 of 8 tries.** Escape is answered with "back to select" only after a round trip, and that late answer replaced the tool the author had chosen meanwhile. An answer to an input older than the author's last choice no longer changes the tool. New `ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts`, used in `⚡️host-effects` and `🧰️utility-and-tool-activation`. Live and plan B; 14 of 14 on the page afterwards, test added.
45. **Changed in live BIM source, not compiled:** the type of a wall, column, beam, slab and roof is a choice in Properties instead of a text field with the raw id; length, width, height, area, volume and mass show no rounding noise. `🧩️entities/🧮️field-tables/🦀️.rs`, tests in `🧩️entities/🧪️tests/🔬️unit/🦀️.rs`.
46. Choices in Properties show the raw id behind the name ("Ground floor (storey-authorin-0)").

### Scenarios on 1223c, all with the camera held back and `BIM_PACE` 1.2 to 1.3

| Step or check | State |
|---|---|
| New, first wall, undo, storeys, grid, outer and inner walls | ok |
| Doors and windows, slab, stair, roof, copy storey | ok (openings once counted too early at load 24) |
| IFC export, undo/redo, edited schedule cell | ok |
| Second wall type | failed: no list to choose from, see 45 |
| Dimension, section, sheet, PDF | not reached properly, first clicks came before the tool was armed |
| Reload | the model is complete; the scenario had compared it with an empty count |
| duplicate-keys, select-all-similar, new-item-shown | ok |
| hide-isolate | hiding, isolating and Shift+J work; the script did not find the toggle in the folded options, corrected, not repeated yet |

Correction to 30: it also happens with finding 31 fixed and at the scenario's normal pace. `browser-acceptance/drawing-race.js` shows both crashes in about 30 s: dead after 2 walls (30), dead after 5 wheel steps while typing (25), one run.

Correction to 25: the trigger is known. Turning the wheel over the plan while typing a line killed the program after 3 steps (one try); 20 wheel steps or 20 characters alone did not. The camera and the typed line both publish presence.

Test aids, off by default: `BIM_HOLD_CAMERA=1` keeps camera and other commands 350 ms apart in the test browser, `BIM_PACE` stretches the waits. Results reached with them say nothing about the crashes 25 and 30.

`driver.boot` now starts with File > New instead of "No example". The new model was empty in every scenario run. In two runs the first wall, one undo and the storeys were right as well.


## First opening of Family House, worker profile (1223c, React production, 13:03, load 6 to 10, one recording)

Page load of `/?example=house`, nothing else opened before. The page shows nothing usable until 46.3 s. The recording itself costs time; without it the opening took 28 and 33 s (development React, load 11 to 14).
Trace: `🗑️generated/acc/a/family-open.trace.json`. 13,447 functions, 589 without a name.

| Phase | ms |
|---|---|
| until the worker's first sample (page and module loading) | 2,500 |
| deriving the model (inference) | 38,500 |
| rest of the guest | 3,000 |
| around the inference | 700 |
| serialize and publish | 500 |
| decode and load the document | 400 |
| scenes, windows, panels | 300 |
| JavaScript of the worker | 100 |

Replay was not separated; it is in "rest of the guest" or "decode and load". Sorting is by function names on the stack.

What is derived, in ms:

| Field | total | in 2D region operations | of it in `2d_retire::BlockingTurns` |
|---|---|---|---|
| view_linework (sections, elevations) | 17,300 | 15,800 | 14,200 |
| energy_envelope | 10,900 | 10,800 | 9,700 |
| rooms | 9,100 | 9,100 | 8,200 |
| everything else | 1,200 | 700 | 700 |

1. **The same results are derived twice**, one after the other:
   - rooms: 4.3 to 9.3 s for a render, again 11.4 to 16.3 s for `window_engagements`
   - energy_envelope: 16.5 to 22.3 s for `window_engagements`, again 32.0 to 37.8 s for the command job
   - view_linework: 9.3 to 10.8 s for a render, 22.5 to 31.5 s for `window_engagements`, again 38.0 to 46.0 s for the command job
   The second runs add up to about 17.4 s. They run in separate cold sessions (`with_inference_session_cold`, `step_cold`); that they do not share a result is what the times say, why was not looked at.
2. **About 32 s of the 38.5 s are spent inside `BlockingTurns`**, which wraps the steps of a 2D region operation in work accounting. The most expensive functions there are `pair_next_demand`, `physical_work_units`, `remaining_work_units`. How much of it is the operation itself was not separated.
3. The status line of a window asks for all problems (`problems_of` in `window_engagements`), 18.9 s, and the first picture waits for it (`refresh.sections`, 35 s).

3D stayed empty (finding 26). With both render fault patches in plan B the notice "This view could not be drawn" did not appear in this run.

## Crash recovery (6322, 12:38 to 13:01)

47. **Fixed by host-surfaces (`bury`): recovery never started**, freeing the dead actor threw `actor-close.native-retirement-pending`.
48. **Fixed: edits after a restart were not saved.** The shell's autosave attached the start document's folder to the new instance before its document was back.
49. **Fixed: a document reopened at page load came back as the Demo House after a restart**, under its own name. The saved file was not touched.
48 and 49: `🚑️guest-recovery/🟦️.ts`, `🪝️hook/🟦️.tsx`, test, `🗄️shell-uri-documents/🟦️.ts`, live only. Seen on the page in `~/.frz/planb-recovery2`, with an older hook and my own version of 47.
50. With today's plan B shell 1223c crashed at page load in the first 2 loads (presence, finding 25).

## Building by hand and small house (1223c, React production, 13:04 to 13:22)

51. **How a wall vanishes without a message.** A line typed while no tool is active is ignored silently: two lines typed after Escape, 1 wall before and after, no notice, no refusal in the console. Before finding 44 was fixed the tool was lost in 3 of 8 tries, so this explains the missing inner wall; I did not catch the original case itself. With the fix the tool stayed armed 10 of 10 times; one run kept all 5 walls, two runs ended in the known crash (30) after 2 and 3 walls.
   Still to do (BIM, 1223e): refuse a typed line without a tool and say so. `run_typed` in `🧵️gestures/🦀️.rs`, a text next to `fault_tool_input_invalid`.
52. The plan frames itself after the first wall of a new model, while the author is still drawing: a wall drawn at x = 300 px then stood at x = 224 px.
53. After adding a storey and going back down the plan stood at another scale and place than before (ground floor 190 px wide, then 260 px). Seen in one run; not tested with a zoom the author set by hand.
54. The kept document Small-House.ifc, opened from the list, shows "No plan yet", and the 3D camera stands beside the model. It comes from an import by a scenario run, possibly the one I ended early; to repeat with a complete import.
55. "This window takes a different kind of camera pose." appears when the sheet window opens: `setCamera` (origin tick) refused with `bim.camera.pose-mismatch`.
56. Properties of a single section show "Mixed" for storey, camera and plan cut height, and a plane with 13 decimals.
57. A view placed on the first sheet was the plan of the empty upper storey, not the one shown in the plan window.

Done by hand on the drawn house, all right: dimension (8.00), section (three clicks: start, end, side), section window, sheet with title block and view, PDF (opened and looked at), IFC (5 walls, 2 doors, 4 windows, 2 spaces, 2 storeys, 1 roof, 1 stair; 2 slabs, the model has 1 slab and a roof).

small-house, last run: ok new, outline, partition, doors, windows, slab, stair, roof, undo-redo, export. Reading the IFC back in (import, export-again) is not tested: I ended the run myself during the import step. Failed because of the script: dimension, section, sheet, upper storey (all clicked with an outdated scale or lacked a click or the sheet window) and reload (compared with an empty count). Rooms: both rooms were placed (27.9 and 16.4 m²), but after the press on the first one the Properties showed "Nothing selected" and the step timed out; not checked by hand whether the press missed or rooms cannot be picked by their area. The script is corrected, not run again.
