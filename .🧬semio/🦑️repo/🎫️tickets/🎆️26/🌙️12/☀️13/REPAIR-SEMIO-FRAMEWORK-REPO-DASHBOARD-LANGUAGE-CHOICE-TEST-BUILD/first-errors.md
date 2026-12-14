# 🩹 First Errors of `semio-framework-repo-dashboard-language-choice` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:41:06Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core -p semio-framework-repo-dashboard-cli -p semio-framework-repo-dashboard-core -p semio-framework-repo-dashboard-launch -p semio-framework-repo-tickets -p semio-framework-repo-tickets-core -p semio-framework-repo-goals -p semio-framework-repo-test-runner -p semio-framework-repo-workspace -p semio-framework-repo-installation -p semio-framework-repo-metrics`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🌐️language-choice/📦️packages/🦀️rust/../../🦀️.rs:2)

```text
error: extern location for semio_ui_tui_core is not a file: .cache/b/r/m/u/l/p84d36/debug/build/semio-ui-tui-core/9ca51ec2f323f706/out/libsemio_ui_tui_core-9ca51ec2f323f706.rmeta
 --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🌐️language-choice/📦️packages/🦀️rust/../../🦀️.rs:2:5
  |
2 | use semio_ui_tui_core::event::{mods,Event,Key,MouseButton,MouseKind};
  |     ^^^^^^^^^^^^^^^^^
```
