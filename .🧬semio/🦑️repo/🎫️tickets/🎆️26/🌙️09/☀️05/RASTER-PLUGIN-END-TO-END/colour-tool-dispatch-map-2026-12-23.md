# Tool dispatch map for new raster tools (read only trace, 2026-12-23)

`E` = `…/✳️any/✏️editor`, `F` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`, `W` = `…/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d`, `R` = `…/🧱️elements/🖌️Paint2dHost`.

## Add a toolbar tool
1. `E/🎭️modes/✏️edit/🦀️.rs` `RASTER_TOOLS` (length too) and its test `E/🧪️tests/🔬️unit/🧭️layer-and-camera-laws/🦀️.rs:170`.
2. `E/🛠️tools/🦀️.rs` options arm (sliders in `🖌️brush/🦀️.rs`, `on_change: raster_measure_action`).
3. `E/🔌️app-assembly/🦀️.rs:326-334` `ToolDefinition` (label, icon, key). Taken keys: v m l w b e g i; app keybindings include `x [ ] mod+a mod+d mod+e mod+g mod+j mod+z`.
4. `F/🖥️raster-host/🦀️.rs:170-220` pointer arms and overlay `:350-376`; `F/✍️gesture/🦀️.rs` payloads and `action()`.
5. `R/✍️editing/🟦️.tsx`: `surfaceTools` :47-58, pointer :347-431, keyboard :312-346, overlay :214-254.
6. Keyboard: `F/⌨️keyboard/🦀️.rs` `PixelKeyTool::from_utility` :115-141, `pixel_key_down` :200-268.
7. New command: `app_commands!` in `E/🎮️commands/🦀️.rs`, bridge arm `E/🔁️action-bridge/🦀️.rs`, `command`/`action_describe`/`action_interactive_job` in app-assembly.
8. Retained command: `E/🧵️retained-commands/🦀️.rs` `RASTER_PIXEL_EDIT_TOOL_IDS` and `raster_retained_accepts`, proofs/admission `E/🖥️app/🦀️.rs:52-88`, `:200-251`.

Stroke path to copy: `R` or `W` gesture → `paintStroke` → bridge → `PaintStrokeWork` (`E/🎮️commands/🖌️paint-stroke`), window transient preview, one commit on release, abort on blur/capture loss/tool change (`E/🖥️app/🦀️.rs:329-349`).

## Gaps found for existing tools
- Eraser works in both hosts. Its in-flight preview is white, not transparent; hardness is not previewed.
- Picker works; in mask mode wgpu pointer sampling writes the brush colour (React writes the mask value), and wgpu keyboard sampling does nothing (`F/⌨️keyboard/🦀️.rs:209`).
- Alt is not passed to `F/🖥️raster-host` pointer down nor to `W` `paint2d_pointer_button_into` (needed for the clone source).
- Possible double handling of `[` `]`, `mod+a`, `mod+d`, Delete between `R` and app keybindings (not verified).
