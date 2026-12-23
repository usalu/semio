# Stroke outline: selection and shape (2026-12-23)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `X/✏️editor`,
`R` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`. Written during the build freeze: **no existing file was edited,
no Rust was compiled or run.** Nothing below is reachable until section B is applied.

## What existed
- `selectPixels` `border` selects a ring around the selection outline; nothing paints it. No stroke command existed.
- A shape layer's content has `stroke {color, width}`, centred only, editable in the inspector. No position, no
  one-click "foreground colour at opacity".

## Design
- Selection stroke: stroke coverage = grow(outward) − shrink(inward) with the existing `RasterRefinementJob`, canvas
  padded by one unselected pixel so canvas edges are stroked. Published as ONE existing `fill-selection` leaf over that
  coverage (source-over, alpha = opacity; mask target writes the mask value). No new mutation, no new approved verb.
  History labels it "Fill the selection on layer …", and editing its colour in history recolours the stroke.
- Shape stroke: live property of the shape, one existing `change-layer-content` through the content work. Needs a
  `position` on `RasterStroke` (**content model owned by raster-content: agree before applying**). Inside and outside
  render the outline at twice the width and clip it by the shape coverage.
- Width 1..256, centre puts the odd pixel outside, opacity 1..100 %. Corners are sharp (square filter, miter joins).
- Settings live in `RasterPaintTools` and are set by the existing `setPaintTool`: no new config mutation or command.

## A. New files (done)
- `E/🎮️commands/🖊️stroke/`: `🦀️.rs` (crate `…-raster-editor-stroke`: payload modules, settings, command texts),
  `🧮️kernel/{🦀️.rs,🟦️.ts}`, `🧬️schema/🔣️.json`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`,
  `🧵️work/🦀️.rs` (crate `…-raster-editor-stroke-work`), both manifests as `Cargo.toml.staged` so that no
  `**/📦️packages/🦀️rust/Cargo.toml` discovery picks them up.
- `E/📌️panels/🔍️inspection/🖊️stroke/🦀️.rs` (not mounted).
- `X/🖼️content-render/🧪️tests/🖊️stroke-position/🦀️.rs` (not mounted).
- Ticket: `stroke-fixture.ts` regenerates the fixture: `bun stroke-fixture.ts <absolute E/🎮️commands/🖊️stroke>`.

## B. Edits to existing files (apply all in one batch)

### B1. Crates
1. `mv` both `Cargo.toml.staged` to `Cargo.toml` (`E/🎮️commands/🖊️stroke/📦️packages/🦀️rust/`, `…/🧵️work/📦️packages/🦀️rust/`).
2. `R/Cargo.toml`: two `members` rows after the `📐️geometry/🧵️work` row:
   ```toml
       "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️stroke/📦️packages/🦀️rust",
       "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️stroke/🧵️work/📦️packages/🦀️rust",
   ```
   and after `[workspace.dependencies.semio-s-artifact-raster-raster-editor-geometry-work]`:
   ```toml
   [workspace.dependencies.semio-s-artifact-raster-raster-editor-stroke]
   path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️stroke/📦️packages/🦀️rust"

   [workspace.dependencies.semio-s-artifact-raster-raster-editor-stroke-work]
   path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️stroke/🧵️work/📦️packages/🦀️rust"
   ```
3. `[dependencies]`: `semio-s-artifact-raster-raster-editor-stroke = { workspace = true }` in
   `E/🎮️commands/📦️packages/🦀️rust/Cargo.toml`, `E/📦️packages/🦀️rust/Cargo.toml`, `E/🔌️app-assembly/📦️packages/🦀️rust/Cargo.toml`;
   `semio-s-artifact-raster-raster-editor-stroke-work = { workspace = true }` in `E/📦️packages/🦀️rust/Cargo.toml`.
4. `📋️build-owners.json` (repo root): after the `…-raster-editor-geometry-work` entry add two entries of the same form
   (`name`, `root`, `manifest`, `"packages": []`) for the two crates. Check the package list in
   `R/📦️packages/🦀️rust/📜️script.ts` as notes-build does.
5. `repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path R/Cargo.toml`.

### B2. `E/🎮️commands/🦀️.rs`
- In `pub mod commands`, after the `…editor_geometry::{…}` re-export:
  `pub use semio_s_artifact_raster_raster_editor_stroke::{stroke_selection, stroke_shape};`
- In `app_commands!`, after the `"cancelTextEdit"` row (append only):
  ```rust
          "strokeSelection" as "stroke-selection" => stroke_selection::StrokeSelection,
          "strokeShape" as "stroke-shape" => stroke_shape::StrokeShape,
  ```
- With the flat imports below: `use crate::commands::{stroke_selection, stroke_shape};`

### B3. `E/🔁️action-bridge/🦀️.rs`, after the `"fillSelection"` row
```rust
        "strokeSelection" => RasterCommand::StrokeSelection(decode(action, layer())?),
        "strokeShape" => RasterCommand::StrokeShape(decode(action, layer())?),
```
`content_field` needs nothing (`strokePosition` is text).

### B4. `E/🧵️retained-commands/🦀️.rs`
- After `pub type RasterGeometryJobFactory …`:
  ```rust
  pub use semio_s_artifact_raster_raster_editor_stroke_work::{raster_stroke_contract, RASTER_STROKE_TOOL_IDS};
  /// 🖊️ The selection stroke factory of the raster editor.
  pub type RasterStrokeJobFactory = semio_s_artifact_raster_raster_editor_stroke_work::RasterStrokeJobFactory<EditorApp<RasterPlayApp>>;
  ```
- `raster_retained_accepts`: append `||RASTER_STROKE_TOOL_IDS.contains(&tool)`.
- `RASTER_LAYER_BAKE_TOOL_IDS`: append `"strokeShape"`.
- `RasterLayerBakeJobFactory::PUBLICATION_CONTRACTS`:
  `ArtifactToolPublicationContract{tool_id:"strokeShape",lanes:&[ArtifactToolPublicationLane::Artifact]},`

### B5. `E/🖥️app/🦀️.rs`
- Import `RasterStrokeJobFactory`, `raster_stroke_contract`, `RASTER_STROKE_TOOL_IDS` where the geometry ones are imported.
- `RasterLayerBakeProofs` `tools:{…}`: add
  `"strokeShape"=>ToolExecutionContract::resumable(RASTER_RETAINED_RAW_BYTES,4096,1024,RASTER_LAYER_BAKE_OUTPUT_BYTES,7500,64,1)`.
- After `RasterGeometryProofs` (struct and impl):
  ```rust
  pub(super) struct RasterStrokeProofs;
  impl RasterStrokeProofs {
      semio_plugin::bounded_first_step_tool_proofs! {
          owner:EditorApp<RasterPlayApp>,
          owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
          controller:"s.raster.raster@1/*#editor",
          artifact_schema:"raster.document",
          factory:"RasterStrokeJobFactory",
          factory_type:RasterStrokeJobFactory,
          tools:{"strokeSelection"=>raster_stroke_contract()}
      }
  }
  ```
- `bounded_first_step_tool_proofs()`: `.chain(RasterStrokeProofs::bounded_first_step_tool_proofs())`.
- `register_tool_job_factories`: `registry.register(RasterStrokeJobFactory::new(&controller_id))?;`
- `build_tool_job`, before `if tool_id == "flattenLayers"`:
  ```rust
          if RASTER_STROKE_TOOL_IDS.contains(&tool_id) {
              return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| semio_s_artifact_raster_raster_editor_stroke_work::StrokeSelectionWork::default());
          }
  ```
  (`strokeShape` is served by the existing layer bake branch.)

### B6. `E/🔌️app-assembly/🦀️.rs`, next to the geometry fold
```rust
    let builder = semio_s_artifact_raster_raster_editor_stroke::RASTER_STROKE_COMMANDS.iter().fold(builder, |builder, (id, name, text)| {
        builder.command(raster_internal_command(id, LocalizedLabel::native(name[0], name[1]), "document", ActionKind::Mutation)).action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated)
    });
```

### B7. `X/🧬️schema/📢️fault-notices/🦀️.rs`
After the `"raster.selection.empty"` row (adjust an explicit array length if there is one):
```rust
            ("raster.outline.settings-invalid", LocalizedLabel::native("Choose a stroke width from 1 to 256 pixels, a position and an opacity from 1 to 100 percent.", "Eine Konturbreite von 1 bis 256 Pixeln, eine Lage und eine Deckkraft von 1 bis 100 Prozent wählen.")),
            ("raster.outline.nothing-to-stroke", LocalizedLabel::native("Nothing of this stroke lies on the image. Choose another position.", "Von dieser Kontur liegt nichts im Bild. Eine andere Lage wählen.")),
            ("raster.content.stroke-position-invalid", LocalizedLabel::native("A line has no inside or outside. Choose the centre position.", "Eine Linie hat kein Innen und kein Außen. Die Lage Mitte wählen.")),
```
`"raster.outline.…"` must be admitted by whatever checks notice coverage.

### B8. Session settings
`E/🎚️config/🖌️paint-tools/🦀️.rs`:
- `pub const RASTER_STROKE_OPTION_WIDTH_MAXIMUM: u32 = 256;` (docstring `/// 📏️ Widest stroke outline the options hold.`), re-exported from `E/🎚️config/🦀️.rs` next to `RasterPaintTools` (the inspector uses `crate::config::…`).
- Fields after `text_edit`:
  ```rust
      #[state(config)]
      pub stroke_width: u32,
      #[state(config)]
      pub stroke_position: String,
      #[state(config)]
      pub stroke_opacity: u32,
  ```
- `default()`: `stroke_width: 4, stroke_position: "center".into(), stroke_opacity: 100`.
- `valid()`: append
  `&& (1..=RASTER_STROKE_OPTION_WIDTH_MAXIMUM).contains(&self.stroke_width) && matches!(self.stroke_position.as_str(), "inside" | "center" | "outside") && (1..=100).contains(&self.stroke_opacity)`

`E/🎮️commands/🖌️set-paint-tool/🦀️.rs`, in `stage` before the `_` arm (number inputs may arrive as text or number):
```rust
        "strokeWidth" => tools.stroke_width = whole(&payload.value)?,
        "strokePosition" => tools.stroke_position = payload.value.as_str()?.to_string(),
        "strokeOpacity" => tools.stroke_opacity = whole(&payload.value)?,
```
and above `stage`:
```rust
/// 🔢️ A whole number typed or sent as a number.
fn whole(value: &DslValue) -> Option<u32> {
    value.as_f64().or_else(|| value.as_str()?.trim().parse().ok()).filter(|number| number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(number)).map(|number| number as u32)
}
```
Schema leaves (add the three members everywhere `textEdit` / `text_edit` appears):
- `🎚️config/🖌️paint-tools/🧬️schema/🔣️.json` and `🎚️config/🧬️schema/🔣️.json` `$defs.RasterPaintTools`: `required` gets
  `"strokeWidth","strokePosition","strokeOpacity"`; properties
  `"strokeWidth":{"type":"integer","minimum":1,"maximum":256},"strokePosition":{"enum":["inside","center","outside"]},"strokeOpacity":{"type":"integer","minimum":1,"maximum":100}`.
- `🔗️.graphql`: `strokeWidth: Int! @state(class: CONFIG)`, `strokePosition: String! @state(class: CONFIG)`, `strokeOpacity: Int! @state(class: CONFIG)`.
- `🛰️.proto`: `uint32 stroke_width = 7; string stroke_position = 8; uint32 stroke_opacity = 9;`
- `🟦️.ts`: interface members, the closed key list and the three guarded reads in `parseRasterPaintTools` (integer
  ranges and the position member list, using the guards the file already has).
- `🎚️config/🧪️tests/🔬️unit/🟦️.ts` line 21 `config(…)` and any fixture that spells out `paintTools`: add
  `strokeWidth:4,strokePosition:"center",strokeOpacity:100`.

### B9. Content model (`X/🧬️schema/🔤️content/`, raster-content's)
`🦀️.rs`:
- Before `RasterStroke` (copy the derive and attribute lines of `RasterTextAlignment`, including `Default` and `DslScalar`):
  ```rust
  /// 🧭️ Where a stroke lies against the shape outline.
  pub enum RasterStrokePosition {
      Inside,
      #[default]
      Center,
      Outside,
  }
  ```
- `RasterStroke`: docstring "centred outline" becomes "outline"; add `#[value(default)] pub position: RasterStrokePosition,`.
- `RasterContentFault`: variant `StrokePosition`, code `"raster.content.stroke-position-invalid"`.
- `validate`, inside `if let Some(stroke) = stroke`:
  ```rust
                      if stroke.position != RasterStrokePosition::Center && matches!(shape, RasterShape::Line { .. }) {
                          return Err(RasterContentFault::StrokePosition);
                      }
  ```
  and replace `let half = …` by
  `let half = stroke.as_ref().map_or(0.0, |stroke| match stroke.position { RasterStrokePosition::Inside => 0.0, RasterStrokePosition::Center => stroke.width / 2.0, RasterStrokePosition::Outside => stroke.width });`

Other leaves: `🔗️.graphql` `position: String!`; `🛰️.proto` `string position = 3;`; `🔣️.json` stroke object property
`"position":{"enum":["inside","center","outside"]}` (optional), and `then` for lines restricts it to `"center"`;
`🟦️.ts` `export type RasterStrokePosition = "inside" | "center" | "outside";`, `position?: RasterStrokePosition` on
`RasterStroke`, in `rasterContentFault` refuse an unknown value and a non-centre line with
`raster.content.stroke-position-invalid`, and use the same outward extent for `half`.
`X/🧬️schema/📐️layer-model/🦀️.rs` line 3: add `RasterStrokePosition` to the re-export.

SQLite (`X/🚪️io/🪶️sqlite/📸️snapshot/`):
- `🗄️.sql`: `raster_shape_content` gets `stroke_position TEXT` after `stroke_width …`.
- `🦀️.rs`: insert adds a sixth cell
  `stroke.as_ref().map(|stroke|Cell::Text(stroke.position.name())).unwrap_or(Cell::Null)` (give the enum `ALL` and
  `name()` like `RasterTextAlignment`); `TABLES` `("raster_shape_content",6)`; reader (line 91) builds
  `position:RasterStrokePosition::ALL.into_iter().find(|row|row.name()==self.text(v,5)?)` with the same error style as
  alignment (`self.text` cannot use `?` inside the closure: read it into a local first).
- `🟦️.ts`: cell `v.stroke===undefined?null:text(v.stroke.position??'center')`, width list entry for `shape_content`
  5 → 6, reader adds `position:string(v,5) as RasterStrokePosition`.

### B10. Content render (`X/🖼️content-render/🦀️.rs`)
- Import `RasterStrokePosition`.
- `struct Item` and `struct Outline`: field `clip: bool`; `Outline::new(paint, clip, contours)` stores it.
- `struct Canvas`: field `clip: Vec<u8>`. `RasterContentRenderJob`: field `position: RasterStrokePosition`
  (initialised `Default::default()`, set in the shape arm from the stroke).
- Shape arm of `new`:
  ```rust
                  if let Some(stroke) = stroke {
                      position = stroke.position;
                      let centred = position == RasterStrokePosition::Center;
                      items.push(Item { segments: shape_segments(shape), paint: paints.len(), stroke: Some(if centred { stroke.width } else { 2.0 * stroke.width }), clip: false });
                      if !centred {
                          items.push(Item { segments: shape_segments(shape), paint: paints.len(), stroke: None, clip: true });
                      }
                      paints.push(parse_content_color(&stroke.color)?);
                  }
  ```
  with `let mut position = RasterStrokePosition::Center;` before the `match`; the fill and glyph items get `clip: false`.
- `Stage::Flatten` fill branch: `Outline::new(item.paint, item.clip, …)`; `Stage::Stroke`: `Outline::new(…, false, polygons)`.
- `Stage::Canvas`: `clip: if self.position == RasterStrokePosition::Center { Vec::new() } else { vec![0; count] }`.
- `Stage::Merge`: take `let clip = self.outlines[self.outline].clip;` before borrowing the canvas, and write into
  `let plane = if clip { &mut canvas.clip } else { &mut canvas.mask };`.
- `Stage::Composite`, the stroke is the last paint:
  ```rust
                  let clipped = !canvas.clip.is_empty() && self.paint + 1 == self.paints.len();
                  for index in at..end {
                      let mut coverage = std::mem::take(&mut canvas.mask[index]);
                      if clipped {
                          let inside = if self.position == RasterStrokePosition::Inside { canvas.clip[index] } else { 255 - canvas.clip[index] };
                          coverage = ((u32::from(coverage) * u32::from(inside) + 127) / 255) as u8;
                      }
                      composite(&mut canvas.pixels[index * 4..index * 4 + 4], color, coverage);
                  }
  ```
- At the end of the file:
  ```rust
  #[cfg(test)]
  #[path = "🧪️tests/🖊️stroke-position/🦀️.rs"]
  mod stroke_position_tests;
  ```
An outside stroke leaves the image at twice the width in size (transparent border); it is not trimmed.

### B11. Content commands (`E/🎮️commands/`)
- `✏️edit-layer-content/🦀️.rs`: `pub stroke_position: Option<String>,` after `stroke_width`.
- `🔤️layer-content/🦀️.rs`: in `shape_content` `RasterStroke { color, width: …, position: Default::default() }`;
  `shape_members` adds `|| payload.stroke_position.is_some()`; in the shape arm of `edited_content`:
  ```rust
              let position = match &payload.stroke_position {
                  Some(name) => RasterStrokePosition::ALL.into_iter().find(|row| row.name() == name).ok_or("raster.content.stroke-position-invalid")?,
                  None => stroke.as_ref().map_or_else(Default::default, |stroke| stroke.position),
              };
  ```
  (before `color` consumes `stroke`) and `stroke: color.map(|color| RasterStroke { color, width, position })`.
- `🔤️layer-content/🧬️schema/🔣️.json`: `editLayerContent.properties.strokePosition`
  `{"type":"string","enum":["inside","center","outside"],"x-semio-ui":{…}}` in the form of `strokeWidth` (both places
  that list it); `🟦️.ts`: `strokePosition?: string` on `EditLayerContent`, `"strokePosition"` in `SHAPE_MEMBERS`,
  carry `position` in `editedContent` (and `"center"` in new shapes if the fixtures compare the whole object).
- `🔤️layer-content/🧵️work/🦀️.rs`:
  - `admit`, new arm before `_`:
    ```rust
            RasterCommand::StrokeShape(command) => {
                let settings = StrokeSettings::from_config(input.config).map_err(fault)?;
                let planned = command.planned(settings, &input.config.brush_color).map_err(fault)?;
                self.edit(input, &planned)
            }
    ```
  - `extent`: add `| RasterCommand::StrokeShape(_)` to the `matches!`.
  - `use semio_s_artifact_raster_raster_editor_stroke::StrokeSettings;` and the stroke crate in its `Cargo.toml`.

### B12. Inspector
- `E/📌️panels/🔍️inspection/🦀️.rs`: `#[path = "🖊️stroke/🦀️.rs"]` `mod stroke;` next to `mod content;`, and after
  `operation_rows = operations::render(…)?;`: `operation_rows.extend(stroke::render(document, runtime, selected[0], labels)?);`
  Check the panel's row capacity.
- `E/🗣️terminology/🦀️.rs`, after `shape_kind`:
  ```rust
        stroke_selection: native_en "Stroke Selection", native_de "Auswahl nachziehen", reuse_en "Stroke Selection", reuse_de "Auswahl nachziehen";
        stroke_shape: native_en "Stroke Shape", native_de "Form nachziehen", reuse_en "Stroke Shape", reuse_de "Form nachziehen";
        stroke_position: native_en "Stroke position", native_de "Konturlage", reuse_en "Stroke position", reuse_de "Konturlage";
        stroke_opacity: native_en "Stroke opacity", native_de "Konturdeckkraft", reuse_en "Stroke opacity", reuse_de "Konturdeckkraft";
        stroke_inside: native_en "Inside", native_de "Innen", reuse_en "Inside", reuse_de "Innen";
        stroke_center: native_en "Centre", native_de "Mittig", reuse_en "Centre", reuse_de "Mittig";
        stroke_outside: native_en "Outside", native_de "Außen", reuse_en "Outside", reuse_de "Außen";
  ```
  (`stroke_width` exists.) The shape layer's own "Stroke width" row stays in the content rows; the outline rows write
  the session options.
- `E/📌️panels/🔍️inspection/🔤️content/🦀️.rs`, after the `strokeWidth` row, for non-line shapes:
  ```rust
            if !matches!(shape, RasterShape::Line { .. }) {
                let position = stroke.as_ref().map_or("center", |stroke| stroke.position.name());
                rows.push(builder.row("strokePosition", labels.stroke_position.clone(), Control::Choice(position, vec![("inside", labels.stroke_inside.as_str()), ("center", labels.stroke_center.as_str()), ("outside", labels.stroke_outside.as_str())]))?);
            }
  ```
- Inspector selection test fixtures count operation rows: add the new rows.

### B13. `E/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs`
- `every_command()`: `RasterCommand::StrokeSelection(…::commands::stroke_selection::StrokeSelection { layer_id: "l1".into() })`
  and the `StrokeShape` twin; add both keyword arms (`"stroke-selection"`, `"stroke-shape"`) to the exhaustive match.
- Counts: proofs +2, `RasterLayerBakeJobFactory::PUBLICATION_CONTRACTS.len()` +1; chain `RASTER_STROKE_TOOL_IDS` into
  `retained`; add both ids to `artifact_lane` if the loop reaches them.
- `publication-authority.json` (`✏️s/🔌️plugins/🖨️raster/🧪️tests/🧫️fixtures/🔏️publication-authority/`): two artifact routes.

## Tested
`bun test ./E/🎮️commands/🖊️stroke/🧪️tests/🟦️.ts`: **19 pass, 0 fail** (bun 1.4.2).
- 12 selection cases (3 positions × widths 1, 2, 3, 6; partial coverage; selection touching the canvas edge): TS twin
  equals libvips dilation minus erosion per coverage level through `sharp`, exactly.
- 6 shape position cases (rectangle, ellipse): `sharp`/librsvg clip-path and mask, and the double-width-then-clip rule,
  both meet the fixture's area and pixel expectations. Ellipse areas are analytic estimates, tolerance 8.
- Settings, colours, command schema through Ajv.
`rustfmt --check` reported no parse error for the four new crate Rust files.

## Not verified
- No Rust compiled or run, including both new Rust tests; names and signatures were checked by reading only.
- The inspector module and content-render test were not even parsed by a compiler; they depend on B8, B9 and B12.
- `raster.brush.color-invalid` / `raster.fill.invalid` notices were assumed as in `fill-selection`.
- Admission size of `editor-commands` (about 251.8 of 262.1 KB before this) and of `raster-editor` (already measured
  above the limit by notes-selection-refinement) after the added rows.
- Live UI, keyboard walk, German rendering, wgpu host.

## Known limits
- The canvas-sized restore and run encoding are chunked; the final conversion of the runs into `RasterSelectionSpans`
  and the leaf's own diff are single passes, as in `transform-selection` and `fill-selection`.
- Progress shows stage text only, no pixel preview of the stroke.
- Text layers are not stroked.

## Fault notices (mount with the stroke commands)

Run `python3 apply-stroke-fault-notices.py` from this folder: two EN/DE notices (`raster.outline.settings-invalid`, `raster.outline.nothing-to-stroke`) and two internal classifications (`raster.stroke-selection-requires-retained-work`, `raster.stroke-shape-requires-retained-work`). Tried on copies, not on the sources. `raster-shape-sides` is a UI id of the shape tool (content), not geometry.
