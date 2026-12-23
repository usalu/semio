# building-area interactions (2026-12-22)

Tools: `placeSlab`, `placeCeiling`, `placeRoof`, `placeStair`, `placeFoundation`, `placeColumn` (`aec.building`), `placeMushroomColumn`, `placeConcreteWall` (`aec.building.concrete`). Ids and shortcut keys unchanged. The JSON files are the source; there is no generator.

## States, keys, live values

| Tool | States (besides idle, committed) | Keys | Live values |
|---|---|---|---|
| Slab | first_corner, edge_end, sizing | Tab j s f u x | length/width, edge angle, thickness, area, perimeter, volume, weight, top, underside, short side / thickness |
| Ceiling | room_corner, sizing (context `laying`) | h s m f u x | clear height, plenum, area, trim, module, panels, full, cut, border panel X/Y, grid lines |
| Roof | footprint_corner, footprint_opposite, eaves (context `pitching`) | m r o f u x | pitch, slope, eave, eave edge, ridge, overhang, surface, plan area |
| Stair | bottom_step, flight (context `widening`) | Tab [ ] a f u x | risers, treads, R, G, 2R+G, pitch, rise, width, first flight, run, plan area |
| Foundation | drawing (context `form`, `points`) | m q p d f u x | thickness, depth, area, volume, pressure, allowable load, line length, line load |
| Column | locate, grid_span | Tab s r l [ ] f u x | count, section, height, rotation, area, volume, slenderness |
| Mushroom column | axis, capital | s [ ] f u x | shaft, capital, ratio, cap depth, steps, step projection, volume, slenderness, punching perimeter |
| Concrete wall | first_axis_point, tracing, pouring | s j o c f u x | segments, length, thickness, height, volume, formwork, weight, height / thickness |

Keys follow the contract's shared table (`s` also starts a tool from `idle`): `m`/`Tab` steps the mode, `[` `]` fewer and more (column: `[` is fewer, wider bays), `s` section, thickness or panel module, `j` slab reference side, `r` ridge direction and `o` shed fall in the roof, `q` square pad. No digit is a key. Ceiling grid origin cycles with `m` (centred, corner, picked); the mushroom capital steps with `[` `]` (1 to 3). `placeRoof` and `placeFoundation` are rendered at line width 800 (the others at 600) to keep the files small.

All rule checks are guidance, not code compliance.

## Design points

- Context holds picked points, locks and options; every derived value is a named definition. No `raise`.
- Wall and strip footing keep finished parts in `placed` and their segment frames in `frames`; a pointer move builds only the active part. Option changes rebuild `placed` from `frames`.
- Frequent context paths are definitions of their own (`startEast`, `pointerNorth`, ...) to keep the files small.
- Each state has one prompt label, because the engine's prompt lookup takes the first `prompt` label of a state.

## Size and cost

Nodes per pointer move are event plus display, maximum (mean) over the scripts.

| Tool | Before KB | After bytes | Before nodes | After nodes |
|---|---|---|---|---|
| Slab | 245 | 46598 | 290 (195) | 268 (132) |
| Ceiling | 377 | 56428 | 1746 (1096) | 1127 (339) |
| Roof | 491 | 60777 | 624 (477) | 576 (245) |
| Stair | 339 | 58621 | 1095 (827) | 595 (321) |
| Foundation | 480 | 60155 | 520 (399) | 315 (257) |
| Column | 224 | 54607 | 839 (464) | 526 (295) |
| Mushroom column | 163 | 49567 | 484 (434) | 457 (399) |
| Concrete wall | 184 | 55352 | 404 (240) | 264 (158) |

Stair treads are one short sequence over precomputed corners and steps; ceiling grid lines step from a first line through a zigzag list.

## Checks

- `python3 -I simulate-interaction.py --check` on the 8 files: 8 pass, 0 errors, 0 warnings.
- `python3 -I interaction-scripts/building-area-roof-oracle.py`: two gables and one shed match closed-form ridge and eave levels, sloped area and volume; gable halves meet at the ridge.
- `sh interaction-scripts/building-area-run.sh`: 26 scripts, exit 0; non-cancel scripts commit with preview equal to the committed parts.
- `python3 -I interaction-scripts/building-area-oracle.py`: 17 fixture rows, 0 failures.
- `commit-geometry/🐍️.py --check`: exit 0.

## Changed with the restructure

- Merged states: ceiling, roof (eaves and pitch), stair (run and width), foundation (pad, strip, raft), slab (rectangle and rotated sizing).
- Merged states share one prompt that names both steps.
- Foundation no longer draws the raft's building outline or a separate centre and cursor point. All readout rows and error notes are present.

## Second vocabulary step

- Sheared roof parts have vertical thickness 0.25; the readout says so and gives the volume.
- `when` on the two rows of roof (`isSettingEave`, `isPitching`) and foundation (`isSlabFooting`, `isStripFooting`).

## Not verified

- Nothing ran in Rust or in the app. The updated Rust test `building_column_preview_follows_the_asset_display_block` was not run.
- The two TypeScript construction test files were edited; `repo test-file` ended with exit 75 (not run) for both.
- Engine support for definitions, `rise`, `when`, `scene.host` level detection in the column.

## Formula review fixes (2026-12-22)

- Concrete wall: wall side and mitre rule shared with `placeWall` (body left of the drawing direction for `left`; `k = tan(turn/2)`, parts carry `mitre`). Closed 4 x 3, t 0.3, h 2.75: 10.56 m³ left, 12.54 m³ right, 11.55 m³ centred. Finished segments are now recomputed from the frames on each move (`mitredWalls`). Runtimes without `mitre` draw unmitred boxes; the figures are exact either way.
- Ceiling: both border panels per direction (narrower and other; an exact fit is a full module), sliver note below half a module.
- Slab: the second point of the rotated mode is flattened to the first point's level.
- Mushroom column: `a =` instead of the diameter sign.
- Stair: a missed step-rule comfort band is a warning; the riser, going and width limits that block placement stay errors. Labels name DIN 18065 and say limits vary by country.
- Column slenderness (both column tools), agreed with energy-structure: good ≤ 25, neutral ≤ 70, warning ≤ 140, error above; basis in the label.
- Ceiling clear height and founding depth labels say they depend on the country.
- Fixtures: 4 rows added to the figure table, 1 closed concrete wall row in interaction-commits (and `mitre` on the open left-justified one).
- Review script after the fixes: 380 pass, 32 fail, none in these eight tools (door, the energy and structure tools, fillet).

## Storey height, limits and wall cost (2026-12-22, second round)

- Ceiling: storey height = typed (`set.storeyHeight`, key `t` presets), else a slab above the first corner, else a wall beside it, else 3.0 m. Floor build-up = typed (`set.floorDepth`, key `d`), else that slab's thickness, else 0.25 m. A plenum under 20 cm is a warning naming the missing centimetres; only a ceiling above the next floor level is refused. `set.level`, `grid.centre`, `grid.corner`, `grid.pick` are removed (size budget; `m` cycles the grid origin).
- Placement limits widened to geometric ones in all eight tools; the former limits stay as warnings where there is guidance (stair riser, going, width; ceiling clear height; founding depth). Kept: slenderness above 140 (columns, shared band) and wall height/thickness above 40.
- Concrete wall evaluation (simulator nodes, event / display), 3 / 20 / 100 segments:

| Move | Before | After |
|---|---|---|
| tracing | 11/497, 11/1755, 11/7675 | 11/365 at all three |
| pouring, same snapped height | 260, 1518, 7438 / 161 | 24 / 161 at all three |
| pouring, new height step | 260, 1518, 7438 / 161 | 298, 1624, 7864 / 161 (every part's height changes) |

## Third round (2026-12-22): storey pick, pour step, grid origin, pointer axis, legacy actions

- Ceiling: only a typed storey height refuses. A wall top counts only between 2.4 and 6 m above the floor; a conflict with a slab, wall or the 3.0 m default is a warning naming the source, with the source element highlighted. (Slab picking by footprint came in the fifth round.)
- Ceiling: `m` shows the origin by name (centred, corner, free pick) in the readout; free pick places at the clicked point. For the size budget the footprint outline (the preview part shows it), the under-2.10 m note (row tone stays) and the fallbacks that flagged a refused storey or floor value are gone; slab and wall share one note.
- Concrete wall: a height step restretches the stored footprints (nodes per move at 3 / 20 / 100 segments: 128 / 570 / 2650, before 298 / 1624 / 7864; same snapped height 24). Drawing: 11 / 359 at all three. A single common `height` for parts is requested in the contract.
- `pointerAxis` on placeRoof `eaves` and placeConcreteWall `pouring`, the only states of these eight tools that drag along a vertical axis; column, slab, stair, foundation and ceiling heights are typed, cycled or taken from the scene. The >0.5 m drag thresholds are replaced by >= 0.05 m (wall) and >= 0.1 m (eave).
- Removed `placeConcreteWallFrom2PointsAndHeight` and `placeMushroomColumnFrom2PointsAndHeight`: assets, typology action lists, structure extension registrations.

## Fourth round (2026-12-22): budget raised to 81920 bytes

- Ceiling: restored the floor footprint outline, the under-2.10 m warning, separate slab and wall source notes, and refusal messages per input (clear height, sides, storey/floor). `set.level` stays removed: it only typed the storey height, which `set.storeyHeight` does.
- Foundation: restored the raft's building outline and the cursor, anchor and centre points; the shared `drawing` prompt spells out pad, strip and raft.
- Slab: the sizing prompt names the three-point width drag again. Concrete wall: warning below 0.10 m thickness.
- Roof, stair, column, mushroom column: no display item, readout row or note was missing against the first version's simulator output.
- Sizes (compact JSON): ceiling 67447, concrete wall 62164, foundation 59135, roof 57687, stair 55148, column 50374, mushroom 45985, slab 43866. The node counts in the table above predate this round.
- Checks: `--check` 8 pass, 0 errors, 0 warnings; 26 scripts exit 0; fixture oracle 18 cases, 0 failures; roof oracle ok.

## Fifth round (2026-12-22): level picks by footprint

- Ceiling storey and column height read slabs with `by: "footprint"` (0.3 m tolerance) and `above: floor + 1.5 m`: the lowest slab over the room, wherever on its area the click is; floor slabs and platforms are skipped.
- Ceiling wall pick: `by: "footprint"` with `below: floor`, so the wall standing on this floor wins over one underneath.
- `below` could not express "lowest slab above" (a floor slab would always win), so `above` was asked of building-linear and added to simulator, schema, TypeScript and Rust. The footprint request is removed from the contract.
- Fixtures: 4 rows in the figure table (off-centre slab and two overlapping levels, ceiling and column). `--check` 8 pass, 0 errors, 0 warnings; 26 scripts exit 0. No Rust or TypeScript build has run.

## Sixth round (2026-12-22): prompts per mode, common pour height

- Each mode now has its own prompt (English and German) as `role: "prompt"` labels with `when`, the unguarded default last: slab (rectangle, three points), ceiling (sizing, centred, corner, free pick), roof (flat, shed, gable; eave and pitch), stair (straight, half-turn, width), foundation (pad, strip, raft; before and after the first click), column (single, grid), concrete wall tracing (free, 45 degrees). Mushroom column has no modes.
- Concrete wall: `parts` items and `construct.parts` take the common `height`; `raisedWalls` and the guard `heightChanged` are gone.
- Evaluations per pour-height move (event / display), 3 / 20 / 100 segments:

| Move | Before | After |
|---|---|---|
| new height step | 128, 570, 2650 / 161 | 21 / 162 at all three |
| same height step | 24 / 161 | 21 / 162 at all three |

- Tests: 4 rows added through `🐍️oracle.py` (pour volume and committed preview), `interaction-scripts/building-area-prompts.py` (32 prompt cases in both languages; the figure table cannot assert prompt text). `building-area-oracle.py` applies the commit's common height.
- No Rust or TypeScript build or test has run.

## Seventh round (2026-12-22): round column section

- `placeColumn`: `context.section` square, rectangular or round. `s` steps it (`mode.section`, same names as `constructReinforcedConcreteColumn`); size presets moved to `p`. `set.diameter` (offered by label when round) sets the width and switches to round; `set.depth` switches to rectangular. Initial section square 0.30; rectangular depth 0.50.
- Round: area pi d²/4, volume area x height x count, slenderness 4h/d; rectangular and square h sqrt(12) / smaller side. Rotation readout and marker are hidden. Parts carry `shape: "cylinder"`; the commit adds `sectionShape`.
- The round part request is in the contract under Requests; oracle supports it. The Rust source reads `shape` for preview and commit; TypeScript support was not found in its source. No Rust or TypeScript build has run.
- Tests: rows added through `🐍️oracle.py` (section, volume, slenderness, preview and committed volume); `--check` 595 figures in 218 cases; `building-area-column-round.json`; 27 scripts exit 0.
- `building-area-oracle.py` reads column boxes by corner origin, as the shared commit fixture now does, and ignores a null `shape`.
