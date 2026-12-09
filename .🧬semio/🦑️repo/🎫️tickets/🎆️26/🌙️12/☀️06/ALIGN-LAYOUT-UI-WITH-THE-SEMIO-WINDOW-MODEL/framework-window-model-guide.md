# Framework Window Model Guide

Paths are abbreviated. Base for the builder: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/`.

1. App tools: `AppBuilder::tool(ToolDefinition)` (`🎬️actions-commands-and-tools/🦀️.rs:214`). Modes list them in `ModeDefinition.tools`. Live tool settings come from `ArtifactEditor::tool_measures`. The session holds `ViewModel.active_tool_id`.
2. Window utilities: `AppBuilder::utility(UtilityDefinition)` plus `WindowKindDefinition.utilities`. The session holds `ViewModel.active_utility_id` for each window.
3. App commands: `AppBuilder::command(CommandDefinition)`, `command_args`, `mutation_command` and `shell_command`.
4. Window actions: `WindowKindDefinition.actions` or `window_kind_action_refs`, plus the `action_*` builder helpers.
5. Window options and config: `WindowOptions`, `WindowMeasure` and `ArtifactEditor::window_measures`. A per-window config uses the `WindowConfigOwner` trait (`🪟️window/🎚️config/📜️contract/📐️owner-contract-and-mutation/🦀️.rs`), registered through `register_window_config_owners` with `WindowConfigOwnerRegistry`. An update is addressed with `WindowConfigMutation::of::<O>(window_id, mutation)`. Raster example: `raster_navigation_owner!` and `🪟️windows/🖼️composite/🎚️config/🦀️.rs`.
6. Window kinds: one `body_key` for each kind, and the body returns content only.
7. Chrome: the Inspector is a panel tab (`framework.panel.inspection`). The Utilities, Measures and Actions rails are host chrome: React `🖱️ui/🧱️elements/🪟️Window/🟦️.tsx`, WGPU `WindowPaneChip`.
8. Renderers: React `🏛️ShellHost/.../🧰️utility-and-tool-activation/🟦️.ts` (`handleSetActiveToolAction`, `handleSetActiveUtilityAction`). WGPU uses `refresh_tool_measures` and `refresh_window_measures`. A plugin never renders its own tool or utility buttons.
9. Raster test templates: `🎭️modes/✏️edit/🧪️tests/🔬️unit/🦀️.rs` (`edit_mode_exposes_app_tools`), `🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws` (`window-authority.json`), `🪟️windows/🖼️composite/🎚️config` (owner tests), and the `🎮️commands/🎯️recenter-composite` fixture.
