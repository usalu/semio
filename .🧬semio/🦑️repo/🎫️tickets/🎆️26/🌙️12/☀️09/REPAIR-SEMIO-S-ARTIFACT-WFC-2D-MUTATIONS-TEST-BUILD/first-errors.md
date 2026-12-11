# 🩹 First Errors of `semio-s-artifact-wfc-2d-mutations` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T02:09:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-2d-v1 -p semio-s-artifact-wfc-2d-config -p semio-s-artifact-wfc-2d-tests -p semio-s-artifact-wfc-2d-transient -p semio-s-artifact-wfc-2d-inferences -p semio-s-artifact-wfc-2d-schema -p semio-s-artifact-wfc-2d-diff -p semio-s-artifact-wfc-2d-mutations -p semio-s-artifact-wfc-2d-pin-slot -p semio-s-artifact-wfc-2d-mut-any -p semio-s-artifact-wfc-2d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎲️change-seed/🧪️tests/🎲️reseeds/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🧪️tests/🔬️unit/🦀️.rs:56)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎲️change-seed/🧪️tests/🎲️reseeds/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🧪️tests/🔬️unit/🦀️.rs:56:24
   |
56 |         let authored = protocol::Mutation::<crate::schema::snapshot::Wfc2dSnapshot>::target(mutation);
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
56 |         let authored = <dyn protocol::Mutation::<crate::schema::snapshot::Wfc2dSnapshot>>::target(mutation);
   |                        ++++                                                             +
```
