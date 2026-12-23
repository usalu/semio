# shape-edit: editing tools of spatial.shape (2026-12-22)

Files: `📐️spatial.shape/🕹️interactions` (22 tools). Event scripts: `interaction-scripts/shape-edit-*.json`, run with `sh interaction-scripts/shape-edit-run.sh`.

## Verified with simulate-interaction.py and format-interactions.py
- `--check` on the 22 files: 22 pass, 0 errors, 0 warnings. `format-interactions.py --check`: clean.
- 22 full runs end `committed`; 22 cancel runs end without a commit.
- 34 cases of the interaction-commits fixture for these tools: 33 commit in the replay. The `measure.distance` case does not, because the replay passes bare ids where the Rust harness passes records; the same picks as records commit.

## Common behaviour
`x` cancels in every non-final state, `u` goes back one step, `f` (and Enter) confirms. Prompts, readouts and warnings are en and de.

## Tools
| Tool | States after idle | Keys | Live values | Commit |
|---|---|---|---|---|
| move | select, from, to | q w v n o locks, d distance | x y z, dx dy dz, distance, ghosts, lock axis | `transform.move` targets, from, to |
| copy | select, from, to | as move, t count, `[` `]` | as move, copies, reach, one ghost per copy and target | `transform.copy` targets, from, to, count, spacing |
| rotate | select, centre, reference or angle, second reference | a snap step, k keep original, n angle | angle, step, radius, arc, ghosts | `transform.rotate` targets, center, angle, keepOriginal |
| scale1d | select, origin, reference, target | q w o axis, n factor, d target length | reference, factor, target, axis, ghosts or footprint | `transform.scale1d` targets, origin, axis, factor |
| scale3d | select, origin, reference or factor, target | n factor, d target length | reference, factor, target, volume factor, ghosts | `transform.scale3d` targets, origin, factor |
| mirror | select, line start, line end | a 45 degree lock, k keep original | angle, offset, line, ghosts, on-line warning | `transform.mirror` targets, start, end, keepOriginal |
| booleanUnion, join, explode | one select phase | | count, guard text, result text | `command.finish` |
| booleanDifference, booleanIntersection, trim, split | two select phases | w swap (difference) | count and role per group, same-group warning | `command.finish` |
| fillet, chamfer | first edge, second edge, size | n radius, d distance | edges, size, upper limit, over-limit warning | `command.finish` |
| offsetSurface | face, distance | d distance, r flip, b both sides | distance, area, offset outline | `feature.offsetFaces` faceIds, distance, bothSides |
| extrudeCrv | curves, height, direction | n height, r flip, d direction | curves, height, area, axis | `command.finish` |
| extrudeWire | wire, height | d height, r flip, b both sides | height, direction, area, volume, total | `feature.extrudeWireToSolid` wireId, distance, direction, bothSides |
| length | first, second, ready | | live length, dx dy dz, chain total, picks | `measure.vertexDistance` |
| area, volume | face or solid, ready | | last, running total, picks | `measure.faceArea`, `measure.solidVolume` |
| createAnchor | host, place | | x y z, snap marker | `entity.createAnchor` |

## Size (compact JSON bytes) and evaluated nodes (max event / max display, last run)
move 37874, 45/151. copy 40469, 90/313. rotate 40639, 57/118. scale1d 36922, 27/237. scale3d 28917, 36/119. mirror 31390, 40/173. booleanUnion 6291, 7/27. booleanDifference 15139, 16/54. booleanIntersection 13748, 13/54. fillet 26667, 64/105. chamfer 22908, 30/58. trim 13684, 13/54. split 13658, 13/54. join 6103, 7/27. explode 6169, 7/27. offsetSurface 25776, 24/112. extrudeCrv 19816, 14/58. extrudeWire 22086, 24/78. length 20861, 29/27. area 11719, 21/18. volume 10912, 20/18. createAnchor 11433, 10/13.

Stored bytes and node maxima before named definitions (stored, so not comparable with compact bytes): move 106917, 45/130. copy 107363, 96/131. rotate 98915, 47/78. scale1d 60157, 16/82. scale3d 56114, 29/63. mirror 98295, 51/173. booleanUnion 11775, 6/39. booleanDifference 30551, 13/69. booleanIntersection 28354, 10/69. fillet 43454, 15/64. chamfer 45614, 28/64. trim 28358, 10/69. split 28234, 10/69. join 11632, 6/39. explode 11654, 6/39. offsetSurface 44267, 21/106. extrudeCrv 38331, 16/82. extrudeWire 38583, 21/88. length 33430, 26/27. area 18218, 20/18. volume 17001, 19/18. createAnchor 17563, 10/13.

## Formula review fixes (2026-12-22)
- extrudeCrv: area is |curve x extrusion|; a straight curve along the direction is refused with a warning. Curves without a direction show an area only when they lie square to the extrusion.
- extrudeWire: volume uses the profile's share along the direction (`normal` if the record has one, else axis-aligned bounds); upright is refused. The commit now sends the flipped direction instead of a fixed +Z.
- fillet: an empty value becomes min(half the shorter curve, largest radius) on confirm; collinear curves are refused; `commit.when` checks the size. chamfer: `commit.when` added.
- copy: "Reichweite gesamt".
- Cases with hand-computed values: five in `🧩️expression-functions/🔣️.json`; its oracle now evaluates `all` and `any`.
- Review script after the fixes: 376 of 412 pass; of these tools only the two fillet default checks fail, because they expect the old refusal.
- Unchanged: the kernel's `command.assignExtrusionDistance` takes the full pointer distance when the pointer is square to the direction.

## Signed distances and normals (2026-12-22)
- extrudeCrv: the height is the signed distance of the pointer along the direction, as `command.assignExtrusionDistance` stores it; zero is refused. Height is shown positive, with a direction row and an along/against label.
- extrudeWire and offsetSurface: superseded by the pointer axis below.
- fillet and chamfer sizes are magnitudes and stay positive.
- Cases: eight tool figures in `🔢️figures/🔣️.json`, eleven expression cases in `🧩️expression-functions/🔣️.json` (its oracle now also evaluates `exists`).
- Review script: 380 of 412 pass; of these tools only the two fillet default checks fail.

## Pointer axis (2026-12-22)
- `pointerAxis` on: extrudeCrv height (curve anchor, chosen direction), extrudeWire (profile centre, direction), offsetSurface (face centre, face normal), move and copy destination while a lock is active, scale1d reference while q/w is locked and scale1d target (scale axis).
- extrudeWire and offsetSurface take one click on the axis instead of a two-click drag; the pointer previews the value. A typed or flipped value is held (label shown) until a click or Enter applies it; `u` releases it.
- With no point on the axis (plan view) the event is ignored and the value is typed; run in the simulator for move (vertical lock) and extrudeCrv.
- fillet and chamfer radius stay two-click measurements: they have no axis.
- Review script: 384 of 412 pass; of these tools only the two fillet default checks fail.

## Curve corner rule (2026-12-22)
- edit.fillet and edit.chamfer follow `📐️curve-corners` for straight edges: legs from the crossing to the far ends, largest radius min(legs) x tan(angle / 2), largest distance min(legs), shown live; pinned texts for too large and unreached; parallel or non-coplanar lines are refused too.
- An empty size is half the shorter curve, clamped into the range, and is written on confirm (the engine refuses a missing size).
- The preview is the engine's polyline: leg, tangent arc (17 points on the circle) or bevel line, leg.
- 14 corner cases plus the default cases in `🔢️figures`; `--check` 63 files pass, 0 errors, 0 warnings.

## Not verified
- No cargo: decoding and commits in Rust, including C1 to C4 and `transform.mirror`.
- TypeScript tests: e2e and box-length returned exit 75 (not run); transforms returned exit 1 without visible test output (cause not determined); the stately test ended with exit 130 (interrupted, no result). I added `confirm` steps to the e2e and stately tests and to the interaction-commits fixture and its generator.
- No in-app visual check. Ghosts need records with `min` and `max`; the offset outline assumes a horizontal face.
- The fixture's `transform.scale1d` clicks now give a slanted axis (before: world X).
