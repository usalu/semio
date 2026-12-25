# 🩹 First Errors of `semio-renderer-wgpu-dock-laws` (tests)

Workspace `Cargo.toml`, revision `tree-20261224T1200`, checked on g1-m20 at 2026-12-24T14:56:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-program-exchange -p semio-renderer-wgpu-hub-first-run -p semio-renderer-camera -p semio-os-node-graph -p semio-os-node-graph-component -p semio-renderer-wgpu-icon-export-vector -p semio-renderer-wgpu-icon-export -p semio-renderer-projected-linework -p semio-renderer-wgpu-dock-laws -p semio-framework-artifact-workflow-run-admission -p semio-framework-artifact-workflow-run -p semio-framework-artifact-workflow-run-tests -p semio-framework-artifact-workflow-workflow -p semio-framework-artifact-workflow-workflow-snapshot -p semio-framework-artifact-workflow-workflow-graph -p semio-framework-artifact-workflow-workflow-schema-laws -p semio-framework-artifact-workflow-workflow-schema -p semio-plugin-time-travel -p semio-plugin-time-travel-turns -p semio-plugin-time-travel-panel -p semio-plugin-tool-run-operations -p semio-plugin-tool-run`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🔬️laws/../🔬️wgpu-unit/🛠️actions-utilities-and-tab-actions/🦀️.rs:52)

```text
error[E0433]: cannot find module or crate `semio_renderer_wgpu_shell_dock` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🔬️laws/../🔬️wgpu-unit/🛠️actions-utilities-and-tab-actions/🦀️.rs:52:24
   |
52 |         let resolved = semio_renderer_wgpu_shell_dock::resolve_window_utilities(&app, kind);
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_renderer_wgpu_shell_dock`
   |
help: there is a crate or module with a similar name
   |
52 -         let resolved = semio_renderer_wgpu_shell_dock::resolve_window_utilities(&app, kind);
52 +         let resolved = semio_renderer_wgpu_dock::resolve_window_utilities(&app, kind);
   |
```
