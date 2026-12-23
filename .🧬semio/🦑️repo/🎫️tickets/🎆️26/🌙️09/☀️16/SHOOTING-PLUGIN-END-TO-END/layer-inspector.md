# Layer inspector over the model's real source layers

## Mechanism
The World3d scene host reports the layers of each GLB it decoded (like `registerBrushMesh`): one path for data URLs and catalogue URLs, both renderers, no third decoder in the plugin.

- Mesh entry carries `layersToken` (FNV-1a 64 of the url) only while the transient lacks it.
- Host answers `registerSourceLayers {surfaceId, windowId, token, layers, truncated}`; the url is never echoed. At most 256 names and 32768 encoded bytes.
- Plugin keeps 8 models in a local, non-persisted transient (`✏️editor/🫧️transient`), names sorted.

## Behaviour (svg shots, model = active asset)
- "Layers": one visibility switch per named layer, labelled `name → target`.
- "Layer styles": closed group per layer: target, merge into, line color, width, fill color, reset (when mapped).
- "Not in this model": orphan mappings with a remove button.
- Unread model: note, existing mappings stay editable. No mapping remains the default.
- A mapping appears on the first change and disappears once it changes nothing.
- Fields: `layerMapping:<property>:<source>`, `removeLayerMapping:<source>`. `addLayerMapping` and the `source` property are gone.
- Unnamed layer: not listed. Names too long for a 512-byte field: read-only row.

## Checks
- `source-layer-list-check.py`, `layer-inspector-logic-check.py` (rustc isolation): pass.
- Source-layer bun test: 14 pass. `run-typescript-suite.py`: 203 pass, 15 fail, all in IconRenderHost `line-visibility` / `clean-drawing` (not touched here).
- `tsc` on World3dHost: no diagnostics about the new code; the run reports unrelated errors, among them missing `📐️working-plane`, `🔍️view-fit` imports.

## Not compiled / not run
All crate code: shooting editor (and its Rust tests), world scene/components/interaction/bridge/host crates, wgpu renderer. No browser or native run.
