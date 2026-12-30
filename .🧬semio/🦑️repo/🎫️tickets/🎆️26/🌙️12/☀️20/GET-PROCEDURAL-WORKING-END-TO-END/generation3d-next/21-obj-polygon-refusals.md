# 21 Self-intersecting OBJ faces: repair step before the mesh build, not wired

`brep-interchange/🩹️obj-repair` (package `semio-s-artifact-procedural-3d-io-geometry`): `repaired_obj(text)` rewrites self-intersecting faces into triangles over the nonzero area they bound and returns the count. `mesh-engine` is unchanged. OBJ faces have no holes, so there is nothing to clip or merge on import.

## Cargo (no lock file in the patch)

One `Cargo.toml`: that package gains `semio-framework-2d-booleans`, `-2d-regions`, `-2d-retire`. **5 `Cargo.lock` files** list the package: `✏️s/🧑‍💻dev/🧩️composition`, `✏️s/🧑‍💻dev/🧹️fixture-sweep`, generation3d, `✏️s/🔌️plugins/🌀️procedural/🏭️bridge`, `🌎️hub`. All five already hold the three packages, so only that package's dependency list changes.

## Missing

`00-result-notices` carries notices on flow operator outputs; a generation3d `WidgetEvaluation` has no place for them, so `import_obj` stays strict rather than adjusting silently. Once it does: call `repaired_obj` there and, when `faces > 0`, attach en "{n} self-intersecting faces were split into the areas they bound." / de "{n} sich selbst schneidende Flächen wurden in die umschlossenen Bereiche geteilt." Flow and brep-engine OBJ import stay strict. Faces with relative texture or normal indices are not repaired.

Not run. Verdict needed: that package's unit tests and `brep-interchange/🧪️tests/🔬️unit/🟦️.ts`.

## Flow also imports OBJ (not added)

No path calls `repaired_obj` yet, generation3d included, so all OBJ imports are still strict and behave alike.

- `brep.io.importObj`: the retained job in `〰️analytic-curves` streams `ObjDecode` over the borrowed input text. `ImportObj::evaluate` is bypassed there.
- `brep.mesh.importObj`: retained `ObjSourceCursor` in `🥽️mesh/🧮️operator-core`.

Both need the rewritten text as an owned, retired stage before decoding, then `with_notices`. The shared home is then `semio-framework-3d-brep-engine` (flow and generation3d already depend on it): one `Cargo.toml` gains the three 2D crates, **24 `Cargo.lock` files** list it, instead of today's 5.
