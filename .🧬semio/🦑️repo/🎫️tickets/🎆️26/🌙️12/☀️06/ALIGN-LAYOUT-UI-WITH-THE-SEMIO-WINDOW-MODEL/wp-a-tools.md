# Work Package A: Tools

All paths are relative to `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` (the editor).

## Changes
- `select` (key v) and `transform` (key t) are app tools. They moved from `🎭️modes/✏️edit/🪟️windows/📐️blueprint/🪛️utilities/` to `🎭️modes/✏️edit/🛠️tools/{🖱️select,🔄️transform}` (the raster layout). `🛠️tools/🦀️.rs` mounts both and exports `LAYOUT_TOOLS`. `UTILITY_ID` became `TOOL_ID`; `definition()` returns a `ToolDefinition`.
- The edit mode lists both tools (`ModeDefinition.tools`). `🧱️create-layout-app` registers them with `.tool(...)`. The Blueprint `utilities` list excludes both (fixture key `blueprintUtilityExcludes`).
- `active_utility` is gone from `LayoutWindowConfig`, its patch, diff, inverse, exchange, byte accounting, and the JSON, GraphQL, TS and proto twins and the window fixture.
- `🖼️canvas`: `canvas_layers`, `gumball_layers` and `prepare_render_work` take `active_tool: &str`. `🕹️layout-play-app` reads `view_state.active_tool_id` (default `select`) and passes it; config is never mutated. The pointer and gumball commands never read the utility, so only their imports changed.
- The `meta:utility` layer keeps its host contract name and carries the tool id.
- Path mounts and imports updated in the commands crate and its companion tests, the render-work test, the TS oracle references (`📋️project.json`, `typescript-package-commands`) and `scalar-config-cohort.json`.
- Tests: fixture `🎭️modes/✏️edit/🧪️tests/🧫️fixtures/tools.json`, Rust test `edit_mode_exposes_select_and_transform_as_app_tools`, TS oracle `🎭️modes/✏️edit/🧪️tests/🔬️unit/🔮️oracle.ts` (registered next to the transform oracle). Canvas, transform and window-config tests are updated.

## Decisions and gap
- Tool settings for transform handles are real app-wide settings: `LayoutConfig` (app config), the `setTransformHandle` command, `tool_measures` and the `meta:gumball` layer reading the config. See `tools-notes.md`. `TransformToolOptions` is removed.
- No tool-switch `HostEvent` exists; only `UtilityChanged`.
