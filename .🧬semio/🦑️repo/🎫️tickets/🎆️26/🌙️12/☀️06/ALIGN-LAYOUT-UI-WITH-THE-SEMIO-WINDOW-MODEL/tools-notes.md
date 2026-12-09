# Transform Tool Settings: App-Wide Handle Toggles

All paths are relative to `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` (the editor).

## Design
- The four gumball handles of the Transform tool (move axes, rotate, scale axes, uniform scale) are persisted **app config**, not window config and not tool state. One setting applies to every window, as the window model requires for tools.
- `LayoutPlayApp` has `type Config = LayoutConfig` and `type ConfigMutation = LayoutConfigMutation`; `NoConfig` and `NoConfigMutation` are gone from the editor, commands, panels, clipboard and tests (the viewer keeps its own empty lane).
- `LayoutConfig` holds `transform_move_axes`, `transform_rotate`, `transform_scale_axes`, `transform_scale_uniform`, all `true` by default. `TransformHandle` (`move-axes`, `rotate`, `scale-axes`, `scale-uniform`) is the id vocabulary shared by the command, the mutation, the measures and the host gumball keys (`moveAxes`, `rotate`, `scaleAxes`, `scaleUniform`).
- Like Raster's `RasterConfig`: a sparse diff (`LayoutConfigDiff`) with absorb, apply and inverse; one operation enum (`LayoutConfigMutation::SetTransformHandle { handle, enabled }`) with descriptor, `ColdMutation` (an unknown handle yields an empty diff and a refused inverse), `ConfigApplyMutation::exchange` (swap, refusing an unknown handle), text (JSON) and binary operation codecs, DSL text and pack codecs, `ConfigRecord` and `ArtifactStoreSnapshot`.

## Where it lives
- `🎚️config/🦀️.rs`: the module, mounted by the `commands-2` crate (the lowest crate holding commands) as `config` and re-exported by the `commands` crate. It is the only home the commands, panels, clipboard and the app share.
- `🎚️config/🧬️schema/{🦀️.rs,🟦️.ts,🔗️.graphql,🔣️.json,🛰️.proto}`: the hand-authored schema twins (they replace the generated `NoConfig` projection) and `app_schema_descriptor()`, returned by `LayoutPlayApp::app_schema()` together with the unchanged presence twin. The Rust twin derives `ArtifactSchema`; the JSON twin also types the mutation; the TS twin parses the config, applies the mutation and projects the visible handles.
- `🎮️commands/🎛️set-transform-handle/🦀️.rs`: the app command `setTransformHandle { handle, enabled }`. It validates the handle (fault `layout.transform.handle-invalid`, localized in `fault_notices`) and emits `Emit::config(..)`; it never touches the document or a window. It is declared in the manifest (`🧱️create-layout-app`), bridged (`🔀️args-bridge`), listed as a retained tool with the `Config` publication lane (`🧵️retained-command-factories`) and routed as a no-op window step.
- `🦀️.rs`, `🕹️layout-play-app/🦀️.rs`: the `LayoutCommand` row, `build_config_store_one_item_preparation_factory` (config-apply factory, as Raster) and `app_schema`.

## Settings surface
- `🎭️modes/✏️edit/🛠️tools/🔄️transform/🦀️.rs::measures(config, locale)` builds one group "Handles" / "Griffe" with four toggles, labelled in English and German ("Move axes" / "Verschiebeachsen", "Rotate" / "Drehen", "Scale axes" / "Skalierachsen", "Uniform scale" / "Gleichmäßig skalieren"). Each toggle's `on_change` is `setTransformHandle` with the inverted state.
- `LayoutPlayApp::tool_measures` returns that group under the tool id `transform`; the framework shows it as the tool's settings. `select` has none. `TransformToolOptions` and `options()` are removed.

## Canvas
- `canvas_layers`, `gumball_layers` and `prepare_render_work` take `app: &LayoutConfig` (read from `ConfigView::snapshot` by both windows and the render work). The `meta:gumball` layer's `config` is `LayoutConfig::gumball_host_config()`. When no handle is armed the layer is omitted, so a disarmed handle is neither drawn nor hit-testable. The host gumball already honours the per-handle flags.

## Verification
- Language-agnostic fixture `🎚️config/🧪️tests/🧫️fixtures/transform-handles.json`, generated and checkable by the independent oracle `transform-handles-oracle.py` in this folder (`python3 transform-handles-oracle.py <fixture>` writes, `--check <fixture>` compares).
- Rust: `🎚️config/🧪️tests/🔬️unit/🦀️.rs` (toggles to visible handles through diff and apply, inverse and exchange laws, refusals, DSL and operation codec round trips) and the canvas test `canvas_layers_draw_only_the_handles_the_app_config_arms` (the same fixture drives the layer and validates it against the host gumball schema). The transform tool unit test checks the EN and DE measures.

## Notes
- A tool switch is still not a `HostEvent`; only `UtilityChanged` exists. A gesture open during a tool switch ends on its pointer-up, blur or capture loss, as before.
