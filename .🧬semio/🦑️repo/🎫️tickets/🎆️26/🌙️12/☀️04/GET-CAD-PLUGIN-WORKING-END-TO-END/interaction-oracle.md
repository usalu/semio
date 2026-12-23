# Interaction oracle notes (2026-12-22)

## Files
- `simulate-interaction.py` (this folder): simulator and `--check`. Usage is in the contract under "Simulator ready".
- `CAD/🎬️interaction-spec/🧬️schema/🔣️.json`: draft-07 schema of `spatial.interaction`. No schema of that name existed (`🚪️io/🗺️spatial/🧬️schema` is `spatial.modelspace`).
- `CAD/🎬️interaction-spec/🧪️tests/🧫️fixtures/`: `🧩️expression-functions` (140 cases), `🖼️display-items` (32), `🧲️scene-effects` (23), `🧱️commits` (10), each `🔣️.json` + `🐍️oracle.py`. `🧮️expression-operators` (20) is unchanged.
- `verify-simulator-fixtures.py`: runs all fixtures through the simulator.
- `verify-fixtures-third-party.mjs`, `validate-interaction-schema.mjs`: `ajv` 8 and `three` cross-checks (run with `node` from the repo root).

## Verified
- Five oracles: 20, 140, 32, 23, 10 cases agree. Simulator: same counts agree.
- `ajv`: 193/193 fixture inputs accepted, 2/2 undecodable refused. `three`: 33/33 vector, segment and polygon values.
- Not verified: Rust and TypeScript runtimes do not read the new fixtures yet (core-rust and core-typescript own those tests). No cargo, no TypeScript test was run.

## Check results over the 63 assets (the contract says 61)
`HEAD` versions, read with `git show`: 5 pass, 58 fail, 348 errors, 65 warnings.

| Count | Finding |
|---|---|
| 171 | non-final state without `cancel` |
| 169 | non-final state without a way back one step |
| 5 | unreachable states (`constructCurve`/two-point and curve states) |
| 3 | `commit.outputDataPath`, read by no runtime (`length`, `area`, `volume`); `ajv` rejects the same three files |
| 39 | warning: context field read but never written |
| 19 | warning: `commit.fromStates` names only unknown states, so the engine commits in any final state |
| 4 | warning: state shows nothing |
| 3 | shared state graphs: 13 files, 11 files, `scale1d` + `scale3d` |

Working tree at the end of this task, while the tool agents were still editing: 43 pass, 20 fail, 119 errors, 37 warnings (flagged then: `constructBasePlate` unreachable states, a duplicate item id `next` in `placeConcreteWall`).

## Engine behaviour worth knowing (core-rust)
- `DslValue` equality separates `Float(2.0)` from `UInt(2)`, so `==` between a computed number and a constant is false today. The contract now says numbers compare by value.
- `binop` treats a non-number as 0 and divides to infinity today; the contract now says null (arithmetic) or false (ordering).
- `assign`, `clear` and `append` silently ignore any target that is not one context field; an unknown action name is silently ignored. The checker reports both.
- `scene.snap`, `scene.host`, the new kinds, items and commits exist only in the simulator and the oracles until the runtimes implement them.

## Limits of the simulator
- `lengthEntry` locks and renderer handles are not simulated; type values as `set.*` events.
- `interaction.call` offers placeholder ids (`committed-wire`, `committed-surface`) as the callee's result.
- Kernel commits (`command.finish`, booleans, measures) print their parameters; no geometry is built.
- The checker compares preview and commit expressions statically (same expression or one `if` branch); value equality is checked only along a simulated script.

## Named definitions (follow-up)
- Simulator: `definitions` + `{"kind":"definition"}`, evaluated on demand, cached per pass (one guard, one effect, one display of a state, one commit), in an empty variable scope. Every step prints `expression nodes: event N, display M`; commits print their own count; the run ends with maxima and total. A node is one `evaluate` call: a cached reference counts 1, a definition body counts once per pass. Unknown, later, self or duplicate names stop the run.
- `--check`: unknown/later/duplicate names, files over 61440 bytes, expressions over 200 characters (compact JSON) written twice (largest ones only), unused definitions (warning, transitive). Preview and commit are compared with definitions expanded (hash-consed, so no blow-up), including `if` branches reached through definitions.
- Schema: `definitions` and the `definition` kind added. Earlier-only and unique names cannot be expressed in JSON Schema; the checker and the fixtures cover them.
- Fixtures `🏷️named-definitions` (22 cases) + oracle that evaluates eagerly in listed order. Simulator 22/22, `ajv` accepts all 252 fixture inputs across the folders.
- Check on the working tree while tool agents were editing: 63 files, 1 pass, 62 fail, 1026 errors (981 repeated expressions, 38 files over budget). The new budgets cause this.

## Open points on definitions
- Expressions that use a `let` or `sequence` variable cannot be shared between two sites through a definition (definitions have no parameters and see no outer variables). The whole enclosing `let`/`sequence` must be the definition, or the two sites must be merged.
- "60 KB" is read as 61440 bytes; "200 characters" as Unicode characters of compact JSON.
- Nodes are a relative cost measure; the Rust and TypeScript evaluators may count differently.

## Second vocabulary step
- Simulator and `--check`: V1 to V9, C1 to C6, definition names (over 28 characters, numbered duplicates). Choices are in the contract under "Second step supported by the simulator". The free-variable rule of the repeat check is unchanged.
- Schema: `scene.wires`, call `field`, `commit.repeat`/`carry`, `when` on entry rows, actions `transform.mirror`, `surface.loft`, `curve.controlPoint`, `curve.interpolate`, parameter rules (`count` needs `spacing`, `axis` needs `origin`, `controlPoint` needs `degree`, parameters only on actions that can honour them).
- Fixtures `🪜️second-vocabulary` (67 cases: rise, wires, when, expression, repeat, commit) + oracle (sheared prism volume by the divergence theorem, wires by union-find).
- Commit parameters follow the contract table "Exact parameter names" in the simulator, `--check`, the schema (closed per action, removed result kinds refused), the fixtures and the oracle, which recomputes offsets and rotated, mirrored and scaled points.
- Key rules in `--check`: digit, minus, point or comma keys, and one key for two events in a state, are errors that name the state.
- Run: seven oracles and the simulator agree on 20, 140, 32, 23, 10, 22, 85 cases; `ajv` accepts 291/291 inputs and 3/3 whole fixture specs, refuses 2/2; `three` 33/33 values, 5/5 sloped heights, 4/4 rotated, mirrored and uniformly scaled point sets.
- `--check` on the working tree (other agents still editing): 63 files, 36 pass, 27 fail, 98 errors, 1 warning: 77 digit or punctuation keys, 13 files over 60 KB, 3 keyed `command.addSelection`, 3 removed result kinds, 2 long names.
- Schema validation of the assets: 60 valid, 3 invalid (`interpolateCurve`, `controlPointCurve`, `loft` still use `command.finish`).
- Not verified: no cargo and no TypeScript test; whether the runtimes read the new fixtures.

## Kernel-commits follow-ups
- `🧾️interaction-commits` and its oracle (`…/🕹️interaction/🧪️tests/🌐️languages/🧮️commit-geometry/🐍️.py`): `transform.mirror` yields `replace`; curve tools expect one exact curve (`created` 1, `length`, `ends`, `closed`, `degree`, `controlPoints`; no `bars`); the loft cases select every segment of both squares. `--check` of the oracle passes.
- `degree` is omitted for interpolation, `controlPoints` for circle, arc and interpolation: they depend on the kernel's representation. The wire edits (`split`, `trim`, `join`, `explode`, `chamfer`) still count bars.
- The Rust law in `🧾️commits/🦀️.rs` does not read `ends`, `closed`, `degree` or `controlPoints` yet, and the curve commits there still create bar chains; until both change, the curve cases fail on `created`.
- V6: each selected segment expands to its whole wire within one object (contract text, simulator, four new wire cases, oracle).
- Keys: event scripts take `Enter`, `Escape`, `Backspace` as `f`, `x`, `u`. `--check` requires `f` only where `confirm` is the only way to commit from a state.
- Run: fixtures 20, 140, 32, 23, 10, 22, 89 agree; `ajv` 295/295; `--check` over 63 assets: 60 pass, 3 over the compact-JSON budget.

## V8 expression, V10, V11, sweeps and network
- `commit.repeat` may be an expression, evaluated at commit time. `markers` items resolve to `{position, value, text}` rows. `entity-highlight.entityId` takes one id or a list (contract V11).
- `surface.sweep1`, `surface.sweep2`, `surface.network` are in the simulator, `--check` and the schema; `command.finish` with `sweptSurface` or `networkSurface` is an error. `rail`, `railA`, `railB` are read as one wire record each.
- Run: seven oracles and the simulator agree on 20, 140, 43, 23, 10, 22, 102 cases; `ajv` 311/311. `--check` over 63 assets: 60 pass; `sweep1`, `sweep2` and `networkSrf` still use `command.finish`.
- At that run `commit-geometry --check` reported differences for `constructSurfaceElement`, `constructReinforcedConcreteExternalWall` and `constructWindows`, none of them rows changed here; that fixture was being edited by others, and a rerun a minute later passed.

## Wire edits return exact curves
- From kernel-commits: `split`, `trim`, `join`, `explode`, `fillet`, `chamfer` expect whole consumed wires, one exact curve per run, total length, and `ends`, `closed` of the first curve (`degree`, `controlPoints` for polyline results). No case counts bars any more; this replaces the "wire edits still count bars" note above. `commit-geometry --check` passes. The Rust law was not run.

## Result previews: the third-party oracle question (2026-12-22)

Schema, fixtures, assets and manifests are unchanged. Nothing was installed or downloaded. No repo test, typecheck or build ran.

### 1. An exact kernel is already locked and installed

`brepjs-opencascade` 0.15.6 is OpenCASCADE compiled to WebAssembly (LGPL-2.1). It is a `devDependencies` entry of `✏️s/package.json` and of `✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript/package.json`, and `✏️s/bun.lock` pins its sha512. It loads under the repo's node 24.22.3 (its `engines` field asks for `>=24 <25`). The CAD engine already imports it in `✏️s/🔌️plugins/📐️cad/⚙️engine/🧱️brepjs/🟦️.ts`, which is documented as a vitest differential oracle only. One WASM file serves devcontainer, Windows, macOS and Linux; only macOS was run.

Also present: `manifold-3d` (3.5.1 at the root, 3.5.4 under `✏️s`), already the boolean oracle of the brep module. It is mesh-only, so curved results are approximate. No `cadquery`, `OCP` or `truck` was found in the manifests and lockfiles searched.

| Tools | Kernel route in this build | Checked here |
|---|---|---|
| union, intersection, difference | `BRepAlgoAPI_Fuse/Common/Cut`, `GProp`, `TopExp_Explorer` | 8/8 draft volumes and solid counts |
| trim, split | `Cut` and `Common` against a half-space box; `Section` for cut points. No `BOPAlgo_Splitter` | box 4 + 4; line 3 + 1; spline pieces |
| extrudeCrv | `BRepPrimAPI_MakePrism`, `SurfaceProperties` | areas 8 and 24; spline area |
| explode | `TopExp_Explorer` faces | 6 faces, area 24 |
| join | `BRepBuilderAPI_MakeWire` | length 8, 4 edges, closed |
| fillet, chamfer (curves) | none: no `MakeFillet2d` and no `ChFi2d` | not needed, closed forms cover them |

- `LinearProperties` is not exact on free-form curves: the cubic spline length is off by 9e-4 and one piece by 6e-5 against Simpson quadrature. `SurfaceProperties` of its extrusion agrees to 1e-7. Curve lengths must therefore come from the formula or quadrature, not from this kernel.
- Overload names are build specific (`gp_Dir_5`, `gp_Ax2_4`, `SetValue_1`), so the version should be exact.

### 2. Proposed change

No new dependency, so no `cadquery-ocp` (this replaces section 4 of `interaction-result-previews.md`, which would add a Python kernel). The repo pins through the bun workspace manifest plus `bun.lock`. Proposed, in both manifests named above:

```diff
-    "brepjs-opencascade": "^0.15.6",
+    "brepjs-opencascade": "0.15.6",
```

followed by the repo's lock operation (`dependencies_lock`). Interface: one test-only module `I/🧪️tests/🧫️fixtures/🔮️results/🔮️kernel/🟦️.ts` with `measure(action, operands, params) -> {volume, area, length, parts}`; it is the only file that names the package. `🐍️oracle.py` stays standard library and closed form, the kernel test reads the same `🔣️.json`.

### 3. Draft cases

`interaction-result-cases-draft.json`: 41 cases over the ten actions, 13 of them refusals. Every expected value has a closed formula or a stdlib quadrature, so no case needs the kernel. Bounds, fillet, chamfer and the refusal codes are not checked by any kernel here.

- The ten tools have no solid edge fillet: `curve.fillet` works on two curves. A box with one filleted edge (`V = 8 - (1 - pi/4) r^2 L`) therefore has no case.
- "extrude: closed square has 1 part" and the refusal codes follow the design table; neither was compared with the Rust code.
- Scripts: `verify-result-cases-kernel.mjs` (booleans of the draft) and `probe-result-kernel.mjs` (other operations). Run both from the repo root with `node`.

## Measures, figure table, sweep and polygonDefect (2026-12-22)

- The simulator measures selections as the app does: exact length, `enclosed_area` and `normal` for curves given as `points` or `pieces` (line, arc, B-spline), area only for plane surfaces, round solids by their formula.
- Added `angle.sweep`, `polygonDefect`, 3D `polygonArea`, signed `command.assignExtrusionDistance`; schema updated.
- `--check` fails schema-invalid files and runs the figure table. Fixtures: `🔢️figures` (146 cases, 435 figures) and `📏️selection-measures` (21 cases), plus new cases in display-items, expression-functions and named-definitions.
- Third party (`verify-fixtures-third-party.mjs`): three.js for polygons and sweeps, OpenCASCADE for enclosed areas and normal axes (axis only, not its sign; lengths are not compared).
- Last run: all fixture oracles and the simulator agree; `--check` 63/63, 435 figures; `commit-geometry --check` exit 0. Nothing ran in Rust, TypeScript or the app.
- The ground-plate heat loss rows allow 0.05 because the tool approximates the logarithm of ISO 13370 by a root expression.

## Mitre, pointer axis, figure table protection

- `mitre` = `[start, end]` is modelled by the simulator and allowed on `$defs/box` (with `rise`). Valid iff every side > 1e-6 and `width + end - start` > 1e-6; `[0,0]` is dropped from the printed part. Volume `(width + (end - start)/2) * depth * height`.
- A mitred scene object's host line runs from `(start/2, depth/2)` to `(width + end/2, depth/2)`. `construct.hosted` is refused when an opening overlaps the local x range of a mitred end (touching is allowed).
- `pointerAxis`: the simulator projects a pointer point and a `scene.snap` point onto the axis, ignores a pointer event with `position`/`point` `[]`, prints the axis, and `--check` accepts the state field.
- Figure rows live in `🧫️fixtures/🔢️figures/🐍️oracle.py` (`CASES`). Its check and `--write` stop and name every row or figure that only the JSON holds. Add rows to the oracle, then run `--write`; to remove or rename one, delete it from the JSON as well.

Checks: `🧫️fixtures/📐️mitred-parts` (18 cases: closed 4x3, 45/90 and 120 degree loops for the three justifications against offset-line corners and shoelace area times height; refused parts; openings beside and inside a mitre), 24 closed cornered runs of both wall tools in the figure table, three.js on 39 mitred boxes. No Rust, TypeScript, repo tests, typechecks or builds were run.

## Prompts, height, openings, revision

- A prompt label with `when` is omitted unless the guard holds; of the holding prompts without `values` only the first is kept. `--check`: a state with a conditional prompt needs a last prompt without `values` and without `when`.
- `parts` item and `construct.parts` `height` replaces every third extent (unusable: item hidden, commit `invalid-box`). `--check` requires preview and commit to use the same `height` expression.
- Scene objects may carry `openings` in fractions; `scene.host` always returns `openings` in metres. A new opening that overlaps a recorded one or an earlier one of the same request is refused (`opening-overlaps`). The simulator does not record openings or carry them to copies.
- Pointer events naming another revision are ignored. A script row or fixture step `seen: n` sends the revision of the preview after n steps.
- Fixtures: `💬️prompts-and-revision` (prompts; click, fast move, late preview), more cases in `🧱️commits`, `🧩️expression-functions` (`overlaps`), `🧲️scene-effects` (recorded openings).

## sum

`sum(list)` is in the simulator, the schema's two function lists, the expression-function fixtures (10 cases) and their oracle. No Rust or TypeScript was built.

## freeIntervals and nearestInterval

In the simulator, schema and 28 expression-function cases; the oracle finds the intervals by brute force (elementary segments between all boundaries, then a 1 mm sample). Ties within 1e-9 take the lower interval. No Rust or TypeScript was built.

## Interaction-commit cases for column and railing

Six cases of `🧾️interaction-commits` were stale: the column tool centres its profile on the clicked point, the railing tool writes the end post last, and one short railing sat on a scene object and snapped (moved to x = 20). Oracle and fixture regenerated (148 cases, only those six changed); the simulator replay of the six matches in order. The Rust law was not run.

## Independent check of the commit expectations changed after the first engine run (2026-12-22)

Method: `simulate-interaction.py` replay of each disputed case on the fixture scene, then the geometry by hand. The replays were run before core-rust's evidence table was read. Reading, simulator and Python only; nothing Rust was compiled or run.

| Cases | Verdict | Reason |
|---|---|---|
| 39 primitive.box, extent 2.16 | engine right, input moved | The third pick `(0.4,2.8)` lies 0.2 from wire `y=3` and snaps to `(0.4,3)`; `(0.4,3)·(-0.6,0.8) = 2.16`. The new pick `(1.2,3.4)` is free and gives 2. |
| 57, 58 placeColumn; 120, 122, 124, 126 RC column | oracle right in shape, engine wrong at that time | A rectangular section is previewed as a box centred on the click, so the body is that box with `origin` at its corner `p - 0.15`. The engine built a round cylinder of diameter `max(w, d)`, whose origin is its axis base: position agreed, shape and volume did not. The axis-origin expectations are reverted; the engine now builds the exact prism (source only). This also corrects my earlier "Interaction-commit cases for column and railing" reading: it was about the previewed part, not the then committed object. |
| 67-70 door, 75-78 window, 128-131 energy windows | fixture right, harness wrong | All previewed parts lie inside the host's `y` in `[-0.1,0.1]` (leaf to 0.1, window frame ±0.04, pane ±0.025), so host plus parts is `[[0,-0.1,0],[5,0.1,2.7]]`. The harness had grown bounds from the host's local mesh. |
| 73 placeWall, 81 placeBeam | engine right, case no longer tested its point | `(1.3,1.2)` snaps to `(1.3,1)` on `box-a`, a run along x. The pick is now `(1.6,1.45)`, free of all geometry: a 3-4-5 run of length 0.75, yaw `atan(3/4)`. `on_scene` is removed from the oracle. |
| 145 transform.scale1d | engine right | The reference direction is oblique to the boxes, so per-axis `scale` cannot express it: both are replaced, volume `2 * (8 + 8) = 32`. |

Law "previewed parts equal the committed body in bounds and volume": `python3 -I verify-preview-law.py`, 87 construct cases (12 hosted), 87 hold. It compares simulator preview, simulator commit parts and the commit oracle's hand boxes. The Rust harness does not check it yet: its branch for objects without returned geometry grows unrotated `[origin, origin+extent]` and counts no volume.

Scene object framing: a box has `origin` at its minimum corner, a cylinder (column typologies given by extent only, `solid.cylinder`) at its axis base, a sphere at its centre. The simulator reframes the latter two; five cases in `scene-effects` fix this. A part or object with `shape: "cylinder"` keeps the corner form (round-part request). Not covered by a shared fixture: round parts.

## Spline samples: bsplinePoints and interpolatedPoints (2026-12-22)

Simulator: De Boor's triangle and Gaussian elimination. Fixture oracle: the Cox-de Boor recursion and Gauss-Jordan, with closed forms for polyline, Bezier, periodic quadratic and cubic, and a closed square. three.js `NURBSCurve` and `NURBSUtils` reproduce the 15 non-null rows. 244/244 expression-function cases agree in Python; not run against Rust or TypeScript. Only the sample `count` is limited (2 to 256), not the number of input points. The live length from samples is not part of these fixtures.

## Curve fillet and chamfer rule (2026-12-22)

14 cases in `E/🧪️tests/🧫️fixtures/📐️curve-corners`: extension across a gap, the second curve reversed, trim of an overshoot, sizes just inside and above the maximum, a corner beyond the far end. The routes points `re0`, `re2` (shifted by 130) cross at `x = 4.9`, beyond `re2`'s far end: `corner-unreached`. Geometry in the complex plane; three.js `EllipseCurve` reproduces the 4 fillet arcs. No Rust or TypeScript test reads the fixture yet.

The `edit.fillet` and `edit.chamfer` assets do not follow the rule: replayed, they cap the size by the shorter curve length rather than the legs (chamfer 4.234 on legs 4.2346 and 5 is refused), accept a fillet of 5 across a gap whose legs are 4, and commit on the `corner-unreached` pair with the default size.
