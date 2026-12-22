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
