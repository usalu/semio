# 🩹 First Errors of `semio-s-artifact-procedural-3d-math-values` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:10:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-mesh-shading -p semio-s-artifact-procedural-3d-mesh-component -p semio-s-artifact-procedural-3d-brep-evaluate -p semio-s-artifact-procedural-3d-brep-solid -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-brep-topology -p semio-s-artifact-procedural-3d-geometry-value -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-math-list -p semio-s-artifact-procedural-3d-geometry -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-brep-transform -p semio-s-artifact-procedural-3d-geometry-inputs -p semio-s-artifact-procedural-3d-mesh-inspect -p semio-s-artifact-procedural-3d-brep-boolean -p semio-s-artifact-procedural-3d-math-values -p semio-s-artifact-procedural-3d-mesh-uv -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-mesh-primitive -p semio-s-artifact-procedural-3d-brep-primitive -p semio-s-artifact-procedural-3d-math-arithmetic -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-brep-sources`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔢️math-values/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:21)

```text
error[E0283]: type annotations needed
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔢️math-values/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:21:116
   |
21 |     let inputs = WidgetInputs::new_cold("w", kind, [("value".to_string(), GeometryValue::Number(2.0))].into_iter().collect());
   |                  ---------------------- required by a bound introduced by this call                                ^^^^^^^ cannot infer type of the type parameter `B` declared on the method `collect`
   |
   = note: the type must implement `IntoIterator`
note: required by a bound in `semio_s_artifact_procedural_3d_geometry_inputs::WidgetInputs::new_cold`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🦀️.rs:65:74
   |
65 |     pub fn new_cold(widget: impl Into<String>, kind: &Kind, values: impl IntoIterator<Item=(String,GeometryValue)>) -> Self {
   |                                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `WidgetInputs::new_cold`
help: consider specifying the generic argument
   |
21 |     let inputs = WidgetInputs::new_cold("w", kind, [("value".to_string(), GeometryValue::Number(2.0))].into_iter().collect::<Vec<_>>());
   |                                                                                                                           ++++++++++
help: consider removing this method call, as the receiver has type `std::array::IntoIter<(String, semio_s_artifact_procedural_3d_geometry_value::GeometryValue), 1>` and `std::array::IntoIter<(String, semio_s_artifact_procedural_3d_geometry_value::GeometryValue), 1>: IntoIterator` trivially holds
   |
21 -     let inputs = WidgetInputs::new_cold("w", kind, [("value".to_string(), GeometryValue::Number(2.0))].into_iter().collect());
21 +     let inputs = WidgetInputs::new_cold("w", kind, [("value".to_string(), GeometryValue::Number(2.0))].into_iter());
   |
```
