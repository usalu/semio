# 🔍️ BIM plugin audit: modelling elements and editing tools (read-only)

Scope: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any` (abbreviated **A** below), compared with the frozen tree `~/.frz/bim-1223e` at the same path. No source was edited and no build or git-modifying command was run. Only this report was written.

Method: the utility registry (`✏️editor/🪛️utilities/🦀️.rs`, one row per tool with window kinds, group, hotkey and arming command), the gesture dispatcher (`✏️editor/🧵️gestures/🦀️.rs` `build_tool`), the key tables (manifest `✏️editor/📋️manifest/🦀️.rs` `COMMAND_KEYBINDINGS`, gestures `GESTURE_KEYBINDINGS`, `✏️editor/🎮️commands/🔑️gesture-keys/🦀️.rs`), the command registry (`✏️editor/🦀️.rs`), the entity and mutation schema (`🧬️schema/📸️snapshot/🧱️entities/🏗️construction/🦀️.rs`, `🧬️schema/📸️snapshot/💠️values/🦀️.rs`, `🧬️schema/🧬️mutations/`). "Missing" was checked against English and emoji-folder names and against the frozen tree.

Status key: **WIRED** = exists and reachable from the UI (tool row, hotkey or panel). **UNREACHABLE** = exists but no UI path. **PARTIAL** = exists with a known lack. **MISSING** = no code found.

## Modelling elements

| Capability | Status | Evidence (relative to A) |
|---|---|---|
| Straight wall | WIRED | `✏️editor/🪛️utilities/🦀️.rs` row `wall` (W); `✏️editor/🧵️gestures/🧱️chain/🦀️.rs` `Kind::Wall`; mutation `🧬️schema/🧬️mutations/🧱️create-wall` |
| Curved / arc wall | WIRED | utility `wall-arc` (A); `Chain::Kind::WallArc`; `🦉️wall-geometry` mutation |
| Wall profile edit (sketch outline) | MISSING | `🧬️schema/📸️snapshot/🧱️entities/🏗️construction/🦀️.rs` `Wall` has axis, location, top, joins, base slab; no profile. Only `WallSweep` has a `profile` |
| Stacked (compound by height) wall | MISSING | `WallType` has thickness-layers only (same file). No height-band stacking in schema or editor |
| Wall location line (centre, interior, exterior) | WIRED | `Wall.location: LocationLine`; `🧬️schema/🧬️mutations/🦚️set-wall-location` |
| Wall join / unjoin | WIRED | keys shift+O `joinWalls`, alt+O `unjoinWalls` (`📋️manifest/🦀️.rs`); `🧷️set-wall-end-join` |
| Wall attach to roof / slab | WIRED | shift+R `attachWalls`, `🔗️`-style attach in `🎮️commands/🔗️attach-walls` |
| Corner (trim/extend two walls to a sharp corner) | WIRED | `✏️editor/🧵️gestures/📐️corner/🦀️.rs` |
| Wall split | WIRED | utility `split-wall` (shift+W); `🦈️split-wall` mutation |
| Wall flip | WIRED | shift+F `flipWalls`; `🪞️flip-wall` |
| Wall base slab / base offset / top | WIRED | `🪔️set-wall-base-slab`, `🔽️set-wall-base-offset`, `🔝️set-wall-top` |
| Doors | WIRED | utility `door` (D); `✏️editor/🧵️gestures/🪟️opening/🦀️.rs` Placing(Door); `🛗️create-door-type`, `🔑️set-door-type` |
| Windows | WIRED | utility `window` (N); opening gesture Placing(Window); `🖼️create-window-type`, `🔅️set-window-type` |
| Openings (voids) | WIRED | utility `opening` (O); Placing(Void); `🕳️create-opening`, `🕹️set-opening`, `🛷️move-opening` |
| Door / window flip (swing) | WIRED | Alt+M and Space `gestureMirror` flip openings (`✏️editor/🎮️commands/🔑️gesture-keys/🦀️.rs`) |
| Slab (sketched) | WIRED | utility `slab` (S) → `Area::Slab` (`✏️editor/🧵️gestures/🧩️area/🦀️.rs`); `⬜️create-slab`, `🔷️set-slab-boundary` |
| Slab from walls (auto outline) | WIRED | utility `slab-walls` (shift+S) → `Area::SlabFromWalls` |
| Slab split | WIRED | `🍰️split-slab` |
| Foundations (strip, pad, footing) | MISSING | 0 hits for foundation as element kind. "Foundation Slab" appears only as a slab name in `🖼️assets/🏡️house/` and tests. No utility row. Frozen tree: also none |
| Roof, footprint-based | WIRED | utility `roof` (R) → `Area::Roof`; `🏠️create-roof`, `🏕️set-roof-type`, `🏘️delete-roof` |
| Roof shapes | PARTIAL | `RoofShape` in `🧬️schema/📸️snapshot/💠️values/🦀️.rs` (~line 314): Flat, Shed, Gable, Hip, Mansard. No gambrel, dome, pyramid, butterfly. Shape set via `🏔️set-roof-shape` |
| Ceiling | WIRED | utility `ceiling` (I); `Area::Ceiling`; `🏞️create-ceiling`, `🌄️set-ceiling` |
| Ceiling from space | WIRED | utility `ceiling-space` (shift+I) → `Area::CeilingFromSpace` |
| Stair, straight run | WIRED | utility `stair` (T) → `Point::Kind::Stair` (press foot, drag direction; `✏️editor/🧵️gestures/📍️point/🦀️.rs`); `🧗️create-stair` |
| Stair, L-turn / U-turn / landing / winder | PARTIAL | `StairFlight` has Straight, LTurn, UTurn (`💠️values/🦀️.rs` ~line 353), but the only editor reference is the field codec `✏️editor/🧩️entities/🔤️field-codecs/🦀️.rs`. No gesture or tool option creates a turn flight |
| Ramp | WIRED | utility `ramp` (shift+T) → `Chain::Kind::Ramp`; `🛝️create-ramp`, `🛹️set-ramp` |
| Railing | WIRED | utility `railing` (L) → `Chain::Kind::Railing`; `🛤️create-railing`, `🔧️set-railing` |
| Curtain wall | WIRED | utility `curtain-wall` (U) → `Chain::Kind::CurtainWall`; `🏬️create-curtain-wall` |
| Curtain grid and cells | WIRED | utilities `curtain-grid` (shift+U), `curtain-cell` (alt+U) → `frame::Lines`, `frame::Cell`; `🏧️set-curtain-wall-grid`, `🏨️create-curtain-panel-override` |
| Beam (straight and arc) | WIRED | utilities `beam` (B), `beam-arc` (alt+B) → `Chain::Kind::Beam / BeamArc`; `➖️create-beam`, `🥖️split-beam` |
| Column | WIRED | utility `column` (C) → `Point::Kind::Column`; `🏛️create-column` |
| Column tilt | WIRED | utility `column-tilt` (alt+C) → `frame::Tilt`; `🗽️set-column-tilt` |
| Furniture and components | WIRED | utility `component` (shift+C) → `place::Place`; `🛏️create-component`, `🛁️set-component`; family library panel `📌️panels/🛍️library/🦀️.rs` |
| MEP routing (duct, pipe, tray) | WIRED | utility `route` (shift+M) → `✏️editor/🧵️gestures/🌀️route/🦀️.rs` (Tab changes section kind, Alt+T system, Alt+PageUp/Down elevation); `💧️create-mep-element`, `💨️set-mep-element` |
| MEP fittings (elbow, tee, transition) | MISSING | Only route bends; no fitting kind in schema or editor (grep finds only plan markers, `✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🔖️markers/🦀️.rs`) |
| Terrain / topography / site surface | MISSING | 0 hits for terrain and topography. Only `🌍️create-site` (boundary, elevation, true north) and `🗺️set-site` |
| Grids | WIRED | utility `grid` (G) → `Chain::Kind::Grid`; `🔲️create-grid-line`, `🧭️set-grid-line` |
| Levels / storeys: create | WIRED | `🪜️create-storey`; `✏️editor/🧩️entities/➕️create-rows/🦀️.rs`; `📏️set-storey-height` |
| Levels / storeys: up/down, move | WIRED | alt+ArrowUp/Down `storeyUp/storeyDown`; outliner row actions `✏️editor/📌️panels/🌳️outliner/🦀️.rs`; `🪜️move-storey`, `🎢️set-element-storey` |
| Model lines | MISSING | 0 hits. Only annotation lines (leader, dimension) exist |
| Masses (massing solids) | MISSING | 0 hits for massing. "mass" appears only as material density |
| Spaces and zones | WIRED | utility `space` (P) → `Point::Kind::Space`; `🛋️create-space`, `🗾️create-zone` |
| Persistent dimensions | WIRED | utility `dimension` (shift+D); `↔️create-dimension`, `📌️set-dimension` |
| Temporary (live) dimensions while drawing | PARTIAL | live length readouts in `✏️editor/🧵️gestures/🧱️chain/🦀️.rs`, `📍️point/🦀️.rs`, `🚚️transform/🦀️.rs`. No dimension entity is created during a gesture; the readout is not an annotation |
| Text note, tag, leader | WIRED | utilities `text-note` (shift+N), `tag` (shift+G), `leader` (shift+L) |
| Grouping | WIRED | mod+G `groupSelection`, mod+shift+G `ungroupSelection`; `✏️editor/🎮️commands/👪️groups/🦀️.rs` |
| Hosted opening in wall (window/door placed on wall) | WIRED | `opening::Placing` gesture (`✏️editor/🧵️gestures/🪟️opening/🦀️.rs`) places window, door and void; hosting to a wall was not traced in detail; `🕳️create-opening` |

## Editing tools

| Capability | Status | Evidence (relative to A) |
|---|---|---|
| Move | WIRED | utility `move` (E) → `transform::Transform`; `🚚️move-elements` |
| Copy | WIRED | utility `copy` (K) → `duplicate::Kind::Copy`; `👯️copy-elements`; paste utility mod+V, paste in place mod+shift+V |
| Duplicate | WIRED | mod+D `duplicateSelection` (`📋️manifest/🦀️.rs`) |
| Rotate | WIRED | utility `rotate` (Q); `🎡️rotate-elements`; Alt+R and Alt+Shift+R (15°), Ctrl+Alt+R (quarter turn) |
| Mirror | WIRED | utility `mirror` (shift+K) → `duplicate::Kind::Mirror`; `🔀️mirror-elements` |
| Align | WIRED | utility `align` (Z) → `reshape::Kind::Align`; `📋️align-elements` |
| Trim | WIRED | utility `trim` (X) → `reshape::Kind::Trim`; `🔪️trim-extend-wall` |
| Extend | WIRED | utility `extend` (shift+X) → `reshape::Kind::Extend` |
| Split | WIRED | utility `split` (shift+Z) → `reshape::Kind::Split`; `🍰️split-slab`, `🥖️split-beam` |
| Offset | WIRED | utility `offset` (F) → `reshape::Kind::Offset`; `🧶️offset-wall` |
| Array, linear | WIRED | utility `array` (Y) → `duplicate::Kind::Array`; `💠️array-elements` |
| Array, radial | WIRED | utility `array-radial` (shift+Y) → `duplicate::Kind::ArrayRadial` |
| Fillet (corner radius on walls, lines, beams) | MISSING | 0 hits for fillet. `corner` (shift+Q) only makes a sharp corner by trimming or extending two walls (`📐️corner/🦀️.rs`) |
| Join / unjoin geometry | WIRED | shift+O / alt+O (see Walls above) |
| Match properties | WIRED | utility `match` (shift+P) → `✏️editor/🧵️gestures/🖌️match/🦀️.rs`, `Match` gesture |
| Multi-select (shift, marquee, ctrl) | WIRED | `✏️editor/🧵️gestures/🎯️select/🦀️.rs` (shift-merge, marquee) |
| Multi-edit of properties | WIRED | `✏️editor/🎮️commands/🩹️set-field/🦀️.rs` takes `ids: Vec<String>` and widens targets; properties panel `✏️editor/📌️panels/🔍️properties/🦀️.rs` shows the element selection. Mixed-value display not verified |
| Box select (window and crossing) | WIRED | `🎯️select/🦀️.rs`: marquee left-to-right solid (window), right-to-left dashed (crossing) |
| Select all | WIRED | mod+A `selectPlaced` (`📋️manifest/🦀️.rs`) |
| Select similar (all of the same type) | WIRED | shift+A `selectSimilar`; `🎮️commands/📋️clipboard-actions/🦀️.rs` `SelectSimilar` |
| Hide / isolate | WIRED | H `hideElements`, J `isolateElements`, shift+J `showAllElements`; per-window lists in `🖌️render/🦀️.rs` |
| Pin / lock elements | MISSING | no element pin or lock field or command. `pinned()` in `🧬️schema/🧬️mutations/🌊️cascade/🦀️.rs` only refuses deleting a pinned storey. Dimension `lock` is a check-only value. Frozen tree: only underlay layer lock |
| Snapping kinds | WIRED | `✏️editor/🧵️gestures/🧲️snap/🦀️.rs`: endpoint, intersection, midpoint, opening, perpendicular, grid, edge, face, underlay, extension, orthogonal. Toggles in `✏️editor/🎛️chrome/🦀️.rs`; `🎮️commands/🧲️toggle-snap` |
| Numeric input (typed coordinates) | WIRED | `✏️editor/🧵️gestures/⌨️typed/🦀️.rs`: "keyboard twin of the pointer", entry field, metres and degrees |
| Undo / redo | WIRED | mod+Z `undo`, mod+shift+Z `redo` |
| Keyboard shortcuts | WIRED | `✏️editor/📋️manifest/🦀️.rs` `all_keybindings()` aggregates commands, utilities and gesture keys |
| Context menu | WIRED | `✏️editor/🖥️play-app/🦀️.rs` `window_menu`; selects element under pointer (`🎯️select/🦀️.rs`) |
| Localised labels (EN, DE) | WIRED | `✏️editor/🗣️terminology/` (both languages in label tables) |

## Frozen tree (`~/.frz/bim-1223e`) versus live

Only differences in the BIM any-subset file inventory (11263 live vs 11597 frozen files) and the utility registry:

- **Frozen only, new feature: underlays.** Utilities `calibrate-underlay` (alt+K) and `move-underlay` (alt+V) in `✏️editor/🪛️utilities/🦀️.rs`. Also `✏️editor/🎮️commands/🖇️underlays/`, `✏️editor/🧵️gestures/🖇️underlay/`, `🚪️io/📥️import/🖇️underlay/` (DWG/PDF/picture import), `🖌️render/🖇️underlays/`, `🚪️io/📤️export/🖇️underlays/`, and mutation `set-underlay` (with lock, reorder, opacity, scale). Not in live.
- **Frozen only, other:** a JSON export codec (`🚪️io/📤️export/🧾️json/`) and `🧬️schema/💡️inferences/🕸️model-graph/` plan packages. Not modelling.
- **Live only:** many IO serializers and importers (IFC, BCF, PDF, DWG, DXF, glTF, xlsx). Not modelling.
- Neither tree has foundations, terrain, model lines, masses, fillet, element pin/lock, MEP fittings, or stacked walls.

## Top 15 gaps (by how often an architect needs them)

1. **Pin / lock elements** (MISSING): no way to protect a placed element from move or delete. Used constantly.
2. **Fillet / corner radius** (MISSING): `corner` only makes sharp corners. Common in plans and details.
3. **Wall profile edit** (MISSING): no sketch profile on walls, only on sweeps.
4. **Stacked walls** (MISSING): no height-band stacking for plinth plus upper wall.
5. **Stair turn flights, landings, winders** (PARTIAL/UNREACHABLE): schema has them, no gesture creates them. Only straight runs are placeable.
6. **Roof shapes** (PARTIAL): Flat, Shed, Gable, Hip, Mansard. Gambrel, dome, pyramid, butterfly and others missing.
7. **Foundations** (MISSING): no strip, pad or footing element.
8. **Terrain / topography** (MISSING): no surface, contours or pad.
9. **Underlay import and calibration** (MISSING in live, present in frozen): trace a DWG, PDF or image under the model.
10. **Model lines** (MISSING): 2D detail lines in plan and section.
11. **Masses** (MISSING): massing solids for early design.
12. **MEP fittings** (MISSING): elbow, tee and transition on duct and pipe routes.
13. **Temporary dimensions** (PARTIAL): live readouts only, no dimension entity while drawing.
14. **Mixed-value property display for multi-edit** (unverified): `set-field` takes many ids, but I did not confirm the panel shows mixed values.
15. **Persistent model-level pin/lock by layer or storey** (MISSING): ties to gap 1. Architects lock whole storeys and phases, not just single elements.

Notes: "Fillet" and "pin/lock" were checked in both trees. The `pinned` hit in cascade is a deletion guard for storeys, not a user lock. Stair turn flights were checked for any UI path (only the field codec references them). I did not read `🕹️interaction` or `🎭️modes` in depth; the stair and corner findings rest on the gesture and schema files listed above.
