# Gestures, ergonomics items 1 to 7 (BIM editor)

Nothing here has been compiled or run: Rust is built centrally. E = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, G = `E/🧵️gestures`.

## What changed

| Item | Behaviour |
| --- | --- |
| 1 | Chain tools: Backspace drops the pending arc end, else the last vertex, else deletes the segment the chain wrote and continues from its start. It never reaches the earlier selection. Escape ends the step first, then puts the tool down. |
| 2 | Press-drag moves the selection (`move-elements`), Ctrl/Alt/Meta copies (`copy-elements`, or `create-opening` for an opening). A press on a selected element keeps the set until release. |
| 3 | Length and angle at the pointer, Tab between the fields, typed value locks it, `<45` locks the angle. Typed rotation angle. Opening distances to both host ends while placing and when selected, Tab and number. |
| 4 | Rotation preview quantises with Shift. Marquee to the right is solid and selects what it contains, to the left dashed and selects what it touches, tested on the drawn geometry. |
| 5 | New snap kinds: opening edges, perpendicular foot, wall faces, storey below, extension lines. Every snap is marked and named (EN/DE). `toggleSnap {kind}` switches one kind, kept in the app config. The index is built once per committed revision. |
| 6 | Space (and Alt+M) cycles hand and side of a door or window being placed, and the location line of a wall. Location line, height, offset and type are read from the tool options; the wall ghost has its real thickness. |
| 7 | Handles: slab, roof and ceiling corners; edge midpoint drags the edge, Ctrl/Alt inserts a corner, Ctrl/Alt click on a corner removes it; ends of curtain walls and beams; points of railings and ramps; foot and direction of stairs; column base and top in a section. Handle reach is 12 px in radius. |
| 3D | `worldPointerDown/Move/Up` with `unitsPerPixel` and `altKey`; new command `worldPointerUp`; select in 3D drags handles and already selected elements only. |
| Hidden | Click picking, marquee, snapping, host search (placing, sliding, split, sweep, component mount, curtain lines), annotation anchors and every gesture or delete that acts on the selection skip hidden and non-isolated elements (`Shown`); hosted elements follow their host. The guest has no hover pick or Tab cycling over elements. Two fallback scans in `✂️reshape` and `🧩️area` are with the tools owner. |
| Space on selection | With no gesture to take it, `gestureMirror` (Space, Alt+M) flips the selected doors and windows like `flipOpenings`. |
| Guidance | `Tool::stage`, `transient.gesture`, `ToolContext.options`, `tool.library = tool_library`. |

Also: `paste` arm in `build_tool`. New dependencies of the move-storey crate (`Cargo.toml`): mutations 26, 63, 66, 81, 91, 163, 171.

## Tests

Added, not run: gesture table `G/🎯️select/🧪️tests/🔬️unit/🔣️.json` with its runner, select tests (drag, copy, edge drag, hidden), snap tests (perpendicular, extension, switched-off kind), overlay marker list, world-pointer-up unit test. Existing tests adapted for `Modifiers.alt`, `Outline` and the new command fields.

No third-party oracle covers the new behaviour; the numpy/shapely table of the snap tests covers the old kinds only, so its requests switch the new kinds off.

## Open

- `E/🖥️play-app` must append `overlay::section_column_records(snapshot, inference, selected, start, end, utility, per_pixel)` after `section_records`, else the column handles work but are not drawn.
- Ribbon toggles that show the state of each snap kind (tools owner).
- `Area` (tools owner) has no `key(Back)`: Backspace in a slab polygon is swallowed and removes no vertex.
- Stair and column handles have no typed entry. Column base and top cannot be dragged in 3D, because the pointer contract gives points of the working plane only.
- 3D press-drag picks by the plan footprint under the working-plane point: a press on a tall element whose ray meets the plane outside its footprint starts no drag.
- Wall height and offset are set through tool options, not typed while drawing.

## Riskiest places for the compile

1. `G/🎯️select/🦀️.rs`: rewritten handle region; struct literals of `SetRailing`, `SetRamp`, `SetStair`, `SetColumn`, `SetCurtainWall`; `vertical_of`/`target_of` imports; `minted_targets` from the duplicate module.
2. The move-storey `Cargo.toml` additions (also the workspace lock).
3. `G/🧲️snap/🦀️.rs`: enlarged index, `best` closures.
4. `G/🦀️.rs`: `step_of`, `preview`, `settle_taken` borrows of `ctx` (`seen`, `visibility_of`); `owner.with_mut` in `run_toggle_snap`.
5. `world_pointer!` macro used from three command files; registration of `worldPointerUp` and `toggleSnap` in `E/🦀️.rs`, `🔀️args-bridge`, the mirrors.
6. `G/🪟️opening/🦀️.rs`: `plan_strokes` and `PlanShape` through the wall-layout crate.
7. `G/🧭️session/🦀️.rs`: `unseen` memo and the `Cow` exclude list.

## Follow-up

- Snap toggles are stored as `snap.<kind>` = `off` in the app config (`toggleSnap` is a `[Config]` command); `GestureOwner` keeps no snap state any more. Ribbon toggles can read `BimConfig::entries`. New unit test in `🎮️commands/🧲️toggle-snap`. This replaces any earlier statement that the toggle lives per instance.

## Second follow-up (gaps)

- 3D drag of tall elements: any press the host sends under Select that hits no handle drags the selection from that point (no snapping of the reference, Shift keeps one axis); a single opening slides by the same difference.
- Typed values while dragging: railing, ramp, MEP and stair-foot points take length and angle from where they stood; the stair direction takes an angle; a column end takes the height. Walls take height and base offset (Tab after length and angle).
- Column base and top in 3D: built without a framework change. A vertical working plane alone does not work (the press is cast before the plane can change), so the guest reads the height from the camera and the floor point (`Eye`). Above the horizon the host sends no point, so a drag cannot go there. Tilted columns use the plumb position. The upright preview needs one arm in the world window (`Mark::heights`), sent to scene-cache.
- Commands: `gestureBack` (Backspace while running), build_tool `corner`, `match`, `draw-section`, `draw-elevation` with open-after-create, `Preview::running`.
- Inference: gestures and the canvas pick fallback use `with_document_demand` (`demand_of`).
- Oracle: `G/🎯️select/🧪️tests/📐️oracle/🔣️.json` checked against kurbo (new dev-dependency of the gesture test package): perpendicular and extension snap, edge drag, mirror, camera height.
- Unverified: nothing compiled or tested.

## Tab target

`gestures::overlay::tab_cycles(snapshot, selected, utility, preview)`: running, a selected opening, an armed door, window or opening tool with walls, component with more than one family, route. The plan, section and sheet overlays publish `meta:gesture` with `gesture` and `gestureCycle` (`kit::gesture_record`); section and sheet only while running. Table: `G/🎯️select/🧪️tests/🔁️tab/🔣️.json`. The component tool now settles its family before cycling, so a library selection no longer undoes an early Tab.

Host Tab rule: Shift+Tab leaves the canvas, so `gesturePrevious` moved to Alt+Shift+N. Escape under an idle Select deselects, which clears the Tab target.
gestureNext and gesturePrevious empty the kept entry line even when they lock nothing (both now write the Presence lane).
Hidden-selection refusal: cursor* and engagement* are exempt (review finding).

## Merge read with groups and views

Read, not compiled. One order per key (table `G/🎯️select/🧪️tests/🎚️keys/🔣️.json` for Escape, `👪️groups` for double click):

- Escape: typed lock, then the gesture in progress, then (Select: leave group, then deselect; other tools: arm Select).
- Double click, plan with Select: section or elevation marker or detail frame, then enter the group of the element under it, else finish the gesture. No "edit note" double click exists.
- Typed line: the running gesture's own value (column end, storey height in a section), then the selected opening's distance (idle or sliding only), then the anchor point or length.

Fixed: a number typed while a storey top was dragged in a section could move a selected opening; marquee group expansion now uses `grouped` (indexed) instead of a member scan per hit. Pointer moves do no group scan; `resolve_selection` builds the member index once per command when groups exist. Nothing timed.

## Edit text in place (`edit-text-1222.patch`, not applied)

Apply from the repo root with the first compile fixes (`git apply --check` passed when written; nothing compiled). Double click order with Select: marker or detail, text, enter group, finish. Sheet windows too (viewport drawings). Enter or a press elsewhere writes one row, Escape or an empty or unchanged line writes nothing. Dimensions: only a locked one opens (its lock value, check only; no dimension drives geometry today), else `bim.tool.dimension-measures`. Tags: Name and Number edit the element, Type and Size refuse (`bim.tool.text-derived`).

Host contract (needed, not in the patch): the canvas meta layer carries `{"id":"meta:text-edit","role":"meta","textEdit":{"x","y","text","multiline","name"}}` (canvas coordinates) while editing. The shell shows the window's existing entry field there, with `text` as value and selected, `name` as its accessible name, focused; Shift+Enter breaks the line when `multiline`; Enter sends `engagementSubmit`, Escape `canvasEscape`, typing `engagementInput`; the field is restored when the record is gone. A double tap must send `canvasDoubleClick`.

## Picking in section and elevation windows: `section-pick-1222.patch`

Not applied, not compiled, not run. `git apply --check` passes on the live tree (which already holds `context-pick-1222.patch`).

- Click, shift/ctrl click, selection box (both directions), groups, double click and context menu work on the drawing of the view. The 2D host sends no hover for BIM windows, so the select tool draws a dashed outline itself from idle pointer moves, in plan and section; hover set in panels or 3D also lights the section. Delete, duplicate, paste and properties act on that selection.
- Order under the pointer: cut solid, then nearest visible edge or cut outline within reach, then filled body in view (nearest first). Inside a cut room the room wins over walls, slabs, roofs and ceilings behind it; these are picked at their edges.
- Spaces (sections only) and unfilled openings have no linework; they are pickable and highlighted from the model.
- Index: one spatial grid per model revision, view, hide/isolate list, design options and worksets.
- A storey top line still drags the storey height; a click on it without a drag picks what lies there.
- Context menu (new, the BIM editor had none): duplicate, paste in place, delete in plan, section and 3D windows; sheet windows say that they select viewports and notes only (EN, DE).
- There is no locked state for elements in the BIM model, so there is nothing to respect beyond hidden (window lists, view filters, design options, worksets).
- Tests: `📐️section/🎯️pick/🧪️tests/🔬️unit` (table), three cases in the select tool tests.
- Open (not new, affects plan and 3D too): delete and duplicate drop only what the window's hide and isolate lists hide. Elements selected elsewhere that a design option, workset or view category hides in the window are still acted on.

## Window transient: overtaken publications merge

Changed in `~/.frz/bim` and live, not compiled, no test run.

- `E/🫧️transient`: two new fields `stepGeneration`, `entryGeneration` beside `pointerGeneration` (Rust, JSON schema, GraphQL, proto, TS). `stamped` marks the parts an execution wrote with its order, `over` merges a publication onto the window's current root.
- `E/🫧️transient/📢️publication`: own owners with a merging preparation task (pattern of the writer plugin) in place of the whole-root transfer. The mutation and its wire form are unchanged.
- `E/🧵️gestures`: `GestureOwner::tick` numbers publications in execution order. A press, release, key or typed line always publishes, so an Escape is not lost when it looks like nothing changed.
- `E/🗃️io-and-retained-commands` stamps the emission, `BimDispatchCtx` has `stepped`.
- Parts: steps (gesture stage, entered group, edited text), entry line, preview (marks, running). A move never writes the step or entry part.
- Stale computation: committed points and typed locks live in the tool session in execution order, so no point is computed from an old step. An older preview cannot land over a newer one, so the preview does not need to name its step.
- Needs 1223d (publication restarts on the current root). Without it an overtaken publication is dropped as before.
- Tests in `E/🫧️transient/🧪️tests`: click, moves, typed length, Escape in every landing order; two windows. They exercise `stamped` and `over`, not the store publication itself.

### Round 31 follow-up (both trees, not compiled)

- Escape, Enter, typed submit and arming a tool end the entry line with a stamp even where it looks unchanged (`BimDispatchCtx::end_entry`).
- Arming a tool drops gesture and ghost (`drop_ghost`); the arm commands' lanes in `E/🦀️.rs` are `[WindowTransient, Presence]` instead of `[HostOnly]`. Escape at stage 0 clears the preview.
- Outside gestures and open: leaving the window sends the guest no command, so the ghost stays (needs the shell / host input); a tool switched by the host's `setActiveUtility` without an arm command writes nothing either; undo is a framework command and does not touch window state.

### Final-review fixes (both trees, not compiled)

- Schedule and family windows publish no window state (`transient::holds`), so arm, Escape, Enter and submit no longer fail there with `window-transient.kind-unknown`.
- A window can only publish its own state, so a tool change hides the ghosts of the other windows at render: `GestureOwner::drop_ghosts` and `BimWindowTransient::shown` (one edit in `E/🖥️play-app`).
- `canvasCommitDraft` declares the Presence lane it now writes.
- `E/🧪️tests` runs arm, Escape, Enter and submit on every window kind of the manifest. Not covered: whether the host re-renders the plan right after a tool is armed from another window.
- `gestures-window-kind.patch` is already applied to `~/.frz/bim`.

### 1223d second pass (both trees, not compiled)

- Carried the wall-edge pick (`pick`, `PlanPick::at`, its test) from the live plan window to `~/.frz/bim`.
- A click that reaches no line, edge or handle picks the smallest element whose closed plan lines hold the point (`PlanPick::areas`, `ToolContext::pick_areas`, `under` in the select tool); a repeated click goes down the stack. Hover shows the same. A drag from there stays a box and moves nothing. Plan windows only.
- Not done: Tab does not cycle (no element cycling exists today), and no "select by area" option (none exists today). A slab the plane cuts is a filled region and is still dragged directly, as before.

## Typed line without a tool, plan framing (browser findings 51, 52)

Patch `gestures-typed-line-1223.patch` against live, apply with `patch -p1` from the repo root. Not compiled or run.

- 51: with no tool active and nothing dragged, a non-empty typed line that the select tool has no use for is refused with `bim.tool.none-active` (EN/DE); the field keeps the text. Opening distances, column and storey heights and drag lengths are still taken. Schedule and family windows have no drawing surface and are unchanged.
- 52: the trigger is in BIM, not the shell. `plan_body` published `Canvas2dScene.framing` whenever the window was not `framed`; the shell (`Canvas2dHost/🗂️layers-session`, `syncFraming`) applies any framing whose revision it has not applied yet, so the first wall of a new model fitted the view and dispatched `setCamera`. Framing is now withheld while a tool is armed, while a gesture runs, and for the rest of the session once the author has pressed, keyed or typed in that window (`GestureOwner::work`). Opening a document still frames it.
- Section and 3D follow the same hold (second round, same patch). Plan, section and 3D are held while a tool is armed, a gesture runs, or the author has worked in the window on the view it shows (`GestureOwner::worked`, bound to the framing revision, so another view or storey frames again). A held, unnavigated 3D window repaints the camera it painted last (`GestureOwner::overview`).
- 3D opening: the scene's fit record now carries `boundsMin`/`boundsMax` of the visible solids. Without them `WorldAutoFit` measures whatever meshes are mounted when it first runs; with paged meshes that is the likely cause of the one-wall-fills-the-view and beside-the-IFC-model findings (not reproduced).
- The patch applies cleanly by dry run to live and to `~/.frz/bim-1223e`.
