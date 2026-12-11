# 🩹 First Errors of `semio-s-artifact-gis-gismap-tests` (tests)

Workspace `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T06:55:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml --jobs 1 -p semio-s-artifact-gis-gismap-config -p semio-s-artifact-gis-gismap-gis2d -p semio-s-artifact-gis-gismap-terminology-tests -p semio-s-artifact-gis-gismap-gis2d-unit-tests -p semio-s-artifact-gis-gismap-windows -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-demo-asset -p semio-s-artifact-gis-gismap-snapshot-records -p semio-s-artifact-gis-gismap-pdf-export -p semio-s-artifact-gis-gismap-inferences -p semio-s-artifact-gis-gismap-tests -p semio-s-artifact-gis-gismap-schema -p semio-s-artifact-gis-gismap-snapshot -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-mut-family -p semio-s-artifact-gis-gismap-mut-any -p semio-s-artifact-gis-gismap-mcp -p semio-s-artifact-gis-gismap -p semio-s-artifact-gis-gismap-tile-coordinates`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🧪️tests/🔬️unit/🦀️.rs:70)

```text
error[E0533]: expected value, found struct variant `geojson::Value::Point`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🧪️tests/🔬️unit/🦀️.rs:70:44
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

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:30)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:30:19
    |
 28 | fn retire_owned_exact<T>(factory: &dyn store::ArtifactOwnedValueRetirementFactory<T>, value: T) -> Box<dyn store::ErasedSnapshotRet...
    |                       - found this type parameter
 29 |     let birth = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capaci...
 30 |     match factory.retire_owned(value, birth).result {
    |                   ^^^^^^^^^^^^--------------
    |                               |       |
    |                               |       expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                               argument #3 of type `FactoryProducerReply<'_, (dyn ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>` is missing
    |
note: expected `&mut Option<T>`, found type parameter `T`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:30:32
    |
 30 |     match factory.retire_owned(value, birth).result {
    |                                ^^^^^
    = note: expected mutable reference `&mut std::option::Option<T>`
                  found type parameter `T`
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust/../../🦀️.rs:321:5
    |
321 |  fn retire_owned<'reply>(&self,value:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ...
    |     ^^^^^^^^^^^^
help: provide the argument
    |
 30 -     match factory.retire_owned(value, birth).result {
 30 +     match factory.retire_owned(/* &mut std::option::Option<T> */, /* &mut RetainedAllocationEffect<'_> */, /* FactoryProducerReply<'_, (dyn ErasedSnapshotRetirement + 'static), OriginalRetirementFailure> */).result {
    |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:30)

```text
error[E0609]: no field `result` on type `FactoryProducerReplyComplete<'_, OriginalRetirementFailure>`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:30:46
   |
30 |     match factory.retire_owned(value, birth).result {
   |                                              ^^^^^^ unknown field
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:165)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:165:51
    |
165 |         match disposer.close_step(&mut candidate, grant).expect("GIS candidate close step") {
    |                        ----------                 ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                        |
    |                        arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
    |
 27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifec...
    |        ^^^^^^^^^^
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:211)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:211:30
    |
211 |             match retirement.close_step(grant).result.expect("one nested GIS owner retires") {
    |                              ^^^^^^^^^^-------
    |                                        ||
    |                                        |expected `usize`, found `RetainedCloneGrant`
    |                                        argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
211 -             match retirement.close_step(grant).result.expect("one nested GIS owner retires") {
211 +             match retirement.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.expect("one nested GIS owner retires") {
    |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:211)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<protocol::RetainedCloneStep, OriginalRetirementFailure>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:211:48
    |
211 |             match retirement.close_step(grant).result.expect("one nested GIS owner retires") {
    |                                                ^^^^^^ unknown field
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:261)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:261:37
    |
261 | ...   assert!(matches!(retirement.close_step(zero).result.expect("zero-grant GIS retirement"), semio_framework_value::retained_clon...
    |                                   ^^^^^^^^^^------
    |                                             ||
    |                                             |expected `usize`, found `RetainedCloneGrant`
    |                                             argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
261 -         assert!(matches!(retirement.close_step(zero).result.expect("zero-grant GIS retirement"), semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress) if progress == Default::default()));
261 +         assert!(matches!(retirement.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.expect("zero-grant GIS retirement"), semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress) if progress == Default::default()));
    |
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:261)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<protocol::RetainedCloneStep, OriginalRetirementFailure>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:261:54
    |
261 | ...   assert!(matches!(retirement.close_step(zero).result.expect("zero-grant GIS retirement"), semio_framework_value::retained_clon...
    |                                                    ^^^^^^ unknown field
```
