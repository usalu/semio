# 🩹 First Errors of `semio-s-fem-mesh` (tests)

Workspace `✏️s/Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T12:03:19Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/Cargo.toml --jobs 4 -p semio-s-spatial-kernel-semio-invoke -p semio-s-spatial-kernel-semio-mesh-export -p semio-s-spatial-kernel-semio-session -p semio-s-spatial-kernel-semio-session-component -p semio-s-spatial-kernel-semio-operator-registration -p semio-s-fem-static -p semio-s-fem-algebra -p semio-s-fem-formulation -p semio-s-fem-model -p semio-s-fem-elements2d -p semio-s-fem-payload-turns -p semio-s-fem-sparse-subspace -p semio-s-fem-sparse -p semio-s-fem-sparse-pcg -p semio-s-fem-sparse-ldlt -p semio-s-fem-mesh -p semio-s-fem-mesh-derived -p semio-s-fem-test-support -p semio-s-fem-analyses -p semio-s-fem-analyses-model -p semio-s-fem-analyses-assembly -p semio-s-fem-elements3d -p semio-s-imperative -p semio-s-imperative-extension-sdk`

## Error 1 (🔨️modules/🏗️fem/⚙️engine/🕸️mesh/🧪️tests/🎛️controlled-mesh/🦀️.rs:322)

```text
error[E0432]: unresolved import `spade`
   --> 🔨️modules/🏗️fem/⚙️engine/🕸️mesh/🧪️tests/🎛️controlled-mesh/🦀️.rs:322:9
    |
322 |     use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
    |         ^^^^^ use of unresolved module or unlinked crate `spade`
    |
    = help: if you wanted to use a crate named `spade`, use `cargo add spade` to add it to your `Cargo.toml`
```

## Error 2 (🔨️modules/🏗️fem/⚙️engine/🕸️mesh/🧪️tests/🎛️controlled-mesh/🦀️.rs:345)

```text
error[E0425]: cannot find function `corner_angle` in this scope
   --> 🔨️modules/🏗️fem/⚙️engine/🕸️mesh/🧪️tests/🎛️controlled-mesh/🦀️.rs:345:123
    |
345 | ...v| m.points[v as usize]); (0..3).map(move |i| corner_angle(p[(i + 2) % 3], p[i], p[(i + 1) % 3])) }).collect();
    |                                                  ^^^^^^^^^^^^ not found in this scope
    |
note: function `crate::quality::corner_angle` exists but is inaccessible
   --> 🔨️modules/🏗️fem/⚙️engine/🕸️mesh/🧮️quality/🦀️.rs:23:1
    |
 23 | fn corner_angle(prev: [f64; 2], p: [f64; 2], next: [f64; 2]) -> f64 {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not accessible
```
