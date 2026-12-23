# building-linear: wall, door, window, railing, beam (2026-12-22)

Assets: `B/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/{🛡️placeWall,🚪️placeDoor,🪟️placeWindow,🚧️placeRailing,🪵️placeBeam}.json`. File names, ids and shortcut keys (w, d, i, g, m); transition keys follow the contract's "Keys" table are unchanged.
The JSON is the source; no generator exists. Shared values are named in `definitions`; local boxes are `[origin, extent]` pairs turned into the wall or segment frame with `rotateZ`. Event scripts, scenes and runner: `interaction-scripts/building-linear-*`; `sh building-linear-run.sh [name]`.

## Tools

| Tool | States | Keys and typed values | Live values |
|---|---|---|---|
| Wall | idle, first_point, drawing, committed | j justification, t thickness, h height, a angle snap, u undo point, c close, f/right click finish, x cancel; `set.length` (bare number), `set.thickness`, `set.height` | segment length (dimension), turn angle, segment/total length, segments, face area, volume, thickness per justification, height, height/thickness |
| Door | idle, aim, orient, committed | w width, h height, j hinge side, r swing direction, u back, f place, x; `set.width` (bare number in aim), `set.offset` (bare number in orient), `set.height` | distance to both wall ends and width (dimensions), swing sector, opening/clear width, height, wall above, wall length, leaf and sweep area |
| Window | idle, aim, sill, committed | w, h, p sill preset, [ and ] fewer and more panes (1 to 8), u, f, x; `set.width` (bare in aim), `set.sill` (bare in sill), `set.offset`, `set.height`, `set.divisions`; vertical pointer sets the sill | end distances, width, sill and height dimensions, head height, panes, pane width, glazing area, window-to-wall ratio |
| Railing | idle, start_post, path, committed | m use (floor 1.0 / stair 0.9 / high 1.1), i infill (balusters / panel / rails), h height, p post spacing, a, u, c, f, x; `set.length` (bare), `set.height`, `set.spacing` | segment and total length, post count, bay width, baluster clear gap, panel area, height against usual minimum |
| Beam | idle, first_bearing, second_bearing, committed | s section preset, e elevation, a, u, f, x; `set.level`, `set.length` (bare), `set.width`, `set.depth`, `set.elevation` | span and depth dimensions, direction angle, span/depth with tone, usual depth, section, volume, mass, top, floor level, clear height above floor |

All rule values are guidance, worded as such. Tones: wall height/thickness above 27, sill under 0.8 m, ratio above 0.4, clear door width under 0.8 m, railing below the usual minimum, l/h above 15 (concrete) or 17 (timber) give `warning`; only geometry that cannot be built blocks.

## Commits
- Wall, railing, beam: `construct.parts` with `parts`, `typology`, `attributes` (beam: `material`).
- Door, window: `construct.hosted` with `hostId`, `openings`, `parts`, `typology`, `attributes` (`opening`).

## Choices
- Angle snap default is soft: 45° multiples within 3°, so other angles stay exact. `o` cycles soft, ortho, free.
- Wall justification names the face of the wall that lies on the drawn line.
- Beam snaps to columns with `scene.host` (column axis centre, `base + height` as top), because `scene.snap` candidates lie at object base level.
- Door and window fix the position with the first click (or `set.offset`) and then ask for what is specific: door hinge and swing by pointer side, window sill height.

## Named definitions rewrite (2026-12-22)

Bytes are the old file as stored against the new compact JSON, which is what the 61440 budget measures. Files are laid out with `format-interactions.py`.

| Tool | Bytes before | Compact bytes now | Nodes per move, max | Nodes per move, mean |
|---|---|---|---|---|
| Wall | 143006 | 41867 | 486 -> 369 | 313 -> 257 |
| Door | 628409 | 48097 | 1617 -> 1022 | 1426 -> 882 |
| Window | 714236 | 50551 | 2264 -> 756 | 1781 -> 591 |
| Railing | 318297 | 61422 | 4351 -> 3149 | 1722 -> 1196 |
| Beam | 270209 | 47066 | 855 -> 307 | 482 -> 193 |

Node counts were measured before the key changes and the last railing trim.

Railing cache: `context.built` holds the parts of placed segments. A move builds only the active segment. A setting key or undo clears `built`; the `cacheOutdated` test makes the definitions rebuild it in the same pass, and the next move stores it again.

The JSON was converted with a one-time script, its definition names were then chosen by hand, and the converter was deleted.

Compared with the previous JSON over all nine event scripts (states, displayed values, parts, commits):
- Door, window, beam: identical.
- Wall and railing: total length, area, volume (and railing panel area) now appear with exactly two placed points; before, `polygonPerimeter` returned null and hid them.
- Railing: the preview no longer draws a second post on top of the start post while the cursor closes the loop; the committed parts are listed in another order (end post last).
- Otherwise only `-0` against `0` in coordinates.
- Seven extra railing cases (setting key or undo directly before click, typed length, confirm or close) commit the same boxes as before.

## Keys
Applied after the comparison above: `confirm` is keyed `f` (Enter still confirms because the Rust editor turns an empty submit into `confirm`; read, not run), hinge `j`, swing `r`, beam section `s`, angle snap `a`. Window panes changed behaviour: `d` cycled 1 to 4; now `[` and `]` step down and up within 1 to 8 (events `mode.fewerPanes`, `mode.morePanes`). Event scripts were updated.

## Verified
- `simulate-interaction.py --check`: all five pass, 0 errors, 0 warnings.
- After the last railing trim, eight railing cases match an independent Python geometry reference box for box, with preview equal to commit.
- All nine event scripts commit; preview parts equal committed parts.
- `validate-interaction-schema.mjs`: 63 valid, 0 invalid. Unique-keys and commit-geometry oracles pass.

## Not verified
- Nothing ran in the Rust engine or in cargo; the 1 ms budget is not measured.
- No TypeScript or Rust test ran after the rewrite (the coordinator cancelled the queued runs and stopped agent test runs). Please run:
  - `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧪️tests/🧪️semio-tech-cad-js-module-aec-building/🟦️.ts`
  - `B/✏️editor/⚙️engine/🗿️artifact/🧪️tests/🧪️core-interactions/🗂️registries/📜️docs/🟦️.ts`
  - `✏️s/🔌️plugins/📐️cad/⚙️engine/🏗️construction/🧪️tests/🔬️unit/🏘️aec-building-oracle/🟦️.test.ts`
  - Rust: `B/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` and the interaction-commits fixture test.
- Door and window fixture rows assume `construct.hosted` yields a `replace` outcome.
- Height drag in the window sill state depends on the runtime sending a pointer point with height.

## Old `...From2PointsAndHeight` actions
- Removed for Beam and Railing: asset file, typology entry, TypeScript kernel command; the aec-building module test now names Wall, Door, Window and Slab.
- Kept for Wall, Door, Window: it is each typology's only action, the registry test `every typology ships construct kit or legacy create interactions` requires at least one, and the repo library fixtures `cad-draw-live-bindings` and `cad-draw-path-projection` name the three files.
- Now unused: `barOfSection` in `⚙️engine/🏗️construction/🟦️.ts`, and the two removed ids in the commit branch of `🕹️interaction/🦀️.rs` (the branch still serves `curve.line`).

## Limits
- Railing segments are boxes that end at the vertices. Wall parts carry `mitre`; until the runtimes read it (Requests) they show unmitred boxes, while the figures are exact.
- Door and window do not know other openings in the same wall, so overlaps between openings are not warned.

## Formula review fixes (2026-12-22)
- Wall: "left" means the body lies left of the drawing direction, as in `placeConcreteWall`. Corners are mitred: `k = cross(u,v).z / (1 + dot(u,v))` (0 at open ends and for folds with `dot <= -0.85`), part `mitre = [t*k0, -t*k1]`. Volume and face area use the mitred centre line (closed 4 x 3, t 0.3, h 3: 11.52 left, 13.68 right for counter-clockwise, 12.6 centred). A segment too short for its corners shows an error and blocks finish.
- Beam: `floorLevel` (the base of the column picked at the first bearing, else 0, or typed `set.level`); clear height = top - depth - floor level. A free click on an upper storey keeps level 0 until typed.
- Railing: panel area is `(length - 0.07 * bays) * (height - 0.25)`, equal to the panel parts.
- Window: head label "Höhe Sturzunterkante"; sill below 0.85 m warning, 0.85 to 1.00 m neutral with the country and fall height note, from 1.00 m good.
- Door: default width 1.135 m (clear 1.015 m); the clear width row says that the 0.90 m barrier-free value varies by country.
- Cases added to `interaction-spec/🧪️tests/🧫️fixtures/🔢️figures` (oracle and JSON): wall open corner left and right, beam on columns of an upper storey; door values updated.
- `interaction-formula-review.py` still expects the old door default (width 1.01, clear 0.89); those four lines fail on purpose.

## Incremental evaluation, beam level, pointer axis, legacy actions

### Expression nodes per pointer move (event + display)
| Tool | 3 segments | 20 | 100 |
|---|---|---|---|
| placeWall before | 1050 | 3923 | 17443 |
| placeWall now | 692 | 692 | 692 |
| placeRailing before | 1618 | 2081 | 3681 |
| placeRailing now | 1280 | 1280 | 1280 |

- Pattern: `context.cache` holds the finished parts and sums and is rebuilt only when a point or a setting changes. A wall click costs up to 482 event nodes (before 95).
- placeRailing: `start_post` is merged into `path` (states idle, path, committed). Size 61433 -> 57744 bytes, clear definition names and the full warning text restored.

### placeBeam floor level
- Order: base of a column under the pointer, else wall base, else slab top, else unknown.
- Overlapping levels: `scene.host` with `by: footprint` and `below: beam underside` takes the highest base at or under the beam, else the lowest above it.
- A top typed with `set.elevation` or picked from a column top stays put when the level changes; cycled usual tops count from the floor level.
- Unknown: rows `floor-assumed` and `headroom-assumed` name ground 0; `set.level` overrides.
- New vocabulary (`by`, `below`) is in the simulator, schema, TypeScript and Rust; no Rust or TypeScript build has run.

### Pointer axis
- Only placeWindow state `sill` drags along an axis; it declares `pointerAxis` at the opening centre. The dead-zone guard that ignored ground points is removed.
- Wall height, railing height and beam level are typed or cycled, not dragged.

### Legacy actions
- Removed the nine `aec.building` `From2PointsAndHeight` assets, their typology entries and registrations, the `aec-building-oracle` test (it only compared those commands), three tests that called them and the dead branch in the brepjs test kernel.
- Languages check: 57 actions, 0 defects.
- Resealed: `regenerate-cad-projection-fixtures.py --write` rebuilt the projection golden, live bindings, registration figures and the pinned numbers of the suite (279 sources: 186 kept, 43 dropped, 93 added). No tool writes the golden, so this script mirrors `semanticPathProjectionAuthority`; the suite checks it against the real function.
- The registration digest of the golden already differed from the committed golden before this ticket.
- Removed `constructBoxFromPoints`, `linearPrismOfThickness`, `barOfSection` and the tests of the first.

## Third-party coverage of the removed aec-building-oracle test
The removed test compared the two-point commands against the commit fixture through a recording mock, without a third-party library.
The replacement in the richness suite replays every commit case through the TypeScript runtime and compares with `three`:

| Tool | Cases | Compared |
|---|---|---|
| placeWall | 4 | corners |
| placeConcreteWall | 3 | corners incl. mitres |
| placeSlab | 3 | corners |
| placeCeiling | 2 | corners |
| placeRoof | 2 | corners |
| placeStair | 2 | corners |
| placeColumn | 2 | corners |
| placeMushroomColumn | 1 | corners |
| placeFoundation | 3 | corners |
| placeBeam | 4 | corners |
| placeRailing | 4 | corners |
| placeDoor | 4 | bounds of the cut wall and parts |
| placeWindow | 4 | bounds |
| constructExternalWall, constructHull, constructRoof | 4 each | corners |
| constructWindows | 4 | bounds |
| constructLineElement, constructSolidElement, constructSurfaceElement | 4 each | corners |
| constructOneWayReinforcedConcreteSlab, ReinforcedConcreteColumn, ReinforcedConcreteExternalWall, ReinforcedConcreteInternalWall | 4 each | corners |

Opening volumes of hosted cuts stay covered by the `construct-commits` cases (three).

## Command to run when builds are allowed
From the checkout root. The first file verifies the resealed fixtures.

```sh
repo test-file \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🎨️artifact-path-projection/🟦️.ts" \
  "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🟦️.ts" \
  "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🟦️.ts" \
  "✏️s/🔌️plugins/📐️cad/⚙️engine/🏗️construction/🧪️tests/🔬️unit/🟦️.ts" \
  "✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧪️tests/🧪️semio-tech-cad-js-module-aec-building/🟦️.ts" \
  "✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧱️brepjs/🧪️tests/🧪️semio-tech-cad-js-brepjs/🟦️.ts" \
  "✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🟦️.ts" \
  "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧲️richness/🦀️.rs" \
  "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧾️commits/🦀️.rs"
```

## Existing openings, prompts per mode, common wall height (2026-12-22)

- Door and window read `scene.host`'s `openings`. `context.cache` holds `freeIntervals(...)`, keyed by host, wall length, opening count, width, sill and head; a pointer move takes `nearestInterval(cache.free, wanted)` and clamps into it, so it slides past clusters. With nothing free it stays, warns and refuses. A typed distance or a changed size is not moved: it warns and `valid` is false.
- Shown: existing openings as neutral parts, gap dimensions to the neighbouring openings (from the same interval), and their count.
- Vertical ranges count: a window stays above an opening that ends below its sill.
- Prompts: one `label` per mode with `when` (door and window: overlap, does not fit, on wall, no wall; wall and railing: on start, closable, finishable, started). Beam has one prompt per state already.
- Wall: segment boxes have height 1 and the `parts` items and `construct.parts` carry `height`; typing or cycling the height no longer rebuilds the cached segments.
- Cases: `🔢️figures` (region "Existing openings"), positions computed by the oracle from the blocked intervals.
- Checked with the Python simulator, figure oracle and schema only. No Rust or TypeScript test, typecheck or build ran.

## Cost of the free-spot search

Display expression nodes per pointer move with the pointer on an opening, `interaction-scripts/building-linear-measure.py`:

| Openings | Door, candidate search | Door, cached intervals | Window, candidate search | Window, cached intervals |
|---|---|---|---|---|
| 0 | 1030 | 1050 | 713 | 733 |
| 5 | 3862 | 1263 | 3545 | 946 |
| 20 | 33742 | 1893 | 33425 | 1576 |
| 40 | 123632 | 2733 | 123315 | 2416 |

The event adds 32 to 42 nodes. What still grows (42 nodes per opening) is drawing the existing openings. `freeIntervals` runs natively once per key, not per move.
