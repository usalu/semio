# 🩹 First Errors of `semio-s-artifact-gis-gismap-windows` (tests)

Workspace `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T06:55:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml --jobs 1 -p semio-s-artifact-gis-gismap-config -p semio-s-artifact-gis-gismap-gis2d -p semio-s-artifact-gis-gismap-terminology-tests -p semio-s-artifact-gis-gismap-gis2d-unit-tests -p semio-s-artifact-gis-gismap-windows -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-demo-asset -p semio-s-artifact-gis-gismap-snapshot-records -p semio-s-artifact-gis-gismap-pdf-export -p semio-s-artifact-gis-gismap-inferences -p semio-s-artifact-gis-gismap-tests -p semio-s-artifact-gis-gismap-schema -p semio-s-artifact-gis-gismap-snapshot -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-mut-family -p semio-s-artifact-gis-gismap-mut-any -p semio-s-artifact-gis-gismap-mcp -p semio-s-artifact-gis-gismap -p semio-s-artifact-gis-gismap-tile-coordinates`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/📦️packages/🦀️rust/./././././../../🧪️tests/🔬️unit/🦀️.rs:70)

```text
error[E0533]: expected value, found struct variant `geojson::Value::Point`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/📦️packages/🦀️rust/./././././../../🧪️tests/🔬️unit/🦀️.rs:70:44
   |
70 |     let reference = geojson::Geometry::new(geojson::Value::Point(coordinates.clone()));
   |                                            ^^^^^^^^^^^^^^^^^^^^^ not a value
   |
help: you might have meant to create a new value of the struct
   |
70 -     let reference = geojson::Geometry::new(geojson::Value::Point(coordinates.clone()));
70 +     let reference = geojson::Geometry::new(geojson::Value::Point { coordinates: /* value */ });
   |
```
