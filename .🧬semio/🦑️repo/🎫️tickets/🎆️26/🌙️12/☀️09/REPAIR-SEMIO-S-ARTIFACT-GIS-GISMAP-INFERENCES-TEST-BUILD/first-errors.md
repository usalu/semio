# 🩹 First Errors of `semio-s-artifact-gis-gismap-inferences` (tests)

Workspace `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T06:55:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml --jobs 1 -p semio-s-artifact-gis-gismap-config -p semio-s-artifact-gis-gismap-gis2d -p semio-s-artifact-gis-gismap-terminology-tests -p semio-s-artifact-gis-gismap-gis2d-unit-tests -p semio-s-artifact-gis-gismap-windows -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-demo-asset -p semio-s-artifact-gis-gismap-snapshot-records -p semio-s-artifact-gis-gismap-pdf-export -p semio-s-artifact-gis-gismap-inferences -p semio-s-artifact-gis-gismap-tests -p semio-s-artifact-gis-gismap-schema -p semio-s-artifact-gis-gismap-snapshot -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-mut-family -p semio-s-artifact-gis-gismap-mut-any -p semio-s-artifact-gis-gismap-mcp -p semio-s-artifact-gis-gismap -p semio-s-artifact-gis-gismap-tile-coordinates`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:123)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:123:53
    |
123 | ...   if matches!(disposer.close_step(&mut store, close).expect("GIS document store close step"), semio_plugin::PluginLifecycleStep...
    |                            ----------             ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                            |
    |                            arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
    |
 27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifec...
    |        ^^^^^^^^^^
```
