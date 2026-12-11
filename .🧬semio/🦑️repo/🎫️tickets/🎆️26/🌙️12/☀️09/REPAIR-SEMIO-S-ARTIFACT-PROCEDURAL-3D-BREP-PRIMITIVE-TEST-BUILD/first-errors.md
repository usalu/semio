# 🩹 First Errors of `semio-s-artifact-procedural-3d-brep-primitive` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:10:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-mesh-shading -p semio-s-artifact-procedural-3d-mesh-component -p semio-s-artifact-procedural-3d-brep-evaluate -p semio-s-artifact-procedural-3d-brep-solid -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-brep-topology -p semio-s-artifact-procedural-3d-geometry-value -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-math-list -p semio-s-artifact-procedural-3d-geometry -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-brep-transform -p semio-s-artifact-procedural-3d-geometry-inputs -p semio-s-artifact-procedural-3d-mesh-inspect -p semio-s-artifact-procedural-3d-brep-boolean -p semio-s-artifact-procedural-3d-math-values -p semio-s-artifact-procedural-3d-mesh-uv -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-mesh-primitive -p semio-s-artifact-procedural-3d-brep-primitive -p semio-s-artifact-procedural-3d-math-arithmetic -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-brep-sources`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🧊️brep-primitive/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:24)

```text
error[E0283]: type annotations needed
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🧊️brep-primitive/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:24:13
     |
  24 | ...et values = [("width", 2.0), ("depth", 3.0), ("height", 4.0)].into_iter().map(|(port, value)| (port.to_string(), GeometryValue::Number(value))).collect();
     |       ^^^^^^                                                                                                                                       ------- type must be known at this point
     |
     = note: the type must implement `FromIterator<(String, GeometryValue)>`
note: required by a bound in `collect`
    --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/iter/traits/iterator.rs:2077:19
     |
2077 |     fn collect<B: FromIterator<Self::Item>>(self) -> B
     |                   ^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Iterator::collect`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-procedural-3d-brep-primitive/e1a5f6cfd6fc7624/out/semio_s_artifact_procedural_3d_brep_primitive-e1a5f6cfd6fc7624.long-type-13150135415785369146.txt'
     = note: consider using `--verbose` to print the full type name to the console
help: consider giving `values` an explicit type
     |
  24 |         let values: Vec<_> = [("width", 2.0), ("depth", 3.0), ("height", 4.0)].into_iter().map(|(port, value)| (port.to_string(), GeometryValue::Number(value))).collect();
     |                   ++++++++
```
