# 🩹 First Errors of `semio-renderer-wgpu-icon-host` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T18:35:19Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1 -p semio-renderer-wgpu-host-base -p semio-renderer-wgpu-shell-state -p semio-renderer-wgpu-ui-engine-focus -p semio-renderer-wgpu-frame-job -p semio-renderer-wgpu-icon-host -p semio-renderer-wgpu-scene-text-vfs -p semio-renderer-wgpu-shell-doc-open -p semio-renderer-wgpu-shell-docs -p semio-renderer-wgpu-surface-lane -p semio-renderer-wgpu-shell-directory -p semio-renderer-wgpu-shell-vocab -p semio-renderer-wgpu-kernel-protocol -p semio-renderer-wgpu -p semio-renderer-wgpu-runtime-mailbox -p semio-renderer-wgpu-mailbox-core -p semio-renderer-wgpu-scene-feeds -p semio-renderer-wgpu-render-snapshot -p semio-renderer-wgpu-frame-presentation -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-canvas2d-host -p semio-renderer-wgpu-ui-engine-dump`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:47)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:47:17
    |
 47 |     let token = mesh3d_begin(generation, generation, schema).expect("SVG mesh owner");
    |                 ^^^^^^^^^^^^-------------------------------- argument #4 of type `RetainedCloneGrant` is missing
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:202:8
    |
202 | pub fn mesh3d_begin(generation: u64, revision: u64, schema: Mesh3dSchema,grant:RetainedCloneGrant) -> Result<(Mesh3dWriteToken,Reta...
    |        ^^^^^^^^^^^^
help: provide the argument
    |
 47 |     let token = mesh3d_begin(generation, generation, schema, /* RetainedCloneGrant */).expect("SVG mesh owner");
    |                                                            ++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:48)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:48:12
    |
 48 |     while !mesh3d_allocate_step(token).expect("SVG mesh allocation") {}
    |            ^^^^^^^^^^^^^^^^^^^^------- argument #2 of type `RetainedCloneGrant` is missing
    |
note: expected `Mesh3dWriteToken`, found `(Mesh3dWriteToken, _)`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:48:33
    |
 48 |     while !mesh3d_allocate_step(token).expect("SVG mesh allocation") {}
    |                                 ^^^^^
    = note: expected struct `Mesh3dWriteToken`
                found tuple `(Mesh3dWriteToken, RetainedCloneProgress)`
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:210:8
    |
210 | pub fn mesh3d_allocate_step(token: Mesh3dWriteToken,grant:RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, Mesh3dFault> {
    |        ^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
 48 -     while !mesh3d_allocate_step(token).expect("SVG mesh allocation") {}
 48 +     while !mesh3d_allocate_step(/* Mesh3dWriteToken */, /* RetainedCloneGrant */).expect("SVG mesh allocation") {}
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:48)

```text
error[E0600]: cannot apply unary operator `!` to type `Mesh3dOwnershipStep`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:48:11
    |
 48 |     while !mesh3d_allocate_step(token).expect("SVG mesh allocation") {}
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
    |
note: `Mesh3dOwnershipStep` does not implement `Not`
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../📐️schema-faults-and-lease-types/🦀️.rs:167:1
    |
167 | pub struct Mesh3dOwnershipStep { pub complete:bool,pub progress:RetainedCloneProgress }
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Mesh3dOwnershipStep` is defined in another crate
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:50)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:50:27
    |
 50 |         mesh3d_write_vec3(token, Mesh3dField::Positions, position).unwrap();
    |         ----------------- ^^^^^ expected `Mesh3dWriteToken`, found `(Mesh3dWriteToken, _)`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `Mesh3dWriteToken`
                found tuple `(Mesh3dWriteToken, RetainedCloneProgress)`
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:214:8
    |
214 | pub fn mesh3d_write_vec3(token: Mesh3dWriteToken, field: Mesh3dField, value: [f32; 3]) -> Result<(), Mesh3dFault> {
    |        ^^^^^^^^^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:53)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:53:27
    |
 53 |         mesh3d_write_vec3(token, Mesh3dField::Normals, normal).unwrap();
    |         ----------------- ^^^^^ expected `Mesh3dWriteToken`, found `(Mesh3dWriteToken, _)`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `Mesh3dWriteToken`
                found tuple `(Mesh3dWriteToken, RetainedCloneProgress)`
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:214:8
    |
214 | pub fn mesh3d_write_vec3(token: Mesh3dWriteToken, field: Mesh3dField, value: [f32; 3]) -> Result<(), Mesh3dFault> {
    |        ^^^^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:56)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:56:26
    |
 56 |         mesh3d_write_u32(token, Mesh3dField::Indices, index).unwrap();
    |         ---------------- ^^^^^ expected `Mesh3dWriteToken`, found `(Mesh3dWriteToken, _)`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `Mesh3dWriteToken`
                found tuple `(Mesh3dWriteToken, RetainedCloneProgress)`
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:279:8
    |
279 | pub fn mesh3d_write_u32(token: Mesh3dWriteToken, field: Mesh3dField, value: u32) -> Result<(), Mesh3dFault> {
    |        ^^^^^^^^^^^^^^^^
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:59)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:59:27
    |
 59 |         mesh3d_write_edge(token, edge).unwrap();
    |         ----------------- ^^^^^ expected `Mesh3dWriteToken`, found `(Mesh3dWriteToken, _)`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `Mesh3dWriteToken`
                found tuple `(Mesh3dWriteToken, RetainedCloneProgress)`
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:235:8
    |
235 | pub fn mesh3d_write_edge(token: Mesh3dWriteToken, value: [[f32; 3]; 2]) -> Result<(), Mesh3dFault> {
    |        ^^^^^^^^^^^^^^^^^
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:61)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../../🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/../../../../🧪️tests/📤️svg-export/🦀️.rs:61:28
    |
 61 |     let mesh = mesh3d_seal(token).expect("SVG mesh lease");
    |                ----------- ^^^^^ expected `Mesh3dWriteToken`, found `(Mesh3dWriteToken, _)`
    |                |
    |                arguments to this function are incorrect
    |
    = note: expected struct `Mesh3dWriteToken`
                found tuple `(Mesh3dWriteToken, RetainedCloneProgress)`
note: function defined here
   --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/📦️packages/🦀️rust/../../🏛️mesh-authority-and-api/🦀️.rs:329:8
    |
329 | pub fn mesh3d_seal(token: Mesh3dWriteToken) -> Result<Mesh3dLease, Mesh3dFault> {
    |        ^^^^^^^^^^^
```
