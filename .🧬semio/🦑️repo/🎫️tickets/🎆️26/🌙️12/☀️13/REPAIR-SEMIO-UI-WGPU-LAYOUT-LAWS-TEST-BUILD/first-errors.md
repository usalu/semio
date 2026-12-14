# 🩹 First Errors of `semio-ui-wgpu-layout-laws` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:54:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-ui-wgpu-layout -p semio-ui-wgpu-layout-laws -p semio-ui-wgpu-widget-kit -p semio-ui-wgpu-light -p semio-ui-layout -p semio-ui-declaration -p semio-ui -p semio-ui-text -p semio-ui-border-presentation -p semio-ui-render-shader-contract -p semio-ui-backend-vulkan -p semio-ui-backend-metal -p semio-ui-backend-webgpu -p semio-ui-backend-d3d12 -p semio-ui-render -p semio-ui-render-packet -p semio-ui-render-device -p semio-ui-render-interaction -p semio-ui-render-text -p semio-ui-host -p semio-ui-host-tests -p semio-ui-raster-owner -p semio-ui-runtime-reconcile-cursor -p semio-ui-runtime-reconcile`

## Error 1 (🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:28)

```text
error[E0616]: field `grids` of struct `semio_ui_wgpu_layout::flex::FlexTree` is private
  --> 🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:28:292
   |
28 | ....unwrap();}let mut owner=FlexTree::new();assert!(owner.grids.try_push(Some(Box::new(grid))).is_ok());owner});
   |                                                           ^^^^^ private field
```

## Error 2 (🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:31)

```text
error[E0616]: field `grids` of struct `semio_ui_wgpu_layout::flex::FlexTree` is private
  --> 🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:31:83
   |
31 | ...   let depth=owner.next_close_depth_demand().unwrap();let original=owner.grids.last().and_then(Option::as_deref).map(|grid|grid a...
   |                                                                             ^^^^^ private field
```

## Error 3 (🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:32)

```text
error[E0616]: field `grids` of struct `semio_ui_wgpu_layout::flex::FlexTree` is private
  --> 🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:32:452
   |
32 | ...ted_bytes,heap.released_bytes),(0,0));assert_eq!(owner.grids.last().and_then(Option::as_deref).map(|grid|grid as*const _),origina...
   |                                                           ^^^^^ private field
```

## Error 4 (🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:718)

```text
error[E0616]: field `flows` of struct `semio_ui_wgpu_layout::flex::FlexTree` is private
   --> 🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:718:37
    |
718 |             let flow = fixture.flex.flows.get(index).expect("leaf flow");
    |                                     ^^^^^ private field
```

## Error 5 (🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:723)

```text
error[E0616]: field `flows` of struct `semio_ui_wgpu_layout::flex::FlexTree` is private
   --> 🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:723:29
    |
723 |     let flow = fixture.flex.flows.get(0).expect("container flow");
    |                             ^^^^^ private field
```

## Error 6 (🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:724)

```text
error[E0616]: field `grids` of struct `semio_ui_wgpu_layout::flex::FlexTree` is private
   --> 🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🔬️flex-unit/../../../../../../🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs:724:53
    |
724 |     let mut style = oracle_style(flow, fixture.flex.grids.get(0).and_then(|grid| grid.as_deref()));
    |                                                     ^^^^^ private field
```
