# 🩹 First Errors of `semio-s-artifact-wfc-3d-mutations` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T03:07:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-3d-config -p semio-s-artifact-wfc-3d-fill -p semio-s-artifact-wfc-3d-wfc3d -p semio-s-artifact-wfc-3d-transient -p semio-s-artifact-wfc-3d-inferences -p semio-s-artifact-wfc-3d-schema -p semio-s-artifact-wfc-3d-snapshot -p semio-s-artifact-wfc-3d-tests -p semio-s-artifact-wfc-3d-set-slot-positions -p semio-s-artifact-wfc-3d-mutations -p semio-s-artifact-wfc-3d-mut-family -p semio-s-artifact-wfc-3d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🧪️tests/🔬️unit/🦀️.rs:132)

```text
error[E0782]: expected a type, found a trait
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🧪️tests/🔬️unit/🦀️.rs:132:24
    |
132 |         let authored = protocol::Mutation::<Wfc3dSnapshot>::target(&mutation);
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: you can add the `dyn` keyword if you want a trait object
    |
132 |         let authored = <dyn protocol::Mutation::<Wfc3dSnapshot>>::target(&mutation);
    |                        ++++                                    +
```
