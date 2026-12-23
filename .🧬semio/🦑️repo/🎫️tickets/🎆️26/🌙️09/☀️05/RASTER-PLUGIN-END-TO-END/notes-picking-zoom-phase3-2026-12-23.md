# Auto-select (move tool) and zoom tool (phase 3, build freeze)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `P` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`,
`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `W` = `R/⚙️EngineCanvas/🎯️targets/🧊️wgpu`.

## What existed

- Click picking existed only as bounding-box hits (`P/🎯️picking`, ignores alpha, mask, clipping, lock) for the selection tools. The move tool moved the selection wherever it was pressed.
- Zoom existed as wheel, pinch and `+ - 0`. No zoom tool.

## New files (nothing mounts them)

- `P/👆️auto-pick/{🦀️.rs,🟦️.ts,🧪️tests/🟦️.ts}`: alpha picking, selection rule, pending selection.
- `P/🔍️zoom/{🦀️.rs,🟦️.ts,🧪️tests/🟦️.ts}`: zoom math, pointer gesture, keyboard rectangle.
- `P/🕹️navigation-tool/🦀️.rs`: `impl RasterHost` glue.
- `P/🧪️tests/🧫️fixtures/{👆️auto-pick,🔍️zoom}/🔣️.json`, `P/🧪️tests/🔬️unit/{👆️auto-pick,🔍️zoom}/🦀️.rs` (the crate roots mount them).
- `R/🖌️Paint2dHost/✍️editing/🔍️zoom/{🟦️.tsx,🧪️tests/🟦️.tsx}`.

## Behaviour

- Picked: topmost visible, unlocked pixel layer whose composited alpha at the point is at least half an 8-bit step; nearest sampling, transform, mask (linked, unlinked, inverted, disabled), clipping run, group transform/mask/opacity. Locked layers are picked through but still clip.
- Press on an unselected layer selects it and drags it in the same gesture. A selected layer or selected group around it keeps the selection. Shift toggles. Empty canvas keeps the selection. A pixel selection suppresses picking.
- View option "Auto-select layer" (default on); Ctrl/Cmd inverts it for one press. Keyboard: Enter picks at the view centre, Shift+Enter toggles; the option is a toggle row in the inspector.
- Zoom (`z`): click ×2, Alt-click ×½, drag zooms to the rectangle. Enter, Alt+Enter, Shift+arrows open/resize a rectangle, arrows move it, Enter zooms to it, Escape drops it; without a rectangle arrows pan.

## Edits to apply (in order)

### 1. Two crates

`P/👆️auto-pick/📦️packages/🦀️rust/Cargo.toml`:

```toml
[package]
workspace = "../../../../../.."
name = "semio-framework-surface-paint-auto-pick"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Surface paint: the topmost layer with pixels under a point"

[package.metadata.semio]
role = "framework"
id = "surface-paint-auto-pick"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-pixels = { path = "../../../../../🔲️pixels/📦️packages/🦀️rust" }

[dev-dependencies]
serde_json = { workspace = true }
```

`P/🔍️zoom/📦️packages/🦀️rust/Cargo.toml`: the same header with name `semio-framework-surface-paint-zoom`, id `surface-paint-zoom`, description "Surface paint: the zoom tool", `[lib] path = "../../🦀️.rs"`, no `[dependencies]`, the same `[dev-dependencies]`.

`🧰️framework/Cargo.toml`, `members`, after `"🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust",`:

```toml
    "🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/📦️packages/🦀️rust",
    "🔨️modules/🗺️surface/🎨️paint/🔍️zoom/📦️packages/🦀️rust",
```

Add `package.json` / `📋️project.json` as sibling pixel crates have them, if the repo gate asks. Then update the lock files offline (brief, Builds).

`P/📦️packages/🦀️rust/Cargo.toml`, `[dependencies]`:

```toml
semio-framework-surface-paint-auto-pick = { path = "../../👆️auto-pick/📦️packages/🦀️rust" }
semio-framework-surface-paint-zoom = { path = "../../🔍️zoom/📦️packages/🦀️rust" }
```

### 2. Surface paint

Line budget first: the repo's own `limitsMeasureCrateV1` reports `semio-framework-surface-paint` at 4315 active lines of 4000 (before this work). The mount below adds about 200. Move something out (for example `P/🎯️picking`) or settle the budget with its owner.

`P/🦀️.rs`, after `mod content_tool; pub use content_tool::ContentEdit;`:

```rust
#[path = "🕹️navigation-tool/🦀️.rs"]
mod navigation_tool;
pub use semio_framework_surface_paint_auto_pick::PickHit;
```

`P/🕹️transform-tool/🦀️.rs`, after `fn parse_selection(..)`:

```rust
impl TransformTool {
    pub(super) fn modifiers(&self) -> Modifiers {
        self.modifiers
    }
}
```

and inside `impl RasterHost`, after `fn pointer_alt`:

```rust
    /// ✂️ Whether the primary selected layer holds the pixel selection the move tool would drag.
    pub(super) fn transform_selects_pixels(&self) -> bool {
        self.transform.selection.as_ref().is_some_and(|selection| self.selected_ids.first() == Some(&selection.layer_id))
    }

    /// 👁️ Puts every previewed layer back before the picture is read.
    pub(super) fn transform_show(&mut self) {
        self.transform_hide(Vec::new());
        self.transform_punch(None);
    }
```

`P/🖥️raster-host/🦀️.rs`:

- struct, after `pub(super) content: content_tool::ContentToolState,`: `pub(super) navigation: navigation_tool::NavigationTool,`
- `new()`, after `content: Default::default(),`: `navigation: Default::default(),`
- `P/🧹️host-retirement/🦀️.rs` destructures `RasterHost` exhaustively: after `transform: _,` add `navigation: _,`.
- `pointer_down_screen`: replace `"transformMove" | "transformFree" | "transformCrop" => self.transform_pointer_down(sx, sy),` with

```rust
                "transformMove" => {
                    self.auto_pick_pointer_down(sx, sy);
                    self.transform_pointer_down(sx, sy);
                }
                "transformFree" | "transformCrop" => self.transform_pointer_down(sx, sy),
                "zoomCanvas" => self.zoom_pointer_down(sx, sy),
```

- `pointer_move_screen`, after `self.content_pointer_move(sx, sy);`: `self.zoom_pointer_move(sx, sy);`
- `pointer_up_screen`: `if !self.panning { self.transform_pointer_up(sx, sy); self.content_pointer_up(sx, sy); self.zoom_pointer_up(sx, sy); }`
- `pointer_cancel_screen`, after `self.content_cancel();`: `self.zoom_cancel();`
- `set_active_utility`: add `self.zoom_cancel();` inside the `!=` block.
- `sync_interaction`: replace `self.selected_ids = selected_ids.to_vec();` with `self.selected_ids = self.resolved_selection(selected_ids);`
- `build_current_scene`, after `self.append_view_aids(&mut scene);`: `self.zoom_overlay(&mut scene);`

`P/⌨️keyboard/🦀️.rs`, `pixel_key_down`, before `if let Some(outcome) = self.transform_key(input, locale) {`:

```rust
        if let Some(outcome) = self.zoom_key(input, locale) {
            return outcome;
        }
        if let Some(outcome) = self.auto_pick_key(input, locale) {
            return outcome;
        }
```

`P/🌐️wasm-session/🦀️.rs`, after `pick_targets_at_screen_json`:

```rust
    #[wasm_bindgen(js_name = pickLayerAtScreenJson)]
    pub fn pick_layer_at_screen_json(&self, sx: f64, sy: f64) -> String {
        self.state.borrow().host.pick_layer_at_screen(sx, sy).map_or_else(|| "null".into(), |hit| serde_json::json!({ "id": hit.id, "groups": hit.groups }).to_string())
    }
```

### 3. wgpu renderer

`W/🖌️paint2d/🦀️.rs`, before `flush_paint2d_edit`:

```rust
/** 👆️ Publishes the selection a move-tool pick asks for, and takes it. */
fn flush_paint2d_selection(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(ids) = with_raster_host_mut(&scene.host_id, |host| host.selection_edit().map(<[String]>::to_vec)).flatten() else {
        return Ok(false);
    };
    let merge = paint2d_merge_mode(false, false);
    let targets = interaction_targets_json(PAINT2D_LAYER_GRANULARITY, &ids);
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "interactionSelect", "domainId", PAINT2D_INTERACTION_DOMAIN, "targets", &targets, "merge", merge, "method", "pick"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    write_interaction_select(&mut batch, &scene.controller_id, PAINT2D_INTERACTION_DOMAIN, &targets, merge)?;
    batch.publish()?;
    with_raster_host_mut(&scene.host_id, |host| host.take_selection_edit());
    Ok(true)
}
```

and in `flush_paint2d_edit` (selection goes first, `nudgeLayer` acts on it):

```rust
    let transformed = flush_paint2d_selection(scene, input)? | flush_paint2d_transform(scene, input)? | flush_paint2d_content(scene, input)?;
```

Check by reading that the caller of `paint2d_pointer_modifiers` passes Ctrl or Meta as `ctrl`.
`W/🧩️engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs`, after `changed |= host.set_view_aids(..);`: `changed |= host.set_auto_select(aids.auto_select);`

The known open item from the transform notes still holds: wgpu does not forward Escape to paint2d, so Escape on the zoom rectangle does not arrive there.

### 4. The view option `autoSelect`

- `X/✏️editor/🎚️config/🦀️.rs`, `RasterViewAids`: after `snapping` add `#[state(config)] pub auto_select: bool,`; default `.., snapping: true, auto_select: true }`.
- `X/✏️editor/🎚️config/🧬️schema/🔣️.json` (`RasterViewAids`) and `🎚️config/🧭️view-aids/🧬️schema/🔣️.json`: add `"autoSelect"` to `required` and `"autoSelect": {"type": "boolean"}` to `properties`.
- `.../🔗️.graphql` `type RasterViewAids`: `autoSelect: Boolean! @state(class: CONFIG)`. `.../🛰️.proto`: `bool auto_select = 6;`. `.../🟦️.ts`: add `autoSelect:boolean` to the interface, `"autoSelect"` to the closed-field list, `autoSelect:rasterRasterConfigGuardBoolean(row.autoSelect,`${at}.autoSelect`)` to the result.
- `X/✏️editor/🎮️commands/🧭️view-aids/🦀️.rs`: in `apply`, `"autoSelect" => &mut next.auto_select,`; in `RASTER_VIEW_AID_COMMANDS` `setViewAid` descriptions read "Switches rulers, grid, guides, snapping or auto-select, ..." / "Schaltet Lineale, Raster, Hilfslinien, Einrasten oder die automatische Ebenenwahl um ...".
- Same folder, tests: `🔬️unit/🦀️.rs` `aids()` gets `auto_select: row["autoSelect"].as_bool().unwrap()`; every settings object in `🧫️fixtures/🔣️.json` gets `"autoSelect": true`.
- `X/✏️editor/🎚️config/🧪️tests/🔬️unit/🟦️.ts`: add `autoSelect:true` to its `viewAids`.
- `X/✏️editor/🧰️scene-helpers/🦀️.rs`: `Paint2dViewAids {.., snapping:runtime.view_aids.snapping,auto_select:runtime.view_aids.auto_select}`.
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs`, `Paint2dViewAids`: field `pub auto_select:bool,`; default `auto_select:true`; `to_value` `value_push(&mut entries,"autoSelect",&self.auto_select);`; `from_value` add `"autoSelect"` to `editing_fields` and `auto_select:value_decode(&entries,"autoSelect")?`.
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📄️documents/🟦️.ts`: add `autoSelect` (boolean) to the view-aids type and its parser. Search JSON fixtures for `gridSpacing` and add `"autoSelect": true`.
- `R/🖌️Paint2dHost/📏️view-aids/🟦️.tsx`: `ViewAids` gets `autoSelect: boolean`, `DEFAULT_VIEW_AIDS` `autoSelect: true`; its test passes `autoSelect: true`.
- `X/✏️editor/🗣️terminology/🦀️.rs`, after `snapping:`:

```rust
        auto_select: native_en "Auto-select layer", native_de "Ebene automatisch wählen", reuse_en "Auto-select layer", reuse_de "Ebene automatisch wählen";
```

- `X/✏️editor/📌️panels/🔍️inspection/🧭️view-aids/🦀️.rs`: add `("view-auto-select", "autoSelect", labels.auto_select, aids.auto_select)` to the toggle array.

### 5. Tool registration

- `X/✏️editor/🎭️modes/✏️edit/🦀️.rs`: `RASTER_TOOLS: [&str; 22]`, append `"zoomCanvas"`; append to `RASTER_TOOL_DEFINITIONS`: `("zoomCanvas", ["Zoom", "Zoom"], "zoom-in", "z"),`.
- `X/✏️editor/🎭️modes/✏️edit/🧪️tests/🧫️fixtures/tools.json`: append `"zoomCanvas"`.
- Check byte budgets of the editor crates before (brief: admission limits).

### 6. React (after 1–4 are built into the wasm session)

`R/🪪️WasmSessionLoader/🟦️.tsx`: next to both `pickTargetsAtScreenJson(sx: number, sy: number): string;` add `pickLayerAtScreenJson(sx: number, sy: number): string;`.

`R/🖌️Paint2dHost/🟦️.tsx`:

- imports: `import { ZoomOverlay } from "./✍️editing/🔍️zoom/🟦️.tsx";`
- `noopPaint2dSession`: `pickLayerAtScreenJson: () => "null",`
- `PixelEditingOverlay` condition: add `&& scene.activeUtility !== "zoomCanvas"`.
- after the `TransformOverlay` line:

```tsx
      {!isNavigator && !isViewer && scene.activeUtility === "zoomCanvas" && <ZoomOverlay camera={cameraRef} container={containerRef} onCameraChange={(next, ended) => { previewCamera(next); if (ended) dispatchCamera(); }} onWheel={onWheel} />}
```

- `TransformOverlay` gets two more props: `autoSelect={scene.editingOptions.viewAids?.autoSelect ?? true} pick={at => JSON.parse(sessionRef.current?.pickLayerAtScreenJson(at[0], at[1]) ?? "null")}`.

`R/🖌️Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`:

- import `{ autoSelectArmed, pickedSelection, resolveSelection, type PendingSelection, type PickHit }` from `"../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/🟦️.ts"` and `{ world3dSelectionActionArgs }` from `"../../../🌐️World3dHost/🖱️interaction-domain-args/🟦️.ts"`.
- props: `readonly autoSelect: boolean;` and `readonly pick: (at: Point) => PickHit | null;`.
- replace the `selectedIds` memo with:

```tsx
  const incoming = useMemo<readonly string[]>(() => { try { return JSON.parse(selectionJson) as string[]; } catch { return []; } }, [selectionJson]);
  const [pending, setPending] = useState<PendingSelection | null>(null);
  const resolved = resolveSelection(pending, incoming);
  const resolvedKey = JSON.stringify(resolved.ids);
  const selectedIds = useMemo(() => JSON.parse(resolvedKey) as string[], [resolvedKey]);
  const picking = useRef(false);
  useEffect(() => { if (pending && !resolved.pending) setPending(null); });
```

- the effect on `[subjectKey]` becomes `useEffect(() => { setFocus(0); if (picking.current) picking.current = false; else gesture.current = null; }, [subjectKey]);`
- in `down`, replace the two lines from `const subject = subjects[0], inverse = ...` through the `none` guard with:

```tsx
    let subject = subjects[0], state = now.state;
    const pixels = !!selection && selection.layerId === selectedIds[0];
    if (tool === "transformMove" && !pixels && autoSelectArmed(autoSelect, event.ctrlKey || event.metaKey)) {
      const ids = pickedSelection(selectedIds, pick(at), event.shiftKey);
      if (ids) {
        picking.current = true;
        setPending({ previous: pending?.previous ?? incoming, ids });
        void dispatch("interactionSelect", world3dSelectionActionArgs("layers", "layer", ids, "replace"));
        subject = transformSubjects(documentJson, assetExtentsJson, ids, tool, paintTarget, null)[0];
        state = subject ? initialState(subject.frame) : null;
      }
    }
    const inverse = subject && invert2d(subject.world);
    if (!subject || !inverse || !state) { setAnnouncement(text?.none ?? ""); return; }
```

  and use `state` for `now.state` in the two lines after it (`hitTest`, `start:`).
- in `keyDown`, before the line `if (key === "Enter") { handled(); ... commit(); return; }`:

```tsx
    if (key === "Enter" && tool === "transformMove") {
      handled();
      const area = container.current?.getBoundingClientRect();
      const ids = area && !event.repeat ? pickedSelection(selectedIds, pick([area.width / 2, area.height / 2]), event.shiftKey) : null;
      if (ids) { setPending({ previous: pending?.previous ?? incoming, ids }); void dispatch("interactionSelect", world3dSelectionActionArgs("layers", "layer", ids, "replace")); }
      return;
    }
```

- add to `keys.transformMove`: EN " Enter selects the layer at the view centre, Shift and Enter add or remove it." DE " Eingabe wählt die Ebene in der Ansichtsmitte, Umschalt und Eingabe fügen sie hinzu oder entfernen sie."

The `dispatch` of the overlay adds `surfaceId`; confirm the `interactionSelect` merge value against `world3dSelectionActionArgs`' type when applying.

## Verified / not verified

- Run with bun: `P/👆️auto-pick/🧪️tests`, `P/🔍️zoom/🧪️tests`, `R/🖌️Paint2dHost/✍️editing/🔍️zoom/🧪️tests`: 34 pass, 0 fail (sharp and the shared compositor as picking oracles, d3-zoom for zoom, the overlay in jsdom).
- `tsc` over the new TS files: only `bun:test` type-declaration errors in the three test files.
- Rust: not compiled, not run. `rustfmt` parses the new files. The edits in this note are untested.
- Not run in a browser or app.
