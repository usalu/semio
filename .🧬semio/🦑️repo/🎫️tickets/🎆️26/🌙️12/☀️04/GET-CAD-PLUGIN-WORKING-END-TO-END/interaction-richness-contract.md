# CAD interaction richness: shared contract (2026-12-22)

Goal: every CAD extension has fast, interactive tools with rich live information, each driven by a statechart handcrafted for that tool.

## Finding
`score-interactions.py` (this folder) shows 63 interactions. 24 of them share two state graphs: all 11 `aec.building` tools and both concrete tools are "click, click, height"; 11 energy, structure and FEM tools share one other graph. No interaction shows a live value: every label is a fixed text at a fixed place.

## Paths
- `CAD` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`
- `B` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`
- Assets: `B/📚️examples/🖼️assets/🏗️modelDefinitions/<module>/🕹️interactions/*.json`. Keep file names and ids: Rust embeds them by path.
- Spec types and expression evaluator (Rust): `CAD/🎬️interaction-spec/🦀️.rs`; fixtures and Python oracle under its `🧪️tests/🧫️fixtures/🧮️expression-operators/`
- Rust engine: `B/✏️editor/⚙️engine/🕹️interaction/`
- TypeScript runtime: `B/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🟦️.ts`; display model `…/⚙️engine/🎬️actions/🖼️display-model/🟦️.ts`; renderer `…/⚙️engine/📺️renderer/`

## New expression kinds (wire form; all pure, all total: a bad operand gives null, never a panic)
- `{"kind":"vector","x":E,"y":E,"z":E}` gives `[x,y,z]`
- `{"kind":"if","condition":E,"then":E,"else":E}` evaluates one branch only
- `{"kind":"list","items":[E…]}` and `{"kind":"object","fields":{"name":E}}`
- `{"kind":"sequence","count":E,"index":"i","item":E}` gives a list; `item` sees `{"kind":"var","name":"i"}`; count is floored and clamped to 0..256
- `{"kind":"call","function":F,"args":[E…]}` with the closed set F:
  - scalar: `sqrt sin cos tan atan2 round floor ceil sign min max clamp(value,low,high) radians degrees`; `snapTo(value,step)`
  - vector: `add sub scale(v,s) dot cross length normalize distance midpoint lerp(a,b,t) component(v,index) rotateZ(v,angle) perpendicular2d(v)`
  - segment: `projectOnSegment(p,a,b)` (point), `parameterOnSegment(p,a,b)` (0..1 clamped), `angle2d(a,b)` (radians of a to b in plan)
  - list: `count(list) item(list,index) last(list) polygonArea(points) polygonPerimeter(points) polygonCentroid(points)`
- Angles are radians. Non-finite results become null.

## Named definitions (added 2026-12-22, binding)
Reason: without them the tools repeat the same expression up to 87 times (placeWindow 697 KB, all assets 9.6 MB), and every copy is evaluated on each pointer move.
- Top level of an interaction: `"definitions":[{"name":"opening","value":E},…]`; used anywhere an expression is allowed as `{"kind":"definition","name":"opening"}`.
- A definition may use `context`, `event` and definitions listed BEFORE it, so cycles cannot exist. It never sees `let`, `sequence` or other outer variables; inside its own value it may use its own `let` and `sequence`.
- An unknown or later name, or a duplicate name, is a decode error. An unused definition is a checker warning.
- Evaluated on demand and at most once per pass. A pass is one guard evaluation, one effect, one display evaluation or one commit. A result is never kept after the context or event changed. The same definition in preview and commit counts as the identical expression.
- Budgets, checked by the simulator: at most 80 KB (81920 bytes) per file measured as compact JSON, so layout does not count; run `python3 -I format-interactions.py <file>` (this folder) after every edit, which is the only layout, and no expression longer than 200 characters written twice in one file. Exception: an expression that uses an outer `let` or `sequence` variable cannot be a definition; the checker only warns, and the better fix is to merge the places or to define the whole enclosing `let` or `sequence`.
- Handcrafted means the JSON is the source. No generator script stays in the ticket or the source tree.
- A definition name says what the value MEANS to a designer (`turnAngle`, `clearWidth`, `lockedEndPoint`), never how it is computed (`lastPointsPlusScaleD2TermLockLengt`, `absPbXMinusPaX`), with no numbered duplicates (`…2`, `…3`) and at most 28 characters. Order definitions like a derivation: input, geometry, checks, display.
- Per-item copies (`…Curves0…`, `…Curves1…`) become one `sequence` over the list.
- The size limit never justifies dropping a live value or a hint; simplify the structure instead.

## New effects
- `{"mutation":"scene.snap","point":E,"assignTo":T,"tolerance":E}` assigns `{"point":[x,y,z],"kind":"endpoint|midpoint|edge|center|grid|none","id":string|null}`
- `{"mutation":"scene.host","point":E,"typologies":["…"],"tolerance":E,"assignTo":T}` assigns the nearest host `{"id","typology","start","end","thickness","height","base","parameter","point","yaw"}` or null
Both read a per-session scene index that is built once and reused by pointer moves.

## New display items
- `label` gains `"values":{"name":{"value":E,"quantity":Q,"precision":n}}`; `{name}` in the localized text is replaced. Q: `length angle area volume count slope ratio energy plain`. It also gains `"tone":E` with a value of `neutral good warning error`.
- `{"kind":"dimension","id","role","from":E,"to":E,"offset":E,"value":E?,"quantity":Q}`: dimension line with its live value; `value` defaults to the distance
- `{"kind":"angle","id","role","center":E,"from":E,"to":E}`: arc with its live angle
- `{"kind":"polyline","id","role","points":E,"closed":bool,"filled":bool,"tone":E?}`
- `{"kind":"parts","id","role","parts":E,"tone":E?}`: list of `{"origin":[x,y,z],"extent":[x,y,z],"yaw":n}` boxes (origin = minimum corner before the yaw about origin): the exact result as preview
- `{"kind":"readout","id","rows":[{"id","label":LocalizedLabel,"value":E,"quantity":Q,"precision":n?,"tone":E?}]}`: the live information panel
- `{"kind":"snap","id","position":E,"snapKind":E}`: marker for the active snap
A missing operand (null) hides that item or row; it never shows NaN or null.

## New commits
- `construct.parts` with `parts` (as above, each optionally with `typology` and `label`), `typology`, `attributes` (object expression)
- `construct.hosted` with `hostId`, `openings` (same box form, cut out of the host) and `parts`; host change and new parts are one undoable step

## What each tool must have
1. Its own statechart, shaped by how the element is really built. No shared graph copied between tools.
2. Live preview equal to the committed result, from the same expression.
3. Live values at the geometry (dimension or angle) and a readout with the derived facts an expert wants (area, volume, count, slope, rule checks).
4. Snapping, typed values (`interaction.scalarEntry`/`lengthEntry` with `set.*` events), and one-key mode switches (`key` on transitions).
5. A way back one step and cancel in every non-final state, and a guard that blocks invalid results while saying why (tone and text).
6. Complete English and German texts, `native` and `reuse`.

## Speed budgets (release build, one pointer move, 1,000 scene objects)
Event plus display evaluation: p95 at most 1 ms. No JSON parsing, no whole-context copy and no whole-scene scan per move.

## Ownership (one writer per file)
| Agent | Files |
|---|---|
| core-rust | `CAD/🎬️interaction-spec/**` except the oracle, `B/✏️editor/⚙️engine/🕹️interaction/**`, the Rust mapping of display items in `B/✏️editor/🎭️modes/**` |
| core-typescript | `…/🏃️interaction-runtime`, `…/📨️interaction-model`, `…/⚙️engine/🎬️actions/**`, `…/📺️renderer/**`, spatial-kernel `⚙️engine/📐️geometry/{🧮️expressions,🎰️interaction-spec}` and their tests. The running app does not use this TypeScript; it is the second implementation of the spec |
| oracle | the JSON schema of the vocabulary, shared fixtures, the Python oracle, and `simulate-interaction.py` in this folder |
| building-linear | wall, door, window, railing, beam |
| building-area | slab, ceiling, roof, stair, foundation, column, both concrete tools |
| energy-structure | the 5 energy tools, the 4 classic structure tools, the 3 FEM tools |
| shape-draw | shape curves, surfaces, solids and primitives |
| shape-edit | shape transforms, booleans, fillet, chamfer, trim, split, join, explode, offset, extrude, measures, anchor |

A tool agent that needs something the vocabulary lacks writes it under "Requests" below instead of editing another agent's file.

## Working rules
- The machine has little free memory. Agents run no cargo, no component build and no dev server; the coordinator does. Python with `python3 -I` is fine. Agents run no `repo` tests, typechecks or builds at all until the coordinator lifts this: queued test runs starved the native build on 2026-12-22. The coordinator runs all suites together once the files are settled; list the test files you want run in your report.
- Do not kill processes, delete caches or use git commands that change the tree.
- No comments inside definitions, no compatibility layers: replace old forms everywhere.
- Report only what was run and seen; name everything unverified.

**Simulator ready** (oracle): `python3 -I <ticket>/simulate-interaction.py <interaction.json> [--scene scene.json] [--script events.json]` and `… --check <file or folder>…` (errors exit 1; warnings do not). Events: `["pointer.move",[x,y,z]]`, `["set.height",3]`, `{"event":"key","key":"c"}`, `{"event":"type","value":2.5}`, `["selection.changed",{"targets":["w1"]}]`; `start` is sent for you. Scene: `{"grid":0.1,"objects":[{"id","typology","origin","extent","yaw"} or {"id","typology","points"}]}` (box origin = minimum corner before the yaw).

Resolved ambiguities (binding for every runtime unless changed under Requests):
- Numbers compare by value (`2 == 2.0`). `+ - * /`, `abs`, `fold`, `distance` give null for a non-number operand or a non-finite result; `> < >= <=` give false. `if` uses truthiness (null takes `else`).
- `atan2(y,x)`; `round` and `snapTo` round half away from zero; `sign(0)=0`; `min`/`max` take 1 or more numbers; `clamp` with low > high, `snapTo` with step <= 0 are null. `angle2d(a,b)` is the plan direction from point a to point b. `perpendicular2d(v)=[-y,x,0]`. `projectOnSegment` clamps to the segment and is null on a zero segment. `polygon*` need 3 or more points; the centroid of zero area is null.
- `scene.snap`: priority endpoint, midpoint, center, edge (3D distance <= tolerance, then nearest, then scene order), else grid, else `none` (point unchanged). `scene.host`: `typologies` is a plain list of strings; plan distance to the host axis (the longer local plan side of its box) <= tolerance; `start`/`end`/`point` lie on the axis at base height.
- `dimension.offset` is a number (metres, to the left of from→to in plan) or a vector. `angle` is the unsigned angle 0..π between the arms. `parts` need every extent > 0, else the item is hidden and the commit refused. A label hides when its position or any of its values is null.
- Formatting: default precision length 2, angle 1 (radians shown as °), area 2, volume 2, count 0, slope 1 (rise/run shown as %), ratio 2, energy 0 (kWh), plain 2; German decimal comma.
- Added for building-linear: `flatten(list)` (one level; non-list items pass through).
- A way back one step is a `back`/`undo.pick` handler or a transition to a predecessor state. A `construct.*` commit needs a `parts` display item with the identical expression, or one branch of its `if` chain, in every state that transitions into a `commit.fromStates` state; the simulator also compares the preview and commit values.

**Figures and measures** (oracle, 2026-12-22):
- `--check` also fails a file that the JSON schema refuses (ajv through `validate-interaction-schema.mjs`, needs node) and runs the figure table `interaction-spec/🧪️tests/🧫️fixtures/🔢️figures` for every checked tool. Add a row in its `🐍️oracle.py` and run it with `--write`; a row written into the JSON only fails the oracle.
- `angle.sweep`: signed radians, counter-clockwise in plan, the text shows its size; `to` is not read; a null sweep, a zero arm or more than a full turn hides the item.
- `polygonArea` and `polygonDefect` work in the outline's own plane. Consecutive coincident points (and a repeated closing point) are ignored, more than 1e-4 m off the plane is `nonPlanar`, only a proper crossing of two non-adjacent edges is `selfIntersecting` (touching and collinear overlap are not).
- Selection records: `length`, `area` and `normal` of a curve come from its exact pieces; `area` of a surface only for `spatial.shape.surface.plane`.
- `command.assignExtrusionDistance` is the signed dot product of point minus origin with the direction, without fallback.

**Definitions supported by the simulator** (oracle): run and `--check` read `definitions`; every step prints `expression nodes: event N, display M` (commit too) and a final maximum, so costs compare. `--check` budgets: 81920 bytes per file as stored; "written twice" compares each expression node's compact JSON by characters and reports the largest ones. Undecodable: unknown, later, self or duplicate name. A `var` of an outer scope inside a definition evaluates to null and is a checker error. An effect, a guard, one display of a state and one commit are one pass each.

## Keys (binding, same meaning in every tool)
Keys act at once in the viewport. Digits, minus, point and comma always start a value entry and are never transition keys. One key has one meaning per state.
| Key | Meaning |
|---|---|
| `u` | back one step |
| `x` | cancel |
| `f`, `Enter` | finish or commit (`Enter` first confirms a typed value; with no typed value it triggers the transition with key `f`) |
| `Escape`, `Backspace` | `Escape` cancels typing, then acts as `x`; `Backspace` with no typed value acts as `u` |
| `c` | close the outline or path, where closing exists |
| `Tab` | next mode or form; `m` steps through modes when a tool has more than two |
| `[` and `]` | fewer and more (steps, divisions, copies, layers) |
| `s` | next section or size preset |
| `r` | rotate or flip direction |
| `j` | next justification or reference side |
Other modes use the first letter of their English name when it is free in that state. A tool that needs one of these letters for something else changes that something else.

## Second vocabulary step (approved 2026-12-22, binding)
Expressions and data
- V1 A part may carry `rise` (metres, default 0, may be negative): the point at local `(u,v,w)` sits at `z = origin.z + w + rise*v/depth`. Footprint and volume stay `width*depth*height`. Preview and commit both show the slope.
- V2 `when` (guard name) on `scalarEntry` and `lengthEntry` rows: only rows whose guard holds are offered. A bare typed number goes to the first offered row.
- V3 Call function `field(record,name)`: the named member, or null.
- V4 `exists` is false for null; empty lists, empty objects and empty strings are falsy; `==` and `!=` compare lists and objects by value.
- V5 Selection records carry, where defined, `point` (vertex), `length` (edge, wire), `area` (face, closed wire), `volume` (solid), `start`, `end` and `direction` (straight edge), and `normal` (unit vector of a closed flat wire, right-handed with its drawing direction, or of a plane surface, out of its face; missing when the loop is not flat).
- V6 Effect `{"mutation":"scene.wires","selection":E,"assignTo":T}` gives the distinct connected wires of a selection: `[{"id","edges":[id],"closed":bool,"length":n,"start","end"}]`. Each selected segment first expands to its whole connected wire within the same object, so picking one segment of a curve gives the entire curve and two segments of one wire give one record. Expanded wires that share an end join. `id` is the first picked id of the record, `edges` lists every segment in walking order.
- V7 `command.addSelection` loses its keyed form; tools assign directly. `command.selectionBboxCenter` writes into `points` when it is an object. The `primitive.createBox*` actions take a `point` expression.
- V8 `commit.repeat` is `true` or an expression, evaluated against the context of the commit (truthy = repeat); it restarts the same tool after a commit; each commit stays its own undo step. The fields that carry over are listed in `commit.carry: ["field"]`.
- V10 Display item `{"kind":"markers","id","role","items":E}`: a list of `{"position":[x,y,z],"value":number}`, drawn as numbered tags (order of sections, picks or copies); rows with a null member are skipped. A whole value is written without decimals, another with two; no usable row hides the item.
- V11 `entity-highlight.entityId` is one id or a list of ids; empty and null members are dropped and nothing left hides the item.
- V9 `commit.outputDataPath` is removed everywhere; a measurement is the commit outcome.
Commit parameters
- C1 `transform.copy`: `count` (1..256) and `spacing` (vector per copy); all copies are one undo step.
- C2 `transform.rotate`: `keepOriginal`. `transform.mirror`: a true reflection of the geometry, with `keepOriginal`.
- C3 `transform.scale1d`: free `axis` (unit vector) and `origin`.
- C4 `feature.offsetFaces` and `feature.extrudeWireToSolid`: `bothSides`.
- C5 `surface.loft`: `closed` and `ruled`.
- C6 `curve.controlPoint`: `degree` (1..5) and `closed` build a B-spline; `curve.interpolate` builds a smooth curve through all points with `closed`.
Exact parameter names (no other names, no fallback to context fields)
| Action | Parameters |
|---|---|
| `transform.copy` | `targets`, `from`, `to`, `count`, `spacing` (vector; default `to - from`) |
| `transform.rotate` | `targets`, `center`, `angle` (radians, plan), `keepOriginal` |
| `transform.mirror` | `targets`, `start`, `end` (the vertical mirror plane contains this line), `keepOriginal` |
| `transform.scale1d` | `targets`, `origin`, `axis` (unit vector), `factor` (> 0) |
| `transform.scale3d` | `targets`, `origin`, `factor` (> 0) |
| `feature.offsetFaces` | `faceIds`, `distance`, `bothSides` |
| `feature.extrudeWireToSolid` | `wireId`, `direction` (unit vector), `distance`, `bothSides` |
| `curve.controlPoint` | `points`, `degree`, `closed` |
| `curve.interpolate` | `points`, `closed` |
| `surface.sweep1` | `rail`, `sections` (wire records from V6; a rail or section may have several segments) |
| `surface.sweep2` | `railA`, `railB`, `sections` (wire records) |
| `surface.network` | `curves` (four or more wire records, one per picked curve; the short form `{id, edges:[id]}` without length, `closed` or end points is accepted, only `edges` is read) |
| `surface.loft` | `sections` (wire records in order, from V6), `closed`, `ruled` |
Derived values such as the angle or factor are definitions in the tool, so preview and commit use the same number. Raw picks (`referenceA`, `referenceB`, `moveMode`, `cplaneNormal`, `center` for scaling) are not commit parameters. `command.finish` with result kind mirror, curve, interpolateCurve, loftedSurface, sweptSurface or networkSurface is removed. `rail`, `railA` and `railB` are one wire record each, not a list; sweep `sections` hold at least one record.
A parameter the kernel cannot honour is refused with a localized reason, never ignored.
Ownership: core-rust V1 to V9 (spec, evaluator, preview, session); kernel-commits C1 to C6 and the solid for V1 (`〰️curves`, `🌀️surfaces`, `🔀️solids`, `📏️measures`, `🏗️construct` and the transform commits); oracle schema, fixtures and simulator for all; core-typescript the TypeScript side of all.
Later: mitred wall corners, existing openings in `scene.host`.
**Second step supported by the simulator** (oracle): V1 to V9, C1 to C6 and the definition-name rules run in `simulate-interaction.py` and `--check`. Choices the section leaves open:
- A part shows `rise` only when it is not 0; a commit prints the corner heights and the volume of a sloped part. A record whose `rise` is null has rise 0, any other non-number drops the item.
- `when`: the run prints "typed entry offered"; a bare `type` step with no offered row is ignored.
- `scene.wires` in the simulator reads scene objects with at least two `points`; entries with the same `object` are segments of one object. It joins ends within 1e-6, keeps wires in selection order and takes the first picked id. A chain lists its edges in walking order, starting at the free end of the first picked wire that has one. A branched wire has `start` and `end` null and keeps selection order. A selection that is no list gives null.
- `repeat`: after the commit the initial state's `start` runs, then the carried fields are set. `commit.carry` needs `repeat` and names written fields.
- Commit parameters: the table "Exact parameter names" is enforced. Every listed name is required except `spacing`; another name is an error. `command.finish` with a removed result kind is an error. A commit with a refused parameter resolves nothing and names each refused parameter; a run prints `moved` points for targets found in the scene.
- Keys: a transition key that is a digit, minus, point or comma is an error, as is one key for two events in a state; both name the state.
- A script step `["key","Enter"]`, `Escape` or `Backspace` acts as the key `f`, `x` or `u` unless the state declares the named key itself. `--check` requires `f` on `confirm` only where nothing but `confirm` commits (no committing `pointer.down`, `selection.changed` or `set.*` in that state).
- A name ending in a number of 2 or more is an error when the same stem also exists bare or with a smaller number.

**Mitre, pointer axis and the figure table** (oracle, 2026-12-22)
- `mitre` = `[start, end]` is modelled by the simulator and allowed on `$defs/box` (with `rise`). Valid iff every side > 1e-6 and `width + end - start` > 1e-6; `[0,0]` is dropped from the printed part. Volume `(width + (end - start)/2) * depth * height`.
- A mitred scene object's host line runs from `(start/2, depth/2)` to `(width + end/2, depth/2)`. `construct.hosted` is refused when an opening overlaps the local x range of a mitred end (touching is allowed).
- `pointerAxis`: the simulator projects a pointer point and a `scene.snap` point onto the axis, ignores a pointer event with `position`/`point` `[]`, prints the axis, and `--check` accepts the state field.
- Figure rows live in `🧫️fixtures/🔢️figures/🐍️oracle.py` (`CASES`). Its check and `--write` stop and name every row or figure that only the JSON holds. Add rows to the oracle, then run `--write`; to remove or rename one, delete it from the JSON as well.

**Prompts, common height, openings, pointer revision** (oracle, 2026-12-22; mirrors core-rust)
- A prompt label with `when` is omitted unless the guard holds; of the holding prompts without `values` only the first is kept. `--check`: a state with a conditional prompt needs a last prompt without `values` and without `when`.
- `parts` item and `construct.parts` `height` replaces every third extent (unusable: item hidden, commit `invalid-box`). `--check` requires preview and commit to use the same `height` expression.
- Scene objects may carry `openings` in fractions; `scene.host` always returns `openings` in metres. A new opening that overlaps a recorded one or an earlier one of the same request is refused (`opening-overlaps`). The simulator does not record openings or carry them to copies.
- Pointer events naming another revision are ignored. A script row or fixture step `seen: n` sends the revision of the preview after n steps.
- Fixtures: `💬️prompts-and-revision` (prompts; click, fast move, late preview), more cases in `🧱️commits`, `🧩️expression-functions` (`overlaps`), `🧲️scene-effects` (recorded openings).

**Free intervals** (oracle, 2026-12-22): `freeIntervals` and `nearestInterval` are in the simulator, schema and expression fixtures. Two points beyond the request: "equally near" means within 1e-9 (in binary `2.4325 - 1.265` and `3.6 - 2.4325` differ, so an exact comparison takes the upper interval in the tie case), and a null or malformed member gives `null`.

Scene object framing (oracle): `origin` is the minimum corner of a box, the axis base of an extent-only cylinder (column typologies, `solid.cylinder`) and the centre of a sphere; a part or object with `shape: "cylinder"` uses the corner form. An object with exact geometry is framed by that geometry. `python3 -I verify-preview-law.py` checks that previewed parts equal the committed body. The simulator and the schema support round parts.

Spline samples (oracle): `bsplinePoints(points, degree, closed, count)` and `interpolatedPoints(points, closed, count)` return `count` (integer 2..256) points at evenly spread parameters over the whole domain of the curve the commit builds, both ends included (closed: last = first). Null for a null member, an integer degree outside 1..5 or fewer than `max(degree+1, closed ? 3 : 2)` points; through curves need 2 (closed 3) points without consecutive repeats. The length of the sampled polyline is below the kernel's curve length, so a live length from it is approximate.

Curve corner rule (oracle): shared cases in `E/🧪️tests/🧫️fixtures/📐️curve-corners/🔣️.json` (oracle `E/🧪️tests/🌐️languages/📐️curve-corners/🐍️.py`), with the refusal keys, the largest permitted size (floored to three decimals) and the en/de messages.

## Requests
- building-linear -> oracle, core-rust, core-typescript: add call function `flatten(list)` (one level; non-list items pass through). Needed to join variable-length part lists (railing posts, rails and balusters of every segment); `placeRailing` already uses it, `count(flatten(...))` also gives sums.
- building-linear -> core-typescript: a `set.*` handler declared by the current state must run before the built-in `set.length` lock / `scalarEntry` shortcut; `placeWall`, `placeRailing` and `placeBeam` place the next point on `set.length`.
- building-linear -> core-rust: assumes `pointer.move` precedes `pointer.down` (door and window use the host found by the last move), `perpendicular`-free left normal `[-uy,ux,0]`, `scene.host` `start`/`end` as centreline ends at base level and `yaw` = plan angle start to end.
- building-linear -> core-rust: `construct.hosted` should yield a `replace` outcome (host consumed, cut host and new parts created); the door and window rows of the interaction-commits fixture assume it.
- building-linear -> core-rust/core-typescript (later): a mitred or ring-shaped part form for wall corners, and existing openings in the `scene.host` result so hosted tools can warn about overlaps.
- shape-edit: the earlier requests are covered by V3 to V9 and C1 to C4 and used by the tools.
- shape-edit -> core-rust, core-typescript, oracle: records of curves with more than one segment need their two end segments (`ends: {first: [point, point], last: [point, point]}`). Without them `edit.fillet` and `edit.chamfer` can show a range and refuse before the commit only for straight edges; other curves need a typed size and the engine judges it.
- shape-edit -> kernel-commits: `surface.extrudeCrv` and `edit.fillet` commit `command.finish`; confirm the extrusion honours `context.direction` and the fillet honours `context.radius` (now always written on confirm).
- shape-edit -> formula review: the fillet check 'default (half shorter) accepted only if it fits' still expects a refusal; the tool now commits min(half shorter, largest radius).
- shape-edit -> kernel-commits: confirm that `transform.scale1d` accepts a slanted `axis` on every target kind or refuses with a localized reason; the tool offers any picked direction.
- shape-edit -> contract/oracle (later): boolean, fillet, chamfer, trim, split, join, explode and `surface.extrudeCrv` still commit `command.finish`; a result preview needs action commits with targets and parameters.
- shape-draw -> core-typescript: +1 to building-linear on `set.*` handlers: `line`, `polyline` and both curve tools lock a typed length through their own `set.length` handler.
- shape-draw -> core-typescript, coordinator: please run the listed TypeScript e2e after the freeze (interaction-shape-draw.md); its loft, sweep and network picks must now pass the `scene.wires` guards.
- shape-draw -> oracle: the commit fixtures and commit-geometry oracle cases must follow `curve.controlPoint`, `curve.interpolate`, `surface.loft`, `surface.sweep1`, `surface.sweep2` and `surface.network`.
- shape-draw -> kernel-commits: `networkSrf` sends one record per picked curve, `{id, edges:[id]}`, because `scene.wires` joins a closed boundary into a single wire. Please confirm that reading for `surface.network`; sweeps send `rail`/`railA`/`railB` and `sections` as `scene.wires` records.
- shape-draw -> core-rust, core-typescript, oracle: controlPointCurve and interpolateCurve can preview only the control polygon or point chain. To preview the committed curve they need `bsplinePoints(points, degree, closed, count)` and `interpolatedPoints(points, closed, count)`, sampling exactly what `curve.controlPoint` and `curve.interpolate` build.
- shape-draw -> core-rust, core-typescript: the `angle` display item takes an optional signed `sweep` (radians, -2pi..2pi; `to` unused then), `polygonArea` is the area in the outline's own plane and null when non-planar or self-intersecting, and `polygonDefect(points)` returns `nonPlanar`, `selfIntersecting` or an empty string. Schema, parsers, evaluators and renderers need all three, as the simulator has them.
- building-area -> core-rust, core-typescript, oracle: sloped part form. A part may carry `rise` (number, metres): `{"origin":[x,y,z],"extent":[w,d,h],"yaw":n,"rise":r}`; the vertex at local `(u,v,w)` sits at `z = origin.z + w + r*v/d` (box sheared along its local y; plan footprint and volume `w*d*h` unchanged). `placeRoof` sends it for shed and gable roofs; without it preview and commit are flat slabs at eave level. Needed in the part reader, `construct.parts`, the viewport mapping and the schema.
- building-area -> core-rust, core-typescript, oracle: optional `when` (guard name) on a `scalarEntry` row, so that a state with two rows offers only the current one. `placeRoof` state `eaves` (`set.eave` with `not isPitching`, `set.pitch` with `isPitching`) and `placeFoundation` state `drawing` (`set.thickness`, `set.width`) have two rows; today a bare number goes to the first. Not added to the files because the field does not exist yet.
- building-area -> core-typescript: the `set.*` handler order request above also covers `placeRoof` (typed pitch and eave locks), `placeStair`, `placeColumn`, `placeConcreteWall` and `placeFoundation` (`set.width` locks the pad width or sets the strip width).
- energy-structure -> coordinator, core-typescript: the 12 energy, reinforced concrete and FEM tools are within the 81920 budget. They use `rise`, `scalarEntry.when`, the keys `Tab` `[` `]`, merged states and a second, unguarded `selection.changed` transition that only records why a pick was refused.
- energy-structure -> core-rust, core-typescript, oracle (free prism): part form `{"start":[x,y,z],"end":[x,y,z],"section":[width,height],"roll":radians}` for members at any inclination. The axis runs from start to end, `width` is level and perpendicular to the axis, `height` perpendicular to both, `roll` turns the section about the axis (0 keeps `width` level; a vertical axis takes `width` along +X). All section extents and the length must be > 0, else the item is hidden and the commit refused. Preview and commit create the same eight corners; volume = width x height x length. Today `constructLineElement` uses sheared `rise` prisms up to 75.5 degrees and stepped boxes above.
- energy-structure -> core-rust, core-typescript, oracle (picked outline): selection records of planar faces and of `scene.wires` entries gain `outline: [[x,y,z],...]` (ordered, not repeating the first point, one point per straight segment; absent for curved boundaries), and parts gain the form `{"outline":[[x,y,z],...],"height":h}`: the planar polygon extruded along world +Z by h > 0; fewer than 3 points, a self-intersection or a vertical plane hides the item and refuses the commit. With both, hull, roof, base plate, slab, FEM surface and solid accept turned and non-rectangular outlines instead of refusing them with a message.
- energy-structure -> oracle: `selection_record` should give an upright face its true area (today extent x times extent y).
- energy-structure -> library owner: the sealed path mappings in `🧫️cad-draw-live-bindings` and `📐️cad-draw-path-projection` require one binding per JSON file under `modelDefinitions`; 76 attribute definitions were added and 34 unused action assets removed, so they need resealing (19 files were already unbound before).
- energy-structure -> building and concrete module owners: `check-attribute-definitions.mjs` reports committed attributes without definitions in `🏢️aec.building` and `🧱️aec.building.concrete`.
- energy-structure -> core-rust: the dead `From2PointsAndHeight|FromSurface` branches, `base_plate_from_surface` and `commit_from_2_points_and_height` in the Rust interaction engine are still in the tree; you recorded the removal for after release.
- building-linear -> oracle, core-rust, core-typescript, kernel-commits (URGENT, formula review items 2 and 3): mitred part form. A part may carry `mitre` = `[start, end]` (numbers, metres, default [0,0]): a vertical trapezoid prism; the vertex at local `(u,v,w)` with `u` = 0 sits at local x = `start*v/depth`, with `u` = width at `width + end*v/depth`; `y`, `z` as for a box. Volume = `(width + (end - start)/2)*depth*height`; valid only if `width > 0` and `width + end - start > 0`. Needed in the part reader, `construct.parts`, preview mesh, the solid builder, the schema and the simulator (keep `mitre` in the printed part when not [0,0]). `placeWall` sends it (and `placeConcreteWall`, building-area); until then runtimes show the unmitred boxes of the `v` = 0 face, while every figure is already exact.
- building-linear -> coordinator (core-rust, core-typescript, oracle; URGENT for hosted tools): two expression functions for free positions along a host. Sorting, merging and picking the nearest of a list cannot be written linearly with the current vocabulary (`fold` has a fixed argument list, `sequence` carries no state).
  - `freeIntervals(openings, length, width, sill, head)` -> `[[low, high], …]`: the ascending intervals of **run starts** at which a run of `width` fits on a host of `length` without overlapping. Only openings with `min(head, o.head) - max(sill, o.sill) > 1e-6` count; each blocks the open interval `(o.from - width, o.to)`; the rest of `[0, length - width]` is free; openings need not be sorted and may overlap; an interval of zero length (exact fit, within 1e-6) is kept; `[]` when `width > length + 1e-6` or nothing is free. O(n log n).
  - `nearestInterval(intervals, value)` -> `[low, high]` with the smallest `max(low - value, value - high, 0)`, ties to the lower `low`; `null` for an empty list. O(n).
  - Use: `context.cache.free = freeIntervals(…)` when the host, width, height or sill changes; a pointer move takes `near = nearestInterval(cache.free, wanted)`, `start = clamp(wanted, near[0], near[1])`. Clear gaps to the neighbouring openings are `start - near[0]` (only if `near[0] > 1e-6`) and `near[1] - start` (only if `near[1] < length - width - 1e-6`).
  - Cases (length 6, width 1.135, sill 0, head 2.135, openings as from/to with head 2.2): none -> `[[0, 4.865]]`; 2.4..3.6 -> `[[0, 1.265], [3.6, 4.865]]`; 3.6..4.4 and 2.4..3.6 (unsorted, touching) -> `[[0, 1.265], [4.4, 4.865]]`; 0.8..1.6 on length 2.4 -> `[]`; 2.4..3.6 with head 0.8 and sill 0.9 -> `[[0, 4.865]]`; `nearestInterval([[0, 1.265], [3.6, 4.865]], 2.4325)` -> `[0, 1.265]` (tie).

## Pointer axis (height and distance drags)

- A state may declare `"pointerAxis": {"origin": E, "direction": E}` (both vectors). Declare it on every state whose pointer drags a height or a distance.
- While it evaluates, the preview carries `{"kind":"pointer-axis","origin":[…],"axis":[unit]}` and the viewport sends as the pointer the point of that line closest to the mouse ray (not a ground point).
- A ray parallel to the axis (plan view) names no point: the viewport sends `"position": []`, the event is not applied, the last value stays and the prompt asks to type it.
- `scene.snap` in such a state returns its snap point projected onto the axis.
- Events therefore read the point's share along the axis, signed: `dot(point - origin, direction)`.
- building-area -> core-rust, oracle, core-typescript (common height): a `parts` display item and `construct.parts` accept `height` (number, metres) that replaces `extent[2]` of every part. `placeConcreteWall` could then keep its stored footprints untouched while the pour height is dragged (today one rebuild of about 25 nodes per segment and height step).

- building-area -> core-rust, core-typescript, oracle (round part): a part may carry `"shape":"cylinder"` (default `"box"`; null or absent = box): `{"origin":[x,y,z],"extent":[d,d,h],"yaw":n,"shape":"cylinder"}`. `origin` and `yaw` are the box form's: the axis runs vertically through local `(d/2,d/2)`, so the diameter is `d = extent[0]` and `extent[2]` (or the common `height`) is the height. Refused (item hidden, commit refused) when `extent[0] != extent[1]` (within 1e-6), `d <= 0`, or `rise` or `mitre` is non-zero. Preview: a true circle in plan and a true cylinder, never a square. Commit: an exact cylinder solid with the same axis, diameter and height, whatever the typology (a part without `shape` is an exact prism, also for column typologies). Bounds: `[d,d,h]` at the yawed corner `origin`, plan centre unchanged by `yaw`. Volume: `pi*d*d/4*h`. Hosts and snaps: `scene.host` with `by: "footprint"` measures to the circle (`max(0, distance to the centre - d/2)`), otherwise to the vertical axis; the host record has `start` = `end` = the centre at base level, `thickness` = d; `scene.snap` offers the centre at base and top as `center`. Simulator: keep `shape` in the printed part, use the volume above for `volume:<parts id>`, and drop the typology list `CYLINDERS` for parts. `placeColumn` sends it for its round section.
- coordinator -> core-rust, core-typescript (next Rust batch, after the first compile result): a pointer event must name the preview it was computed from. Until the new preview arrives after a click that changes the state, a move or click still uses the old axis or the ground plane. Publish a preview revision, send it with `worldPointerMove` and `worldPointerDown`, and let the engine recompute the point from the ray, or ignore the event, when the revision is out of date. Shared fixture: click, fast move, late preview; the height must never jump.
- coordinator -> core-rust, core-typescript, oracle (next Rust batch): prompts per mode. Today the engine shows the first prompt label of a state, so states with several modes carry one long combined text. A state may list prompts with an optional `when` guard; the first one whose guard holds is shown. `--check` requires a last prompt without `when`, in English and German. Afterwards each tool owner splits combined prompts by mode.

## Host ranking by level

- `scene.host` takes two optional fields. `"by": "footprint"` measures `tolerance` to the plan rectangle of the host (axis widened by half its thickness) instead of its axis. `"below": z` ranks candidates whose `base` is at or under `z` first, the highest first, then those above, the lowest first; then distance, then scene order. `"above": z` instead keeps only candidates whose `base` is at or over `z`, the lowest first (then distance, then scene order; `null` without one); an effect names `below` or `above`, not both.
- Implemented in the simulator, the schema, TypeScript and Rust; no Rust or TypeScript build has run. `placeBeam` uses both.
- coordinator (approved) -> oracle, core-rust, core-typescript: function `sum(list)`: numbers only; empty list = 0; null list or any non-number member = null; costs one evaluation plus the argument, not one per member. Together with `sequence` it adds up a field over a list, for example the areas of `host.openings`.
