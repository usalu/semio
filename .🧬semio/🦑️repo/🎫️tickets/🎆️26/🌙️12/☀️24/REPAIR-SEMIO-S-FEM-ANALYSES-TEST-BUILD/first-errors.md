# 🩹 First Errors of `semio-s-fem-analyses` (tests)

Workspace `✏️s/Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T12:03:19Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/Cargo.toml --jobs 4 -p semio-s-spatial-kernel-semio-invoke -p semio-s-spatial-kernel-semio-mesh-export -p semio-s-spatial-kernel-semio-session -p semio-s-spatial-kernel-semio-session-component -p semio-s-spatial-kernel-semio-operator-registration -p semio-s-fem-static -p semio-s-fem-algebra -p semio-s-fem-formulation -p semio-s-fem-model -p semio-s-fem-elements2d -p semio-s-fem-payload-turns -p semio-s-fem-sparse-subspace -p semio-s-fem-sparse -p semio-s-fem-sparse-pcg -p semio-s-fem-sparse-ldlt -p semio-s-fem-mesh -p semio-s-fem-mesh-derived -p semio-s-fem-test-support -p semio-s-fem-analyses -p semio-s-fem-analyses-model -p semio-s-fem-analyses-assembly -p semio-s-fem-elements3d -p semio-s-imperative -p semio-s-imperative-extension-sdk`

## Error 1 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:20)

```text
error[E0425]: cannot find type `Tri6Lst` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:20:49
   |
20 | fn oracle_element(case: &serde_json::Value) -> (Tri6Lst, Vec<[f64; 3]>) {
   |                                                 ^^^^^^^ not found in this scope
   |
   = note: struct `crate::accuracy_tests::estimate_tests::Tri6Lst` exists but is inaccessible
help: consider importing this struct
   |
 3 + use semio_s_fem_elements2d::Tri6Lst;
   |
```

## Error 2 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:23)

```text
error[E0433]: cannot find type `PlaneKind` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:23:46
   |
23 |     let kind = if case["kind"] == "stress" { PlaneKind::Stress } else { PlaneKind::Strain };
   |                                              ^^^^^^^^^ use of undeclared type `PlaneKind`
   |
help: consider importing this enum
   |
 3 + use semio_s_fem_elements2d::PlaneKind;
   |
```

## Error 3 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:23)

```text
error[E0433]: cannot find type `PlaneKind` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:23:73
   |
23 |     let kind = if case["kind"] == "stress" { PlaneKind::Stress } else { PlaneKind::Strain };
   |                                                                         ^^^^^^^^^ use of undeclared type `PlaneKind`
   |
help: consider importing this enum
   |
 3 + use semio_s_fem_elements2d::PlaneKind;
   |
```

## Error 4 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:24)

```text
error[E0422]: cannot find struct, variant or union type `Tri6Lst` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:24:19
   |
24 |     let element = Tri6Lst { id: "t".into(), nodes: nodes.try_into().unwrap(), e: case["e"].as_f64().unwrap(), nu: case["nu"].as_f64(...
   |                   ^^^^^^^ not found in this scope
   |
   = note: struct `crate::accuracy_tests::estimate_tests::Tri6Lst` exists but is inaccessible
help: consider importing one of these items
   |
 3 + use crate::Elements::Tri6Lst;
   |
 3 + use semio_s_fem_elements2d::Tri6Lst;
   |
 3 + use semio_s_fem_static::Elements::Tri6Lst;
   |
```

## Error 5 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:56)

```text
error[E0433]: cannot find type `Tri6Lst` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:56:25
   |
56 |         let area_load = Tri6Lst::area_load(&positions, traction).unwrap();
   |                         ^^^^^^^ use of undeclared type `Tri6Lst`
   |
   = note: struct `crate::accuracy_tests::estimate_tests::Tri6Lst` exists but is inaccessible
help: consider importing this struct
   |
 3 + use semio_s_fem_elements2d::Tri6Lst;
   |
```

## Error 6 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:69)

```text
error[E0433]: cannot find type `Tri6Lst` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:69:26
   |
69 |             let actual = Tri6Lst::edge_load(&positions, edge, start, end).unwrap();
   |                          ^^^^^^^ use of undeclared type `Tri6Lst`
   |
   = note: struct `crate::accuracy_tests::estimate_tests::Tri6Lst` exists but is inaccessible
help: consider importing this struct
   |
 3 + use semio_s_fem_elements2d::Tri6Lst;
   |
```

## Error 7 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:78)

```text
error[E0433]: cannot find type `Tri6Lst` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:78:22
   |
78 |         let actual = Tri6Lst::point_load(&positions, at, force).unwrap();
   |                      ^^^^^^^ use of undeclared type `Tri6Lst`
   |
   = note: struct `crate::accuracy_tests::estimate_tests::Tri6Lst` exists but is inaccessible
help: consider importing this struct
   |
 3 + use semio_s_fem_elements2d::Tri6Lst;
   |
```

## Error 8 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:82)

```text
error[E0433]: cannot find type `Tri6Lst` in this scope
  --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs:82:17
   |
82 |         assert!(Tri6Lst::point_load(&positions, [50.0, 50.0], force).is_none());
   |                 ^^^^^^^ use of undeclared type `Tri6Lst`
   |
   = note: struct `crate::accuracy_tests::estimate_tests::Tri6Lst` exists but is inaccessible
help: consider importing this struct
   |
 3 + use semio_s_fem_elements2d::Tri6Lst;
   |
```
