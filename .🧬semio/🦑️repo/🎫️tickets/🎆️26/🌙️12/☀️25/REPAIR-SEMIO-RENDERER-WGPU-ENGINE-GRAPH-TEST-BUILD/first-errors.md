# 🩹 First Errors of `semio-renderer-wgpu-engine-graph` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m20 at 2026-12-25T11:17:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-canvas2d-host -p semio-renderer-wgpu-ui-engine-dump -p semio-renderer-wgpu-hub-contracts -p semio-renderer-wgpu-thread-isolation -p semio-renderer-wgpu-engine-attach -p semio-renderer-wgpu-host-plumbing -p semio-renderer-wgpu-native-probe -p semio-renderer-wgpu-shell-windows -p semio-renderer-wgpu-engine-graph -p semio-renderer-wgpu-shell-input -p semio-renderer-wgpu-canvas2d-paint -p semio-renderer-wgpu-shell-view-paint -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-native-platform -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-asset-authority -p semio-renderer-wgpu-kernel-retained -p semio-renderer-wgpu-shell-view-overlays -p semio-renderer-wgpu-engine-registry -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-session`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:438)

```text
error[E0599]: no method named `drop_palette_item` found for mutable reference `&mut DagHost` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:438:71
    |
438 |     node_graph_journalled_action(surface_id, controller_id, |dag| dag.drop_palette_item(raw, f64::from(x - bounds.x), f64::from(y -...
    |                                                                       ^^^^^^^^^^^^^^^^^ method not found in `&mut DagHost`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:446)

```text
error[E0599]: no associated function or constant named `delete_selection_row` found for struct `DagHost` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:446:81
    |
446 |     node_graph_journalled_action(surface_id, controller_id, flow::dag::DagHost::delete_selection_row)
    |                                                                                 ^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `DagHost`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:438)

```text
error[E0599]: no method named `drop_palette_item` found for mutable reference `&mut DagHost` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:438:71
    |
438 |     node_graph_journalled_action(surface_id, controller_id, |dag| dag.drop_palette_item(raw, f64::from(x - bounds.x), f64::from(y -...
    |                                                                       ^^^^^^^^^^^^^^^^^ method not found in `&mut DagHost`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:446)

```text
error[E0599]: no associated function or constant named `delete_selection_row` found for struct `DagHost` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕸️engine-graph/../../../🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🎥️scene-camera-and-drag-drop/🦀️.rs:446:81
    |
446 |     node_graph_journalled_action(surface_id, controller_id, flow::dag::DagHost::delete_selection_row)
    |                                                                                 ^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `DagHost`
```
