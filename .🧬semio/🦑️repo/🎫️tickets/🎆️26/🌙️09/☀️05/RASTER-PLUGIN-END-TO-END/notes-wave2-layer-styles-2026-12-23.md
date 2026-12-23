# 💄️ Wave 2: non-destructive layer styles (drop shadow, outline)

State on 2026-12-23: new files only, **nothing mounted, nothing Rust compiled or run**. No existing source or manifest was edited.
TypeScript: 31 tests in 3 files pass, `tsc --strict` clean. All Rust below was checked by reading only.

## Scope
- Pixel and group layers. **Adjustment layers are refused** (`raster.style.no-silhouette`): they own no pixels, so there is nothing to cast a shadow from or outline.
- Shadow: colour `#rrggbb`, opacity, offset ±1000, blur 0..250. Outline: colour `#rrggbbaa`, width 0.5..250, outside / center / inside. All in canvas pixels.
- Styles are never baked into the layer. Compositing derives them; merge, flatten and export bake them into their output.

## Abbreviations
`L` = `🧰️framework/🔨️modules/🔲️pixels/💄️layer-style`, `A` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`,
`X` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `X/✏️editor`.

## New files
- `L/{🦀️.rs,🟦️.ts}`, `L/🧬️schema/{🔣️.json,🔗️.graphql,🛰️.proto}`, `L/📦️packages/🦀️rust/Cargo.toml`, `L/🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}` (model, validation, `LayerStyle::edited`).
- `L/🖼️render/{🦀️.rs,🟦️.ts}`, `L/🖼️render/📦️packages/🦀️rust/Cargo.toml`, `L/🖼️render/🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}` (kernel).
- `X/🧬️schema/🧬️mutations/💄️change-layer-style/` (mutation, TS twin, leaf schema, tests, cases) and `X/🧪️tests/🧫️fixtures/🧬️mutations/💄️change-layer-style/🌑️casts/`.
- `E/🎮️commands/💄️layer-style/🦀️.rs` (`editLayerStyle`, `toggleDropShadow`, `toggleOutline`).
- `E/📌️panels/🔍️inspection/💄️style/🦀️.rs` (inspector rows; one UI tree, so React and wgpu both get them).

## Measured against sharp/librsvg (64×64 fixture, channel delta: mean / pixels above 12 / max)
hard shadow 0.188/0/2; blurred shadow 0.834/0/6.6; outside 0.048/8/13; inside 0/0/0; center 0.027/0/7; outline+shadow 0.253/3/32.5.

## Commands
```
bun test "./L/🧪️tests/🟦️.ts" "./L/🖼️render/🧪️tests/🟦️.ts" "./X/🧬️schema/🧬️mutations/💄️change-layer-style/🧪️tests/🟦️.ts"   # ran: 31 pass
```
To run after mounting: `repo test-rust` for `semio-framework-pixels-layer-style`, `-render`, the raster mutation companion, editor-commands-2, editor, surface paint.

# Edits to existing files (apply in this order)

## 1. Workspaces
Root `Cargo.toml`, `members` (next to the other `🔲️pixels` entries):
```toml
    "🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/📦️packages/🦀️rust",
    "🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/🖼️render/📦️packages/🦀️rust",
```
`A/Cargo.toml`:
```toml
[workspace.dependencies.semio-framework-pixels-layer-style]
path = "../../../../../🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/📦️packages/🦀️rust"

[workspace.dependencies.semio-framework-pixels-layer-style-render]
path = "../../../../../🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/🖼️render/📦️packages/🦀️rust"
```
`semio-framework-pixels-layer-style = { workspace = true }` in: model, mutations-pixels, mutations (aggregate), io, sqlite/record codec crates, editor-commands-2, editor (inspection), host owned.
`…-render = { workspace = true }` in: io (composite-and-media). Surface paint `📦️packages/🦀️rust/Cargo.toml` uses paths:
```toml
semio-framework-pixels-layer-style = { path = "../../../../🔲️pixels/💄️layer-style/📦️packages/🦀️rust" }
semio-framework-pixels-layer-style-render = { path = "../../../../🔲️pixels/💄️layer-style/🖼️render/📦️packages/🦀️rust" }
semio-framework-pack-json = { path = "../../../../🎒️pack/🔤️json/📦️packages/🦀️rust" }
```
Check `A/📋️build-owners.json` if the build graph lists crates.

## 2. Model, patch, diff
`X/🧬️schema/📐️layer-model/🦀️.rs`: in `RasterLayerNode::Pixel` (after `content`) and `::Group` (after `children`):
```rust
        #[value(default, skip_serializing_if = "Option::is_none")]
        #[dsl(block)]
        style: Option<semio_framework_pixels_layer_style::LayerStyle>,
```
and, in the model's helpers (re-export `LayerStyle` from the model lib):
```rust
/// 💄️ The layer style of a pixel or group layer.
pub fn layer_style(layer: &RasterLayerNode) -> Option<&semio_framework_pixels_layer_style::LayerStyle> {
    match layer {
        RasterLayerNode::Pixel { style, .. } | RasterLayerNode::Group { style, .. } => style.as_ref(),
        RasterLayerNode::Adjustment { .. } => None,
    }
}
```
`retire_raster_layer` retires `style` like its other owned members.

`X/🧬️schema/🖼️asset-content-and-patch/🦀️.rs`:
```rust
/// 💄️ Replaces the layer style; `None` removes it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RasterLayerStyleChange {
    #[dsl(block)]
    pub style: Option<semio_framework_pixels_layer_style::LayerStyle>,
}
```
(match the exact derive list of `RasterLayerContentChange` next to it) and in `RasterLayerPatch`, beside `layer_content`:
```rust
    #[dsl(block)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_style: Option<RasterLayerStyleChange>,
```
`X/🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs`: add `|| patch.layer_style.is_some()` to the `Adjustment` arm of `invalid`; in the `Pixel` and `Group` apply arms bind `style` and add:
```rust
            if let Some(change) = &patch.layer_style {
                inverse.layer_style = Some(semio_s_artifact_raster_raster_model::RasterLayerStyleChange { style: std::mem::replace(style, change.style.clone()) });
            }
```
`X/🧬️schema/🔺️diff/🧮️inverse-and-absorb/🦀️.rs`: in `inverse_layer_patch`, bind `style` in the `Pixel` and `Group` arms:
```rust
            if patch.layer_style.is_some() {
                inverse.layer_style = Some(semio_s_artifact_raster_raster_model::RasterLayerStyleChange { style: style.clone() });
            }
```
and next to `take!(layer_content);` add `take!(layer_style);`.

Schema twins: optional `style` on pixel and group in `X/🧬️schema/{🟦️.ts,🔣️.json,🔗️.graphql,🛰️.proto}`; `layerStyle: {style}` on the patch in `X/🧬️schema/🔺️diff/{…}` (`$ref` `https://json.schemas.assets.semio-tech.com/framework/pixels/layer-style.json`).

## 3. Mutation registration
- `X/🧬️schema/🧬️mutations/🖌️pixels/🦀️.rs`: `#[path = "../💄️change-layer-style/🦀️.rs"]\npub mod change_layer_style;`
- `X/🧬️schema/🧬️mutations/🦀️.rs`: `use …mutations_pixels::change_layer_style;`, last variant `ChangeLayerStyle(change_layer_style::ChangeLayerStyle),`, and add `| RasterMutation::ChangeLayerStyle(_)` to the `retire_raster_mutation` arm.
- `…/🎯️targets/🦀️.rs`: `RasterMutation::ChangeLayerStyle(value)=>["layer/",&value.layer_id],`
- `…/🌉️codec-bridge/🦀️.rs`: append `"change-layer-style"` to the kind list.
- `…/🔣️.json` `$ref` of the leaf; `…/🟦️.ts` union `| ({ mutation: "changeLayerStyle" } & ChangeLayerStyle)`; `…/🔗️.graphql` `type ChangeLayerStyle { layerId: String! style: LayerStyle }` in the union; `…/🛰️.proto` message and `ChangeLayerStyle change_layer_style = 31;`.
- `X/🚪️io/📝️text/🧬️mutations/🦀️.rs`:
```rust
    ChangeLayerStyle {
        #[dsl(key = "id")]
        layer_id: String,
        #[dsl(block)]
        style: Option<semio_framework_pixels_layer_style::LayerStyle>,
    },
// encode
        RasterMutation::ChangeLayerStyle(payload) => RasterMutationDsl::ChangeLayerStyle { layer_id: payload.layer_id.clone(), style: payload.style.clone() },
// decode
        RasterMutationDsl::ChangeLayerStyle { layer_id, style } => RasterMutation::ChangeLayerStyle(semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::ChangeLayerStyle { layer_id, style }),
```
  plus the two grammar files (`📖️.grammar.semio`, `📖️mutations.grammar.semio`).
- `X/🚪️io/💾️binary/🧬️mutations/borrowed.rs`:
```rust
            (RasterMutation::ChangeLayerStyle(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),
            (RasterMutation::ChangeLayerStyle(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerStyle(value), [1, rest @ ..]) => optional_block(&value.style, rest),
// key projection
            (RasterMutation::ChangeLayerStyle(value), [1, 0, rest @ ..]) => DslField::projection_key(value.style.as_ref().ok_or_else(projection_path_error)?, rest, index),
// keyword
        RasterMutation::ChangeLayerStyle(_) => "change-layer-style",
```
  `📡️.protocol.semio`: `record change-layer-style tag=30` / `field payload bytes`. **Tag 30 / proto 31 may collide with another wave 2 mutation; renumber then** (also `binaryTag` in the leaf `🔣️.json`).
- `X/🔮️oracles/🔣️.json` and `X/🧪️tests/🖨️mutate-raster-1/{🥒️.feature,🐍️.py,🦀️.rs}`: add `change-layer-style` wherever `change-layer-content` appears (vector: the `🌑️casts` folder).
- `X/🧬️schema/🧬️mutations/🧪️tests/🥣️companion/🦀️.rs`:
```rust
#[path = "../../💄️change-layer-style/🧪️tests/🦀️.rs"]
mod change_layer_style_tests;
```

## 4. Retained host (`A/🔨️modules/🏠️host/🧰️owned`)
`🧩️mutation-candidate/🦀️.rs`: add `RasterMutation::ChangeLayerStyle(value) => Some(&value.layer_id),` to the address match, and:
```rust
            RasterMutation::ChangeLayerStyle(value) => {
                let capacity=value.style.as_ref().map_or(0,|style|style.heap_bytes());let copy=2*size_of::<Option<semio_framework_pixels_layer_style::LayerStyle>>();if !admit_clone(cx,copy,capacity,0) { return Ok(false); }
                semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::validate(value,snapshot).map_err(|code| code.as_str())?;
                let (RasterLayerNode::Pixel { style, .. } | RasterLayerNode::Group { style, .. }) = RasterLayerLocator::node_at_mut(snapshot, self.primary.ok_or("raster-store.mutation-address")?).ok_or("raster-store.mutation-target-lost")? else { return Err("raster-store.mutation-style-target"); };
                let previous = std::mem::replace(style, value.style.clone());
                if let Some(previous) = previous {
                    for color in [previous.drop_shadow.map(|shadow| shadow.color), previous.outline.map(|outline| outline.color)].into_iter().flatten() { self.retirement.put(RasterDisplaced::String(color)); }
                }
                record_clone(cx,copy,capacity,0)?;
            }
```
(Confirm that `validate` is exported under that name as for content, and that `put` may be called twice in one step; otherwise add a `RasterDisplaced::Style` variant.)
`📜️demands/🦀️.rs`:
```rust
   RasterMutation::ChangeLayerStyle(value)=>(2*size_of::<Option<semio_framework_pixels_layer_style::LayerStyle>>(),value.style.as_ref().map_or(0,|style|style.heap_bytes())),
```
`↩️inverse/🦀️.rs`: variant `Style(&'a str,&'a Option<LayerStyle>)`; `strings`: `Self::Style(id,_)=>[Some(id),None,None],`; `demand`: `Self::Style(_,style)=>style.as_ref().map_or(0,|style|style.heap_bytes()),`; `build`: `Self::Style(id,style)=>RasterMutation::ChangeLayerStyle(change_layer_style::ChangeLayerStyle{layer_id:text(id),style:style.clone()}),`; row selection:
```rust
   RasterMutation::ChangeLayerStyle(_)=>match layer{RasterLayerNode::Pixel{style,..}|RasterLayerNode::Group{style,..}=>Some(Row::Style(id,style)),_=>None},
```
`🧬️snapshot-clone/🦀️.rs` `skeleton`: bind `style` in the `Pixel` and `Group` arms and set `style: style.clone()` (at most two 9-byte strings). If the clone accounting law objects, move it into phase 2 beside `content_clone` for both arms with `style.heap_bytes()`.

## 5. Snapshot codecs
`X/🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs`: native layer record gets `#[dsl(block)] style:Option<semio_framework_pixels_layer_style::LayerStyle>,`; `from_snapshot` copies it for Pixel and Group (`if let Some(style)=style{control.charge(style.heap_bytes())?;layer.style=Some(style.clone());}`); `into_snapshot` sets `style:row.style` in pixel and group and rejects `row.style.is_some()` for adjustment. Same in `📦️record/🪄️paged-transform/🧬️structure/🦀️.rs` (lines ~171-184). Snapshot grammar: allow the `style` block.

`X/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`:
```sql
CREATE TABLE raster_layer_style(id INTEGER PRIMARY KEY REFERENCES raster_layer(id), shadow_color TEXT, shadow_opacity INTEGER REFERENCES raster_scalar64(id), shadow_offset_x INTEGER REFERENCES raster_scalar64(id), shadow_offset_y INTEGER REFERENCES raster_scalar64(id), shadow_blur INTEGER REFERENCES raster_scalar64(id), outline_color TEXT, outline_width INTEGER REFERENCES raster_scalar64(id), outline_position TEXT);
```
`…/📸️snapshot/🦀️.rs`: `TABLES` becomes 29 with `("raster_layer_style",9)`;
```rust
fn project_style(p:&mut Projection<'_,'_>,id:i64,style:&LayerStyle)->Result<(),ValueError>{
 let mut cells=Vec::with_capacity(8);
 match &style.drop_shadow{Some(shadow)=>{cells.push(Cell::Text(&shadow.color));for value in [shadow.opacity,shadow.offset_x,shadow.offset_y,shadow.blur]{cells.push(Cell::Integer(scalar64(p,value)?));}},None=>for _ in 0..5{cells.push(Cell::Null);}}
 match &style.outline{Some(outline)=>{cells.push(Cell::Text(&outline.color));cells.push(Cell::Integer(scalar64(p,outline.width)?));cells.push(Cell::Text(outline.position.name()));},None=>for _ in 0..3{cells.push(Cell::Null);}}
 p.insert_key("raster_layer_style",id,&cells)
}
// projection, before `match node{`
 if let Some(style)=crate::layer_style(node){project_style(&mut p,key,style)?;}
// Reader
 fn style(&mut self,id:i64)->Result<Option<LayerStyle>,ValueError>{
  if !self.has("raster_layer_style",id){return Ok(None)}
  let v=self.take("raster_layer_style",id)?;
  let drop_shadow=if Self::null(v,1)?{None}else{Some(LayerDropShadow{color:self.text(v,1)?,opacity:self.real(v,2)?,offset_x:self.real(v,3)?,offset_y:self.real(v,4)?,blur:self.real(v,5)?})};
  let outline=if Self::null(v,6)?{None}else{let position=self.text(v,8)?;Some(LayerOutline{color:self.text(v,6)?,width:self.real(v,7)?,position:LayerOutlinePosition::parse(&position).ok_or_else(||invalid("Raster outline position"))?})};
  let style=LayerStyle{drop_shadow,outline};style.validate().map_err(|fault|invalid(fault.code()))?;Ok(Some(style))
 }
```
and in `leaf`, `style:self.style(key)?` for `"pixel"` and `"group"`. Mirror the table in the sibling `🟦️.ts`.

## 6. Every other initializer / exhaustive pattern
Add `style: None` to new layers (create, merge/flatten bake phase 34, importers), `style: style.clone()` in layer cloning (`🌳️layer-tree-helpers` ~154/169, so duplicate and group carry it), and `style`/`..` to exhaustive patterns (`📤️ungroup-layer` ~84). Ungrouping a styled group drops the group's style. Sites found on 2026-12-23 (file line variant; regenerate, other sessions are editing):
```
🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/🦀️.rs 534 Pixel
🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/🦀️.rs 549 Group
🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/🧪️tests/🦀️.rs 30 Pixel
🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/🧪️tests/🦀️.rs 40 Group
🔨️modules/🏠️host/🧰️owned/🧪️tests/undo-regions.rs 63 Pixel
🔨️modules/🏠️host/🧰️owned/🧪️tests/undo-regions.rs 249 Pixel
🔨️modules/🏠️host/🧰️owned/🧪️tests/pixel-work.rs 23 Pixel
🔨️modules/🏠️host/🧰️owned/🧪️tests/stroke-performance.rs 22 Pixel
🔨️modules/🏠️host/🧰️owned/🧪️tests/🦀️.rs 186 Pixel
🔨️modules/🏠️host/🧰️owned/🧪️tests/🦀️.rs 188 Group
🔨️modules/🏠️host/🧰️owned/🧪️tests/🦀️.rs 242 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🏛️vector-and-gif-bridge/🦀️.rs 48 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🏛️vector-and-gif-bridge/🦀️.rs 69 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🏛️vector-and-gif-bridge/🦀️.rs 71 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs 141 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs 142 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs 27 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs 27 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs 27 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 67 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 80 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 89 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 102 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 149 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/borrowed.rs 417 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 43 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 144 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 434 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 446 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 477 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 590 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️testing/🦀️.rs 20 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️dwg-import/🦀️.rs 14 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs 276 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs 277 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🧬️structure/🦀️.rs 181 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🧬️structure/🦀️.rs 184 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 35 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 48 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 57 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs 70 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️layer-tree-helpers/🦀️.rs 113 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️layer-tree-helpers/🦀️.rs 154 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️layer-tree-helpers/🦀️.rs 169 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️layer-tree-helpers/🦀️.rs 196 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 14 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 188 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 199 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 244 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 257 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 266 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 279 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs 403 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧪️stroke-history/🦀️.rs 75 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📤️ungroup-layer/🦀️.rs 84 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📤️ungroup-layer/🦀️.rs 85 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️layer-tree-delta/🦀️.rs 5 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️layer-tree-delta/🦀️.rs 9 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️asset-capacity-vectors/🦀️.rs 52 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧭topology/🧪️tests/🔬️unit/🦀️.rs 7 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧭topology/🧪️tests/🔬️unit/🦀️.rs 11 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs 8 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs 15 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs 162 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/✏️rename/🦀️.rs 6 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧭️layer-and-camera-laws/🦀️.rs 108 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🤝️two-client-collaboration/🦀️.rs 17 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⚖️authoring-law/🦀️.rs 19 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎭️mask-from-selection/🧪️tests/🦀️.rs 239 Group
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🥞️flatten-layers/🧵️work/🦀️.rs 72 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔤️layer-content/🧵️work/🦀️.rs 183 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🥣️companion/🎯️select-pixels/🦀️.rs 10 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🥣️companion/🖼️pixel-edit/🦀️.rs 8 Pixel
🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs 525 Pixel
```
Merge and flatten delete the sources and create a fresh layer, so the baked result has `style: None` and nothing is applied twice.

## 7. Compositing, export, merge
### `X/🚪️io/🧩️composite-and-media/🦀️.rs`
```rust
/// 💄️ The styles of a layer tree, keyed by layer id as the compositor stack is.
pub fn layer_styles(layers:&[RasterLayerNode])->BTreeMap<String,semio_framework_pixels_layer_style::LayerStyle>{
    let mut styles=BTreeMap::new();let mut pending:Vec<&RasterLayerNode>=layers.iter().collect();
    while let Some(layer)=pending.pop(){
        if let Some(style)=semio_s_artifact_raster_raster_model::layer_style(layer){styles.insert(semio_s_artifact_raster_raster_model::layer_node_id(layer).to_owned(),style.clone());}
        if let RasterLayerNode::Group{children,..}=layer{pending.extend(children);}
    }
    styles
}
```
`RasterStackPreparation`: field `styles`, set by `from_layers` with `layer_styles(source)`, cleared by `cancel`. `into_job` takes the grid and styles first:
```rust
    pub fn into_job(self,anchor:Option<[f64;2]>)->Result<RasterStackJob,String> {
        if self.cancelled||self.index!=self.keys.len() {return Err("Composite preparation is incomplete or cancelled".into());}
        let input=RasterStackInput {layers:self.layers,images:/* unchanged */};
        let input=semio_framework_pixels_layer_style_render::styled_input(input,self.styles,anchor).map_err(|error|error.to_string())?;
        Ok(RasterStackJob::new(input))
    }
// raster_composite_job
    let canvas=&document.canvas;
    let mut job=preparation.into_job(Some([canvas.x,canvas.y]))?;job.frame([canvas.x,canvas.y],[canvas.width,canvas.height]);
```
This covers BMP/JPG/TIFF/GIF/PNG serializers and the vector bridge.

### `…/🧵️work/🦀️.rs` (PNG export, merge down, merge layers, flatten)
`RasterCompositeWork` gets two fields beside `data` (not inside `CompositeData`): `styles:BTreeMap<String,LayerStyle>` (`from_layers`: `layer_styles(layers)`) and `styling:Option<StyledStackJob>`. `cancel` also sets `self.styling=None;`. Move the job setup into one function and add phase 8:
```rust
    fn start(&mut self,input:RasterStackInput){
        let mut job=RasterStackJob::new(input);
        if self.banded { job.banded(); }
        if let Some(grid)=self.grid { job.anchor(grid); }
        if let Some((origin,size))=self.frame { job.frame(origin,size); }
        self.data.as_mut().unwrap().job=Some(job);
    }
// phase 1, on `Some((input,progress))`
    if self.styles.is_empty() { self.start(input); } else {
        let anchor=self.frame.map(|(origin,_)|origin).or(self.grid);
        self.styling=Some(StyledStackJob::new(input,std::mem::take(&mut self.styles),anchor));
    }
// phase 2
    2 => { self.preparing.take(); data.phase=if self.styling.is_some(){8}else{3}; Ok(RetainedCloneStep::Progress(header)) }
// new arm before the `phase =>` catch-all
    8 => {
        let remaining=match effect.remaining_work_units(){Ok(remaining)=>remaining,Err(error)=>return fail(error)};
        let budget=usize::try_from(remaining).unwrap_or(usize::MAX).min(COMPOSITE_TURN_UNITS);
        if budget==0 { return idle(); }
        match effect.performed(budget as u64){Ok(true)=>{},Ok(false)=>return fail(refusal("raster.composite-work-grant")),Err(error)=>return fail(error)}
        let styling=self.styling.as_mut().unwrap();
        let styled=styling.advance(budget).and_then(|progress|if progress.done{styling.take_input().map(Some)}else{Ok(None)});
        match styled {
            Ok(None)=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:budget as u128},
            Ok(Some(input))=>{self.styling=None;self.start(input);self.data.as_mut().unwrap().phase=3;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:budget as u128}}
            Err(_)=>fail(refusal("raster.style.render-failed")),
        }
    }
```
The borrow of `data` around these arms needs adjusting for `self.start`. **Open:** the styling job holds input images that are dropped, not retired through the funded close; if the custody law objects, `StyledStackJob` needs `RetireOwned` in the render crate.

### Screen: `🧰️framework/🔨️modules/🗺️surface/🎨️paint`
`📄️document-json/🦀️.rs`: on `LayerNodeJson::Pixel` and `::Group`
```rust
        #[serde(default, deserialize_with = "layer_style")]
        #[value(default)]
        style: Option<semio_framework_pixels_layer_style::LayerStyle>,
```
```rust
/// 💄️ Reads a layer style through its own codec.
fn layer_style<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Option<semio_framework_pixels_layer_style::LayerStyle>, D::Error> {
    Option::<serde_json::Value>::deserialize(source)?.map(|value| semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| serde::de::Error::custom("invalid layer style"))).transpose()
}
```
`RasterDocument` gets `pub(super) styles: Arc<BTreeMap<String, LayerStyle>>` (every initializer too); `parse_document` fills it:
```rust
    let mut styles=BTreeMap::new();let mut pending:Vec<&LayerNodeJson>=doc.layers.iter().collect();
    while let Some(layer)=pending.pop(){match layer{
        LayerNodeJson::Pixel{id,style,..}=>{if let Some(style)=style{styles.insert(id.clone(),style.clone());}}
        LayerNodeJson::Group{id,style,children,..}=>{if let Some(style)=style{styles.insert(id.clone(),style.clone());}pending.extend(children);}
        LayerNodeJson::Adjustment{..}=>{}
    }}
```
`🧩️compositing/🦀️.rs`: the two `LayerNodeJson` patterns in `layers()` get `..`/`style:_`. `Revision` gets `styles:Arc<BTreeMap<String,LayerStyle>>`, compared in `eq`; `revision`, `invalidate` and `advance` take `styles` (callers: `🖥️raster-host/🦀️.rs` ~95 and ~273 pass `&self.document.styles`). `RetainedComposite` gets `styling:Option<StyledStackJob>`, cleared first thing in `abandon`. Replace the head of the job setup in `advance`:
```rust
            if self.job.is_none(){
                if self.styling.is_none(){
                    if self.target.is_none(){self.target=Some(self.revision(layers,styles,buffers));}
                    let styles=if matches!(self.view,View::Mask(_)){BTreeMap::new()}else{(**styles).clone()};
                    self.styling=Some(StyledStackJob::new(self.input(layers,buffers)?,styles,None));
                }
                let styling=self.styling.as_mut().ok_or_else(||String::from("Compositing lost its style pass"))?;
                let progress=styling.advance(budget).map_err(|error|error.to_string())?;
                if !progress.done{self.progress=Some(progress);return Ok(progress);}
                let input=styling.take_input().map_err(|error|error.to_string())?;
                self.styling=None;
                let mut job=RasterStackJob::new(input);
                /* unchanged: masks, seed_masks, refresh, self.job=Some(job) */
            }
```
Picking and transform tools keep reading the unstyled `stack`, so shadows are not clickable. Audit `🕹️transform-tool` (it edits `document.stack`): the styled pass restarts through `invalidate`.

## 8. Editor wiring
- `E/🎮️commands/🪜️commands-2/🦀️.rs`, inside `pub mod commands`:
```rust
    #[path = "../💄️layer-style/🦀️.rs"]
    pub mod layer_style;
```
- `E/🎮️commands/🦀️.rs`: add `layer_style` to the `editor_commands_2::commands::{…}` re-export (line ~49); add `use crate::commands::layer_style::{edit_layer_style, toggle_drop_shadow, toggle_outline};`; append after the last table row:
```rust
        "editLayerStyle" as "layer-style" => edit_layer_style::EditLayerStyle,
        "toggleDropShadow" as "drop-shadow" => toggle_drop_shadow::ToggleDropShadow,
        "toggleOutline" as "outline" => toggle_outline::ToggleOutline,
```
- `E/🔁️action-bridge/🦀️.rs`:
```rust
        "toggleDropShadow" => RasterCommand::ToggleDropShadow(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "toggleOutline" => RasterCommand::ToggleOutline(decode(action, fold(args, &[("ids", "layer_ids")]))?),
```
  The payload's `value` is a `String`, but toggles deliver a bool (and a host may deliver a number), so use `style_value` instead of the plain `fold` for `editLayerStyle`:
```rust
/// 💄️ The layer style payload carries its value as text, whatever control sent it.
fn style_value(args: Option<&semio_framework_value::DslValue>) -> semio_framework_value::DslValue {
    let mut folded = fold(args, &[("id", "layer_id")]);
    if let semio_framework_value::DslValue::Object(entries) = &mut folded {
        for (key, value) in entries {
            if key != "value" { continue; }
            let text = match value { semio_framework_value::DslValue::Bool(on) => Some(on.to_string()), other => other.as_f64().map(|number| number.to_string()) };
            if let Some(text) = text { *value = semio_framework_value::DslValue::String(text); }
        }
    }
    folded
}
        "editLayerStyle" => RasterCommand::EditLayerStyle(decode(action, style_value(args))?),
```
- `E/🖥️app/🦀️.rs` command id list (~63): `"editLayerStyle", "toggleDropShadow", "toggleOutline"`.
- `E/🎮️commands/🔭️view/📇️contracts/🦀️.rs`: the three ids in `RASTER_RETAINED_TOOL_IDS` and three `ArtifactToolPublicationContract { tool_id: "…", lanes: &[ArtifactToolPublicationLane::Artifact] },`.
- `E/🎮️commands/🪜️commands-2/🦀️.rs` descriptions (~43):
```rust
    ("editLayerStyle", ["Sets one member of a layer's drop shadow or outline.", "Setzt eine Einstellung des Schlagschattens oder der Kontur einer Ebene."]),
    ("toggleDropShadow", ["Switches the drop shadow of the selected layers on or off.", "Schaltet den Schlagschatten der ausgewählten Ebenen ein oder aus."]),
    ("toggleOutline", ["Switches the outline of the selected layers on or off.", "Schaltet die Kontur der ausgewählten Ebenen ein oder aus."]),
```
- `E/🔌️app-assembly/🦀️.rs`:
```rust
            .command(raster_internal_command("editLayerStyle", LocalizedLabel::native("Edit Layer Style", "Ebenenstil bearbeiten"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("toggleDropShadow", LocalizedLabel::native("Drop Shadow", "Schlagschatten"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("toggleOutline", LocalizedLabel::native("Outline", "Kontur"), "document", ActionKind::Mutation))
            .action_interactive_job("editLayerStyle", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleDropShadow", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleOutline", InteractiveJobClassification::Migrated)
            .keybinding("alt+shift+s", "toggleDropShadow")
            .keybinding("alt+shift+o", "toggleOutline")
```
  plus `.action_describe` for each with the description texts above.
- `E/🔌️app-assembly/🧪️tests/shortcuts.json`:
```json
    { "keys": "alt+shift+s", "action": "toggleDropShadow", "en": "Drop Shadow", "de": "Schlagschatten" },
    { "keys": "alt+shift+o", "action": "toggleOutline", "en": "Outline", "de": "Kontur" },
```
  and the labels in `E/🧪️tests/🔬️unit/⏪️history-panel/fixture.json`.
- `E/📌️panels/🔍️inspection/🦀️.rs`: `#[path = "💄️style/🦀️.rs"]\nmod style;` and, after the content rows:
```rust
        if let [layer @ (RasterLayerNode::Pixel { .. } | RasterLayerNode::Group { .. })] = selected.as_slice() {
            let enabled = layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.editable);
            style::rows(layer_node_id(layer), semio_s_artifact_raster_raster_model::layer_style(layer), enabled, labels, &mut rows)?;
        }
```
  Up to 12 more rows: check the inspector's node budget.
- `E/🗣️terminology/🦀️.rs`:
```rust
        style_drop_shadow: native_en "Drop shadow", native_de "Schlagschatten", reuse_en "Drop shadow", reuse_de "Schlagschatten";
        style_shadow_color: native_en "Shadow colour", native_de "Schattenfarbe", reuse_en "Shadow colour", reuse_de "Schattenfarbe";
        style_shadow_opacity: native_en "Shadow opacity", native_de "Schattendeckkraft", reuse_en "Shadow opacity", reuse_de "Schattendeckkraft";
        style_shadow_offset_x: native_en "Shadow offset X", native_de "Schattenversatz X", reuse_en "Shadow offset X", reuse_de "Schattenversatz X";
        style_shadow_offset_y: native_en "Shadow offset Y", native_de "Schattenversatz Y", reuse_en "Shadow offset Y", reuse_de "Schattenversatz Y";
        style_shadow_blur: native_en "Shadow blur", native_de "Schattenweichheit", reuse_en "Shadow blur", reuse_de "Schattenweichheit";
        style_outline: native_en "Outline", native_de "Kontur", reuse_en "Outline", reuse_de "Kontur";
        style_outline_color: native_en "Outline colour", native_de "Konturfarbe", reuse_en "Outline colour", reuse_de "Konturfarbe";
        style_outline_width: native_en "Outline width", native_de "Konturbreite", reuse_en "Outline width", reuse_de "Konturbreite";
        style_outline_position: native_en "Outline position", native_de "Konturlage", reuse_en "Outline position", reuse_de "Konturlage";
        style_outline_outside: native_en "Outside", native_de "Außen", reuse_en "Outside", reuse_de "Außen";
        style_outline_center: native_en "Center", native_de "Mitte", reuse_en "Center", reuse_de "Mitte";
        style_outline_inside: native_en "Inside", native_de "Innen", reuse_en "Inside", reuse_de "Innen";
```
- `X/🧬️schema/📢️fault-notices/🦀️.rs`:
```rust
            ("raster.style.color", LocalizedLabel::native("Enter the colour as # followed by six hexadecimal digits for a shadow or eight for an outline.", "Die Farbe als # mit sechs Hexadezimalziffern für den Schatten oder acht für die Kontur eingeben.")),
            ("raster.style.opacity", LocalizedLabel::native("Opacity goes from 0 to 1.", "Die Deckkraft reicht von 0 bis 1.")),
            ("raster.style.offset", LocalizedLabel::native("The shadow offset goes from -1000 to 1000 pixels.", "Der Schattenversatz reicht von -1000 bis 1000 Pixel.")),
            ("raster.style.blur", LocalizedLabel::native("The shadow blur goes from 0 to 250 pixels.", "Die Schattenweichheit reicht von 0 bis 250 Pixel.")),
            ("raster.style.width", LocalizedLabel::native("The outline width goes from 0.5 to 250 pixels.", "Die Konturbreite reicht von 0,5 bis 250 Pixel.")),
            ("raster.style.value", LocalizedLabel::native("This value is not valid for this setting.", "Dieser Wert ist für diese Einstellung ungültig.")),
            ("raster.style.member", LocalizedLabel::native("This layer style setting does not exist.", "Diese Einstellung des Ebenenstils gibt es nicht.")),
            ("raster.style.no-silhouette", LocalizedLabel::native("Adjustment layers have no shape, so they cannot have a shadow or outline.", "Einstellungsebenen haben keine Form und daher weder Schatten noch Kontur.")),
            ("raster.style.render-failed", LocalizedLabel::native("The layer style could not be drawn. Make the layer or the effect smaller.", "Der Ebenenstil konnte nicht gezeichnet werden. Ebene oder Effekt verkleinern.")),
```

## Limits and open points
- A styled layer is rendered alone before the composite, unbanded: with padding it must fit `MAX_IMAGE_PIXELS` (16M) or compositing fails.
- Nothing is cached: every invalidation re-renders every styled layer. Caching planes by (layer content, style) is the next performance step.
- Each styled layer adds up to 3 nodes and images against the 1024 budget.
- Image resize does not scale style widths, offsets or blur.
- Not tested at all: any Rust; the inspector and commands; the integration code in sections 4, 5, 7, 8 (written from reading the call sites).
