# Oracle mismatches, 2026-12-21

`S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Root causes

### `export-bim-1-gltf`: stale fixture, not a regression
- Only the curved wall `w-arc` differed (9632 triangles committed, 2188 live).
- `ee3a328d0bc5` fixed the arc cell count in `🧰️framework/🔨️modules/📐️geometry/🕸️mesh/🦀️.rs` (`extrude_between_faces`): `axis_length * sweep / step` (metres times radians) became `sweep / step`. `house.glb` predates that.
- Exact volume (R=2.9, θ=4·atan(0.4), t=0.15, h=3, minus 1.2×1.2×0.15): 1.77024329. Old mesh error 4.4e-6, new 7.9e-5, consistent with the 1e-4 m chord tolerance.
- Regenerated `house.glb` (`BIM_BLESS=1` unit test; it writes into the sealed snapshot under `~/.l/`, so the file was copied to the live tree) and `🔬️measure/🔣️.json` (oracle `write`).

### `infer-bim-1-solids-three`: two precision problems
- `welded_row` rounded committed positions to 1e-9 while the subject measures unrounded values. Now 1e-12; `frame-tilt-joins`, `components-mep`, `ceilings-meshes` re-blessed (position digits only).
- `m-lighting` bounds differed by 5e-13 across a comparison rounding boundary. The Rust adapter now rounds to 12 digits like the three.js side.

### `solids-bim-1-wall-depth-three`: compile error
- `Json::as_object` does not exist; now matches `Json::Object`. The adapter also uses `try_with_inference`.

### Six adapters calling `ModelInference::infer`
- roofs, grids, ceilings, railings, wall-depth, curtain-layout: confirmed by the roofs build (`E0599`: `infer` is a trait method of `semio_os_command::Inference`, which a test host does not link). All now use `model_graph::instance::try_with_inference`.
- The full compiler error is only in the run's `reports/latest/📊️summary.json`; console and `output.log` cut it off.

### `infer-bim-1-roofs`: gable ends drifted
- After compiling, `r-gable` and `r-gable-rotated` were off by 1.3e-8 m³ and 1.5e-7 m².
- `VERTICAL_SPEED = 1e-8` in `🧰️framework/🔨️modules/📐️geometry/🦴️skeleton/🦀️.rs` stands in for a vertical edge, so each gable end leaned in by 1e-8 per metre of rise: 7 m × 1e-8 × 1.912 m / 2 × 2 ends × 0.1 m = 1.3e-8 m³, the observed volume error.
- Fix: the speed still drives the topology, then `level_vertical_faces` projects the nodes of vertical faces onto the exact face planes. A skeleton unit test asserts the gable end stays on its edge.

## Method notes
- Disk filled once (125 MB free) and broke one bless run with ENOSPC; it was not the cause of any case failure.

## Results (quick level)

| Case | Executed / passed / failed | Parity |
|---|---|---|
| export-bim-1-gltf | 4 / 4 / 0 | 2/2 |
| infer-bim-1-solids-three | 2 / 2 / 0 | 1/1 |
| solids-bim-1-wall-depth-three | 2 / 2 / 0 | 1/1 |
| infer-bim-1-roofs | 2 / 2 / 0 | 1/1 |
| infer-bim-1-grids | 2 / 2 / 0 | 1/1 |
| infer-bim-1-ceilings | 2 / 2 / 0 | 1/1 |
| infer-bim-1-railings | 2 / 2 / 0 | 1/1 |

Python checks run standalone with the workspace test interpreter under `.cache/b/d/m/python/environments/`, on the re-blessed fixtures: `infer-bim-1-solids-rest` `check: ok` (all 9 case groups), `infer-bim-1-wall-solids` `check: oracle agrees`.

Unit runs in bless mode: gltf export 161 passed, element-solids 176 passed.

## Static read of the remaining adapters
All 44 Rust adapters under `S/🧪️tests` were scanned by name: imported items, `inferred.<field>` against `ModelInference`, `Json`/`Context` methods and method names. No further definite error was found. A name scan does not prove type correctness; only a build does.

## Open
- Not run yet (paused for the browser build): curtain-layout, wall-depth, then the gltf and element-solids unit tests in check mode.
- Not run: the unit tests of the framework skeleton and roof modules after the `level_vertical_faces` change.
- The skeleton change is a non-test source that the BIM component compiles, so a component built before it no longer matches the live source.
- The other Rust adapters have not been compiled.
