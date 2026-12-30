# 📏️ Fix report: measurement and import/export of the 3D brep engine

Nothing Rust was compiled or run. Signatures, imports and borrows were checked by reading definitions.

`Q` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries`, `G` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry`, `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`.

## Findings

| # | Verdict | Evidence and action |
|---|---|---|
| 1 `.abs()` volume | Confirmed, fixed | `solid_volume`, `mass_from_moments` and the sphere and box shortcuts folded inward orientation into a positive value. All refuse with `brep.measure.inverted-solid` (English and German). Validation already treats negative signed volume as an error (`shell-orientation-inward`). |
| 3 first solid only | Confirmed for the eager flow operator and CAD import, fixed. Rejected for the streaming reader (already refused) and generation3d (now returns a compound) | New `import_step_solid` refuses with `step.import.multiple-solids` before the session changes. The flow operator and `import_step_object` use it. The streaming refusal carries the same bilingual text. |
| 4 STEP units | Write side rejected, read side confirmed and fixed | Both writers declare their unit, and process3d's metres are deliberate. Readers ignored it, except process3d, which applies it itself. `import_step` now scales into millimetres (the flow writer's unit), `import_step_in` into an explicit unit, the streaming reader scales its certified solid. Non-SI or mixed units are refused. |
| 5 sampled distance | Confirmed, worse than reported, fixed | It also returned the bounding-box gap for any pair with separated boxes, which is below the true distance for curved solids. Now exact for planar straight-edged solids, full spheres, and sphere to polyhedron; every other pair refuses with `brep.measure.distance-unsupported`. The retained job path (`original_solid_distance`) is unchanged. |
| 6 centroid/bbox non-solids | Confirmed, not changed | `solid_id` returns a typed refusal. The missing "one solid" wording lives in summaries pinned in `E/🧩️component/🔣️.json`; compound support needs `⚙️engine/🔍️intersection-evaluation-and-measure` (not owned). |
| 7 bbox | Confirmed, wrong in both directions, fixed | Sphere and torus expansion was loose; cylinder expansion ignored the axis direction and cone had none. New `Q/📏mass-properties/📦️axis-bounds`: conic edge extrema plus trimmed sphere and torus interior extrema. Splines contribute their control net (containing, not tight). |
| 9 DWG i18n keys | Rejected | The first argument of `q` is the kernel method name used for the quality tag (`NODE_KERNEL_METHOD`), not a label key. |
| 10 4-face STEP | Confirmed, not fixed | The streaming reader refuses with a typed `UnsupportedOwner`; the dispatch by face count (3, 5, 6, 26, else orthogonal) covers only those families. A general planar certificate needs a new publication recipe in `⚙️engine` and `E/〰️analytic-curves` (not owned). The eager reader is general. |
| 11 tolerance raised | Confirmed, fixed | Both `chord_tol.max(1e-5)` removed; depth stays bounded at 6. A 1e-6 volume on a curved face can cost one more refinement level. |
| 13 mass properties operator | Confirmed, not added | Needs non-owned registrations, see below. |

## Files changed

- `Q/📏mass-properties/`: `🦀️.rs`, `📐️solid-mass-properties`, `📍️face-edge-and-solid-distance`, `🔁️loop-areas-and-volume-moments`, `🧭️face-samples-and-closest-point`, new `📦️axis-bounds`; `Q/🧪️tests/🥣️companion/🦀️.rs` (import rename).
- `G/`: `🦀️.rs`, new `📏️import-contract`, `📥️retained-read`, `📝️retained-write` (`StepLengthUnit::millimetres`), tests.
- `E/📏️measure-utilities-and-io/🦀️.rs`.
- Callers outside the owned paths: CAD `🚪️io/🦀️.rs` (`import_step_solid`), process3d `🧱️brep-converters/🦀️.rs` (`import_step_in(.., Metres)`, its reference asset is in metres).
- Tests: `Q/🔎️analysis/🧪️tests/{🔬️unit/📏️measurement-laws.rs, 🔬️unit/📏️measurement-laws.test.ts, 🧫️fixtures/measurement-laws.json}`; `G/🧪️tests/🔬️unit/{import-units.tsv, import-units.test.ts, 🦀️.rs}`; `G/🧪️tests/🌲️real-exports/🦀️.rs`.

## Test runs

**No test of this work has a result.** All three attempts ran `repo test-file` through `one-local-run.py` on `📏️measurement-laws.test.ts` and `import-units.test.ts`:

| Run id | Outcome |
|---|---|
| `20261222T135032320Z-39586-0a3icu` | exit 75, repo tool promotion in flight, nothing ran |
| `20261222T135621492Z-68354-51fx7x` | exit 1, same promotion failure in the log, no test output |
| third attempt | cancelled while still waiting for the shared lock, no run |

The fixture values are analytic and have not yet been checked against manifold-3d or three.

## Verdicts still needed

TypeScript:
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🔎️analysis/🧪️tests/🔬️unit/📏️measurement-laws.test.ts`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/🧪️tests/🔬️unit/import-units.test.ts`

Rust packages and test files:

- `semio-framework-3d-brep-queries` (lib and companion). The companion test imports private modules of the library, which looks broken before this change.
- `semio-framework-3d-brep-analysis`, test `analysis-queries`: `Q/🔎️analysis/🧪️tests/🔬️unit/🦀️.rs` with `📏️measurement-laws.rs`; also `Q/📏mass-properties/🧪️tests/🔬️unit/🦀️.rs`.
- `semio-framework-3d-brep-boolean` and `-engine`: they consume the tighter bounds, the refusals and the tolerance change.
- `semio-s-artifact-stdio-step-geometry` (lib and `step_geometry_real_exports`), `semio-s-artifact-stdio-step`.
- Flow brep extension tests (`original_exchange`, STEP import, distance, volume), CAD io, process3d reference solids.
- No Rust test drives the streaming reader's unit scaling; it needs a retained job test in `E/🧪️tests` with a metres document expecting a 1000-fold solid.

## Remaining, with the changes needed elsewhere

- **#13:** add `brep.measure.massProperties` in `E/🧾️register-operators/📐️measurement-utility-and-topology-operators` evaluating `solid_mass_properties(kernel.representation(), kernel.geometry_solid(&shape)?, 1e-6)` and returning volume, area, centroid, inertia and `error_estimate`; add `("brep.measure.massProperties", "mass_properties")` to `NODE_KERNEL_METHOD` in `E/🦀️.rs`, `mass_properties` to `BREP_KERNEL_OPERATIONS` and `operation_quality` in the representation contract, then regenerate `E/🧩️component/🔣️.json` and add English and German labels in the generation3d terminology.
- **#6:** in `center_of_mass_sync` and `bounding_box_sync`, fold over the compound's reachable solids as `volume_sync` does (volume-weighted centroid, box union).
- **#10:** general planar-polyhedron certificate and publication.
- The semio brep STEP serializer writes no length unit; such documents are read unscaled. A document without a unit is kept as is for that reason.
- `face_aabb` in `🌳bounding-volume` is still sampled and can prune wrongly for curved faces (not in the audit).
- The eager reader ignores `MAPPED_ITEM` placements; the streaming reader refuses them.
- IGES and 3MF: not started.
- #2, #8, #12, #14, #15 of the audit were outside this task's list.
