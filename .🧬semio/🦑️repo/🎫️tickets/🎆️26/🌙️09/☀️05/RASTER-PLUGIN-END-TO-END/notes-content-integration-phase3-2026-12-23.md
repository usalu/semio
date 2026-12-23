# Text and shape layers: pending integration (phase 3)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. `E` = `X/✏️editor`.
`F` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost`.

## State

New, unmounted, **never compiled** Rust (only the bun tests ran, 32 pass):

- `X/🧬️schema/🧬️mutations/🔤️change-layer-content/` (+ `X/🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/`)
- `E/🎮️commands/🔤️layer-content/` (planning crate, work crate, schema, TS twin, fixtures, tests)
- `E/🎮️commands/{🔤️add-text-layer,🔷️add-shape-layer,✏️edit-layer-content,🧱️rasterize-layer,✅️commit-text-edit,🔷️set-shape-kind}/🦀️.rs`
- `E/📌️panels/🔍️inspection/🔤️content/🦀️.rs`, `E/🎭️modes/✏️edit/🛠️tools/🔷️shape/🦀️.rs`
- `F/🔤️text-editor/` (`🟦️.tsx`, `📐️box/🟦️.ts`, fixtures, test)

Compile risk to check first: `ArtifactCommandWork: Send`, and `LayerContentWork` holds a `RasterContentRenderJob` (font jobs, `FontParagraphCursor`).

## 1. Layer model (owned by the other session)

`X/🧬️schema/📐️layer-model/🦀️.rs`, variant `Pixel`, after `image_key`:

```rust
        #[value(default, skip_serializing_if = "Option::is_none")]
        #[dsl(statements, block)]
        content: Option<semio_s_artifact_raster_raster_content::RasterLayerContent>,
```

`retire_raster_layer` retires `content`. Model `Cargo.toml`: `semio-s-artifact-raster-raster-content = { workspace = true }`.

`X/🧬️schema/🖼️asset-content-and-patch/🦀️.rs` (same derives as `RasterMaskContent`):

```rust
/// 🔤️ Replaces a pixel layer's content; `content: None` leaves plain pixels.
pub struct RasterLayerContentChange {
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(statements, block)]
    pub content: Option<semio_s_artifact_raster_raster_content::RasterLayerContent>,
}
```

and in `RasterLayerPatch`: `#[dsl(block)] #[value(default, skip_serializing_if = "Option::is_none")] pub layer_content: Option<RasterLayerContentChange>,`.
The committed diff vector spells it `"layerContent":{"content":null}`; adjust the vector to whatever the encoder prints for an absent member.

- `X/🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs`: `validate_layer_patch` refuses `layer_content` in the Group and Adjustment arms like `pixel_content`; `apply_layer_patch` pixel arm: `if let Some(change) = &patch.layer_content { *content = change.content.clone(); }`.
- `X/🧬️schema/🔺️diff/🧮️inverse-and-absorb/🦀️.rs`: pixel arm records the previous `content` as `layer_content`; add `take!(layer_content);` next to `take!(pixel_content);`.
- Every `RasterLayerNode::Pixel { .. }` initializer or exhaustive pattern gets `content` (`None`, or carried over in `clone_layer`): `🌳️layer-tree-helpers` (`create_pixel_layer`, `clone_layer`), `🚪️io/{📝️text/📸️snapshot/📦️record(+🪄️paged-transform/🧬️structure), 💾️binary/🧬️mutations/borrowed.rs, 🪶️sqlite/📸️snapshot, 🧪️testing}`, `✏️editor/🎞️reserved-import/🪜️base64`, `🥞️flatten-layers/🧵️work`. The sqlite, text and binary snapshot codecs must round-trip it.
- Snapshot schema twins (JSON, TS, GraphQL, proto) of the pixel node: optional `content` referencing `🧬️schema/🔤️content`.

## 2. Mutation

- `🧬️mutations/🖌️pixels/🦀️.rs`: `#[path = "../🔤️change-layer-content/🦀️.rs"] pub mod change_layer_content;`; its `Cargo.toml`: add `semio-s-artifact-raster-raster-content`.
- `🧬️mutations/🦀️.rs`: `use semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent;`, append `ChangeLayerContent(ChangeLayerContent),` as the last `RasterMutation` row, add the arm in `retire_raster_mutation`.
- `🌉️codec-bridge`: kind `"change-layer-content"`. `🎯️targets`: `RasterMutation::ChangeLayerContent(value) => ["layer/", &value.layer_id]`.
- `🔣️.json` `$ref` list, `🟦️.ts` union, `🔗️.graphql` type `ChangeLayerContent { layerId: ID!, expectedImageKey: String, content: JSON, pixels: RasterPixelContent!, transform: RasterTransform }` + union member, `🛰️.proto` message + oneof field with the next free number, text and binary codecs under `X/🚪️io` (binary tag 29 in the leaf metadata; re-check it is free), `🔮️oracles/🔣️.json` catalog entry.
- `🧬️mutations/🧪️tests/🥣️companion/🦀️.rs`: `#[path = "../../🔤️change-layer-content/🧪️tests/🦀️.rs"] mod change_layer_content_tests;` (dev-deps: `semio-framework-value-native-owned`, `semio-s-artifact-stdio-semio-image` if absent).

## 3. Commands

Workspace `Cargo.toml`: members and `[workspace.dependencies]` for `semio-s-artifact-raster-raster-editor-content` (`E/🎮️commands/🔤️layer-content/📦️packages/🦀️rust`) and `…-content-work` (`…/🧵️work/📦️packages/🦀️rust`); also `…-content-render` if not yet listed. Editor, editor-commands and app `Cargo.toml` take the two new crates as needed.

`E/🎮️commands/🦀️.rs`, imports, then rows appended **after the last row** (binary ordinals):

```rust
use semio_s_artifact_raster_raster_editor_content::{add_shape_layer, add_text_layer, commit_text_edit, edit_layer_content, rasterize_layer};
        "addTextLayer" as "add-text-layer" => add_text_layer::AddTextLayer,
        "addShapeLayer" as "add-shape-layer" => add_shape_layer::AddShapeLayer,
        "editLayerContent" as "edit-layer-content" => edit_layer_content::EditLayerContent,
        "rasterizeLayer" as "rasterize-layer" => rasterize_layer::RasterizeLayer,
        "commitTextEdit" as "commit-text-edit" => commit_text_edit::CommitTextEdit,
        "setShapeKind" as "set-shape-kind" => set_shape_kind::SetShapeKind,
        "beginTextEdit" as "begin-text-edit" => begin_text_edit::BeginTextEdit,
        "cancelTextEdit" as "cancel-text-edit" => cancel_text_edit::CancelTextEdit,
```

`set_shape_kind` mounts where `set_paint_target` does. `begin_text_edit {id}` and `cancel_text_edit {id}` are **not written**: they set and clear `text_edit: Option<String>` (the overlay id `new:<x>,<y>` or `layer:<id>`) in `RasterCompositeWindowTransient` (`🖼️composite/🫧️transient`, plus its `artifact_retire_struct!` list), following how `paint-stroke` emits that transient. `textEditInput` needs no command unless the draft must be seen by others.

`E/🔁️action-bridge/🦀️.rs`:

```rust
"addTextLayer" => RasterCommand::AddTextLayer(decode(action, fold(args, &[]))?),
"addShapeLayer" => RasterCommand::AddShapeLayer(decode(action, fold(args, &[]))?),
"editLayerContent" => RasterCommand::EditLayerContent(decode(action, content_field(action, args)?)?),
"rasterizeLayer" => RasterCommand::RasterizeLayer(decode(action, fold(args, &[("id", "layer_id")]))?),
"commitTextEdit" => RasterCommand::CommitTextEdit(decode(action, fold(args, &[]))?),
"setShapeKind" => RasterCommand::SetShapeKind(decode(action, fold(args, &[]))?),
```

`content_field` turns the inspector's `{layerId, field, value}` into `{layerId, <field>: value}`; `size, lineHeight, boxWidth, x, y, width, height, radius, x2, y2, strokeWidth` parse the string as a finite number (as `number_input` does), `italic` takes the toggle's bool, the rest stay strings. `addShapeLayer` must keep `xs`/`ys` and the required numbers even when `integral()` turns them into integers: check the decode of `f64` from an integer.

`E/🖥️app/🦀️.rs`: contracts for `addTextLayer`, `addShapeLayer`, `editLayerContent`, `rasterizeLayer`, `commitTextEdit`: `ToolExecutionContract::resumable(RASTER_RETAINED_RAW_BYTES, 4096, 1024, RASTER_LAYER_BAKE_OUTPUT_BYTES, 7500, 64, 1)`; route them like `mergeLayers` with `|_| LayerContentWork::new(<matched static tool id>)`; add them to `raster_retained_accepts`.
`E/🧵️retained-commands/🦀️.rs`: tool id list, extent, and `ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact] }` for each; `🧪️tests/🧫️fixtures/🔏️publication-authority/🔣️.json` and the wire-and-action-bridge law tests list the new ids.
`E/🔌️app-assembly/🦀️.rs`: `.command(raster_internal_command(..))`, `.action_describe`, and for the five rendering ids `.action_interactive_job(id, InteractiveJobClassification::Migrated)`:

| id | en | de |
|---|---|---|
| addTextLayer | Add Text | Text hinzufügen |
| addShapeLayer | Add Shape | Form hinzufügen |
| editLayerContent | Edit Text or Shape | Text oder Form bearbeiten |
| rasterizeLayer | Turn into Pixels | In Pixel umwandeln |
| commitTextEdit | Finish Text | Text übernehmen |
| setShapeKind | Choose Shape | Form wählen |
| beginTextEdit | Start Typing | Texteingabe beginnen |
| cancelTextEdit | Discard Typing | Texteingabe verwerfen |

## 4. Tools, config, inspector, terminology

`🎭️modes/✏️edit/🦀️.rs` `RASTER_TOOL_DEFINITIONS`. **Key conflict:** `t` already belongs to `transformFree`. Proposed: `transformFree` moves to `shift+t` (verify `E/🔌️app-assembly/🧪️tests/shortcuts.json`), then

```rust
    ("addText", ["Text", "Text"], "type", "t"),
    ("addShape", ["Shape", "Form"], "shapes", "u"),
```

`🛠️tools/🦀️.rs`: `#[path = "🔷️shape/🦀️.rs"] mod shape;` and arm `"addShape" => vec![shape::measure(config, labels)],`.

Config (`E/🎚️config`): `shape_kind: String` (default `"rectangle"`), `RasterConfigMutation::SetShapeKind(SetShapeKindEdit { value })`, built exactly like `SetPaintTarget` in every config surface.

`📌️panels/🔍️inspection/🦀️.rs`: `#[path = "🔤️content/🦀️.rs"] mod content;` and in `render`, after the width/height rows:

```rust
    if let [layer @ RasterLayerNode::Pixel { content: Some(held), .. }] = selected.as_slice() {
        let enabled = layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.editable);
        content::rows(layer_node_id(layer), held, enabled, labels, &mut rows)?;
    }
```

Panels `Cargo.toml`: add `semio-s-artifact-raster-raster-content`.

`🗣️terminology/🦀️.rs` rows (`native_* = reuse_*`):

| field | en | de |
|---|---|---|
| content_text | Text | Text |
| font_family | Font | Schrift |
| font_size | Font size | Schriftgröße |
| italic | Italic | Kursiv |
| text_alignment | Alignment | Ausrichtung |
| align_left | Left | Links |
| align_center | Centred | Zentriert |
| align_right | Right | Rechts |
| text_color | Text colour | Textfarbe |
| line_height | Line height | Zeilenhöhe |
| box_width | Box width (0 = none) | Feldbreite (0 = ohne) |
| shape_x | X | X |
| shape_y | Y | Y |
| shape_width | Width | Breite |
| shape_height | Height | Höhe |
| corner_radius | Corner radius | Eckenradius |
| line_end_x | End X | Ende X |
| line_end_y | End Y | Ende Y |
| shape_fill | Fill colour | Füllfarbe |
| shape_stroke | Stroke colour | Konturfarbe |
| stroke_width | Stroke width | Konturstärke |
| turn_into_pixels | Turn into pixels | In Pixel umwandeln |
| shape_kind | Shape | Form |
| shape_rectangle | Rectangle | Rechteck |
| shape_rounded_rectangle | Rounded rectangle | Abgerundetes Rechteck |
| shape_ellipse | Ellipse | Ellipse |
| shape_line | Line | Linie |
| shape_polygon | Polygon | Polygon |

Check for existing rows with these names first (`line_height`, `italic`, `shape_*` may collide).

## 5. Fault notices and paint refusal

`X/🧬️schema/📢️fault-notices/🦀️.rs` and its fixture:

| code | en | de |
|---|---|---|
| raster.content.not-editable | This layer holds no text or shape. Select a text or shape layer. | Diese Ebene enthält weder Text noch Form. Eine Text- oder Formebene wählen. |
| raster.content.member-mismatch | This setting does not apply to the selected text or shape. | Diese Einstellung passt nicht zum gewählten Text oder zur gewählten Form. |
| raster.content.font-unknown | This font is not available. Choose one from the list. | Diese Schrift gibt es nicht. Eine aus der Liste wählen. |
| raster.content.alignment-unknown | Choose left, centred or right. | Links, zentriert oder rechts wählen. |
| raster.content.shape-unknown | Choose a shape from the list. | Eine Form aus der Liste wählen. |
| raster.content.incomplete | The text or shape is not finished yet. Try again. | Text oder Form sind noch nicht fertig. Erneut versuchen. |
| raster.content.render-failed | The text or shape could not be drawn. Change it and try again. | Text oder Form konnten nicht gezeichnet werden. Ändern und erneut versuchen. |
| raster.paint.content-layer | Painting changes pixels. Choose Turn into pixels first; the text or shape is then no longer editable. | Malen ändert Pixel. Zuerst „In Pixel umwandeln" wählen; Text oder Form sind danach nicht mehr bearbeitbar. |

Refuse with `raster.paint.content-layer` when the target is `pixels` (masks stay paintable) and the layer has `content`: `paint_target_refusal` (`🚫️paint-refusal`), and check that pixel-edit (fill, filter, fill selection), paint stroke, retouch, gradient, transform selection, nudge of selected pixels, clear/cut selection and transform image all pass through it; where they do not, add the same test. Image resize and canvas changes must either set `content: None` on rescaled layers or scale the content; simplest correct choice: resize image appends `ChangeLayerContent { content: None }` for content layers it resamples. The mutations `paint-stroke`, `fill-region`, `apply-filter`, … should also reject a content layer (`Invariant`), so that a concurrent edit cannot paint over content.
Host: `toolRefusal` in `F/✍️editing/🖌️tools/🟦️.ts` gains `"contentLayer"` with the same EN/DE sentence.

## 6. On-canvas text editor

Design: the scene publishes the framework's existing `TextOverlay` (as the drawing plugin does); `F/🔤️text-editor` shows a visible native textarea over the canvas (the raster engine paints no draft). Keyboard: typed directly; mod+Enter or leaving commits; Escape follows `escape` (publish `cancel`); IME composition is never cut.

- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs`: `pub text_edit: Option<TextOverlay>` (hand-written `value_push_option` / `value_decode_option`, key `textEdit`, plus the schema leaves); `🎬️scene/📄️documents/🟦️.ts` `Paint2dScene`: `textEdit?: TextOverlay`.
- `F/🟦️.tsx`, next to `PixelEditingOverlay` (`!isNavigator && !isViewer`):
  `<Paint2dTextEditor published={parseTextOverlay(scene.textEdit)} camera={cameraRef.current} viewportWidth={…} viewportHeight={…} surface={containerRef} onDispatch={dispatch} />`.
  The camera must re-render the editor on pan and zoom (state, not only the ref).
- Raster composite window (`🧰️scene-helpers` `raster_scene`): from transient `text_edit` publish
  `TextOverlay { id, value: held text or "", transform: [1,0,0,1,x,y] (new) or layer transform with the content origin (existing), width: box_width, style from content or defaults (font_size = size, color = parsed RGBA / 255, align), label: "Text" / "Text", escape: Cancel, actions: { input: "textEditInput", commit: "commitTextEdit", cancel: "cancelTextEdit" } }`.
  `commitTextEdit` and `cancelTextEdit` clear the transient (a retained work cannot read it; the id carries the target). `textEditInput` is a no-op command or the session's input must be dropped by the bridge.
  For an existing layer the content origin is `T.xy - L·S·(offset + size/2)`; the offset is only known from a render, so publish the layer centre transform and `align: center` for existing layers in the first version, or keep the offset in the window transient after the first render.
- `F/✍️editing`: tools map `["addText","text"]`, `["addShape","shape"]`. Text: click → `beginTextEdit{id:"new:x,y"}`, on a text layer `"layer:<id>"`; keyboard: Enter at the keyboard cursor. Shape: drag preview, release → `addShapeLayer{shape: scene.editingOptions.shapeKind, x1,y1,x2,y2, xs:[], ys:[]}` (document coordinates `view.x+(clientX-left-width/2)/zoom`, not `layerPoint`); Shift+arrows then Enter for keyboard. Publish `shapeKind` in the editing options. Polygon with empty `xs`/`ys` is a triangle fitted to the dragged box (click: default size); placing polygon points one by one is not designed.
- wgpu: `🎞️Scenes/🎯️targets/🧊️wgpu/…canvas2d` calls `sync_text_overlay`; paint2d needs the same call. Its field relies on engine-painted `lines`, so wgpu shows nothing typed until paint2d paints the draft or publishes lines. **Open.**

## 7. Check after mounting

Coordinator: build the model, mutations, both new command crates and the editor; run the mutation tests and `…-editor-content` tests; re-run the three bun test files.

## 8. Integration status (content wiring session)

The sections above are the plan; this is what happened. **No Rust was compiled.**

Done:

- `content: Option<RasterLayerContent>` on `RasterLayerNode::Pixel` in every schema leaf and codec; every pixel-rewrite path clears it or refuses; `raster.paint.content-layer` refusal; host clone, census, retirement and inverse.
- Mutation `change-layer-content`: binary/protocol tag **29**, proto oneof 30 (tag == leaf `binaryTag` == proto number − 1, so not "30"); Python oracle, feature rows, companion test.
- Config: `RasterPaintTools.{shape_kind,text_edit}` replace the planned `SetShapeKind` mutation and the composite window transient, so an open text edit is persisted local session config.
- Commands `addTextLayer`, `addShapeLayer`, `editLayerContent`, `rasterizeLayer`, `commitTextEdit`, `setShapeKind`, `beginTextEdit`, `cancelTextEdit`: table rows, action bridge, app manifest, proofs, publication contracts, law tests. The five rendering ids share the layer-bake factory and run `LayerContentWork`.
- Tools `addText` (`t`) and `addShape` (`u`), shape picker, inspector content rows, EN/DE terminology and fault notices, workspace members and `📋️build-owners.json`.
- Framework: `Paint2dScene.textEdit`, `Paint2dPaintTools.shapeKind`; React `✍️editing/🔤️content` (tool surface and `Paint2dTextEditor` mount); host `contentLayer` refusal.

Open:

- wgpu shows neither the content tools nor typed text. Missing: the paint2d wgpu target must call `canvas_text_sync`, and someone must lay out the draft (publish `TextOverlay.lines` and paint the glyphs, as canvas2d layers do). Calling the sync without that would capture the keyboard with nothing visible.
- While a text layer is edited its rendered image stays visible under the field; the field of an existing layer is centred on the layer by line count, not from the rendered ink offset.
- Polygon placement point by point is not designed (a drag makes a triangle).
- `🪜️base64` image-storage fixture limit test fails independently of this work (`1048576` vs `262144`).
- Host snapshot clone declares only fixed and key bytes for copied content; the heap of the content strings and points is under-declared.
