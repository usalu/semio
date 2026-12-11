# 🩹 First Errors of `semio-s-plugin-flow-brep-tests` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:51:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml --jobs 1 -p semio-s-plugin-flow-brep-original-jobs -p semio-s-plugin-flow-brep-tessellation -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-mesh -p semio-s-plugin-flow-brep-component -p semio-s-plugin-flow-brep-tests`

## Error 1 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🩹️retained-heal.rs:21)

```text
error[E0282]: type annotations needed
  --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🩹️retained-heal.rs:21:18
   |
21 |     let point = |[x, y, z]| Pnt3::new(x, y, z);
   |                  ^^^^^^^^^ cannot infer type
```

## Error 2 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🎯️original-line-conic.rs:243)

```text
error[E0282]: type annotations needed
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🎯️original-line-conic.rs:243:56
    |
243 | ...   let near = |actual: f64, expected| assert!((actual - expected).abs() <= tolerance, "{}: {actual} != {expected}", row["id"]);
    |                                                  ^^^^^^^^^^^^^^^^^^^ cannot infer type
```

## Error 3 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../📐️original-faces.rs:859)

```text
error[E0308]: mismatched types
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../📐️original-faces.rs:859:50
    |
859 |                   let handle = kernel.import_shape(ShapeValue {
    |  _____________________________________------------_^
    | |                                     |
    | |                                     arguments to this method are incorrect
860 | |                     root: ShapeRoot::Surface { surface, label: PersistentLabel(1) }, body: Body::new(),
861 | |                 }).map_err(|error| map_kernel_error(&error))?;
    | |_________________^ expected `&ShapeValue`, found `ShapeValue`
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️packages/🦀️rust/../../🚚️shape-exchange/🦀️.rs:13:12
    |
 13 |     pub fn import_shape(&mut self, shape: &ShapeValue) -> Result<GeometryHandle, BrepError> {
    |            ^^^^^^^^^^^^
help: consider borrowing here
    |
859 |                 let handle = kernel.import_shape(&ShapeValue {
    |                                                  +
```

## Error 4 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧰️original-box-placement.rs:1)

```text
error[E0753]: expected outer doc comment
  --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧰️original-box-placement.rs:1:1
   |
 1 |   //! 📐️ Authored placement fixture for retained Box operations.
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 2 |
 3 | / fn placed_finish_box(
 4 | |     registry:&Registry,shape:&Value,origin:[f64;3],angles:[f64;2],mirrored:bool,
 5 | |     caller:&mut OriginalJobFixtureCaller,born:&mut usize,free:&mut usize,
 6 | | )->neural_engine::ColdOwner<Dictionary>{
...  |
24 | |     retained_boolean_result(registry,"brep.xform.translate",input,caller,born,free)
25 | | }
   | |_- the inner doc comment doesn't annotate this function
   |
help: to annotate the function, change the doc comment from inner to outer style
   |
 1 - //! 📐️ Authored placement fixture for retained Box operations.
 1 + /// 📐️ Authored placement fixture for retained Box operations.
   |
```

## Error 5 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:751)

```text
error[E0425]: cannot find function `run_polygon_preview` in this scope
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:751:14
    |
751 |     let mesh=run_polygon_preview(&session,identity,handle.as_str(),&mut caller,&mut born,&mut free);
    |              ^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 6 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:1929)

```text
error[E0271]: expected `{closure@🧭️original-queries.rs:1929:28}` to return `Dictionary`, but it returns `ColdOwner<Dictionary>`
    --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:1929:52
     |
1929 |         let mut evaluate = |operator: &str, input| run_live_query(&registry, operator, input, &mut caller, &mut born, &mut free);
     |                            ----------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Dictionary`, found `ColdOwner<Dictionary>`
     |                            |
     |                            this closure
...
1950 |             let canonical = box_geometry(stock, &mut evaluate);
     |                                                 ------------- closure used here
     |
     = note: expected struct `Dictionary`
                found struct `ColdOwner<Dictionary>`
     = note: required for the cast from `&mut {closure@🧭️original-queries.rs:1929:28}` to `&mut dyn for<'a> FnMut(&'a str, neural_engine::Dictionary) -> neural_engine::Dictionary`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-plugin-flow-brep-tests/bdebf49ba6aa623b/out/original_brep_queries-bdebf49ba6aa623b.long-type-8292302283230708171.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:1929)

```text
error[E0271]: expected `{closure@🧭️original-queries.rs:1929:28}` to return `Dictionary`, but it returns `ColdOwner<Dictionary>`
    --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:1929:52
     |
1929 |         let mut evaluate = |operator: &str, input| run_live_query(&registry, operator, input, &mut caller, &mut born, &mut free);
     |                            ----------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Dictionary`, found `ColdOwner<Dictionary>`
     |                            |
     |                            this closure
...
1951 |             let placed = place(canonical, &mut evaluate);
     |                                           ------------- closure used here
     |
     = note: expected struct `Dictionary`
                found struct `ColdOwner<Dictionary>`
     = note: required for the cast from `&mut {closure@🧭️original-queries.rs:1929:28}` to `&mut dyn for<'a> FnMut(&'a str, neural_engine::Dictionary) -> neural_engine::Dictionary`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-plugin-flow-brep-tests/bdebf49ba6aa623b/out/original_brep_queries-bdebf49ba6aa623b.long-type-4750808125590515814.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:1929)

```text
error[E0271]: expected `{closure@🧭️original-queries.rs:1929:28}` to return `Dictionary`, but it returns `ColdOwner<Dictionary>`
    --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🧭️original-queries.rs:1929:52
     |
1929 |         let mut evaluate = |operator: &str, input| run_live_query(&registry, operator, input, &mut caller, &mut born, &mut free);
     |                            ----------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Dictionary`, found `ColdOwner<Dictionary>`
     |                            |
     |                            this closure
...
1958 |             let [a, b] = ["a", "b"].map(|key| box_geometry(&source[key], &mut evaluate));
     |                                                                          ------------- closure used here
     |
     = note: expected struct `Dictionary`
                found struct `ColdOwner<Dictionary>`
     = note: required for the cast from `&mut {closure@🧭️original-queries.rs:1929:28}` to `&mut dyn for<'a> FnMut(&'a str, neural_engine::Dictionary) -> neural_engine::Dictionary`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-plugin-flow-brep-tests/bdebf49ba6aa623b/out/original_brep_queries-bdebf49ba6aa623b.long-type-6818681452097425255.txt'
     = note: consider using `--verbose` to print the full type name to the console
```
