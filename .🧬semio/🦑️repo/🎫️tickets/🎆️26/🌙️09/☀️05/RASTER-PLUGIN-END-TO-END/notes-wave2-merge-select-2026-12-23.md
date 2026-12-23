# Wave 2: merge any selected set, select opaque pixels (2026-12-23)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `C` = `X/✏️editor/🎮️commands`.

**State: not mounted.** A build round was running, so no existing file was edited. No cargo was run: none of the Rust here or below has been compiled.

## Confirmed in source
- `merge_range` (`X/✏️editor/🖱️selection`) refuses non-adjacent, different parents, hidden, non-normal blend, adjustment.
- `RasterStackPreparation` finds its input by pointer inside the captured document. A rebuilt ("pruned") tree cannot be fed in; it needs a skip list (edit 1).
- No alpha-to-selection exists. `selectPixels` methods: shapes, wand, all, none, invert, colorRange, refinements.

## New files (nothing mounts them)
| Path under `C` | What |
| --- | --- |
| `🧲️merge-layers/🪢️selection/🦀️.rs`, `📦️packages/🦀️rust` | crate `semio-s-artifact-raster-raster-merge-set`: planner and EN/DE notice |
| `🧲️merge-layers/🪢️selection/🟦️.ts`, `🧪️tests` | TypeScript twin, plan fixture, appearance fixture, Rust and Bun tests |
| `🫥️select-opaque-pixels/🦀️.rs`, `🧬️schema` | command `selectOpaquePixels` |
| `🫥️select-opaque-pixels/🧮️coverage` | crate `semio-s-artifact-raster-raster-opaque-coverage`, TypeScript twin, fixture, Rust and Bun tests |

## Merge semantics
- **Set**: any selected layers, adjacent or not, in any groups. A selected descendant of a selected group counts with its group. At least two visible layers, or one group.
- **Hidden selected layers are excluded, not discarded**: merge shows what is seen, and silently deleting content nobody can see loses work. They stay in place and the notice counts them. Hidden means itself, a parent, or its clipping base is hidden. Hidden layers *inside* a selected group go with the group (as today).
- **Pixels**: the participants composited alone, over transparency, with their blend modes, opacity, masks, clipping and transforms. Groups between a participant and the destination are applied with only the participants in them.
- **Place**: the deepest group holding all participants, at the branch of the topmost one (above that group if the topmost is nested there). Name and id of the topmost participant. Opacity 1.
- **Blend**: normal. Exception: siblings that all use multiply, or all screen, with nothing unselected between them and no clipping, give a layer of that mode; this is exact, translucent pixels included.
- **Appearance is kept** for adjacent normal layers (within the 8-bit bounds in the existing fidelity test), for the multiply/screen case, and when a non-neutral group is taken whole.
- **Where it can differ** the notice says so, with undo as the way back: `between`, `blend`, `group`, `adjustment`.
- **Refused**: missing layer, locked layer or parent, fewer than two, and a clipping stack taken only in part (`raster.merge-clipping-split`).
- Progress, cancel and one-step undo come from the existing `LayerBakeWork` job and single emit. Preview still shows stage text only.

## Alpha-to-selection semantics
- Target pixels: source alpha × enabled mask coverage (nearest mask pixel, linked/unlinked and invert as the compositor). Target mask: mask coverage, inverted if the mask is.
- Replaces the current selection (no add/subtract: pathless methods force `replace`). Fully transparent gives `raster.selection.empty`, selection unchanged.
- Undo: the existing `SetPixelSelection` config mutation. Cancel and progress: the existing `selectPixels` job.
- Key `mod+shift+a` (unused in `shortcuts.json`; not checked against host or browser shortcuts).

## Tests run (Bun)
- `🧲️merge-layers/🪢️selection/🧪️tests/🟦️.ts`: 33 pass, 0 fail.
- `🫥️select-opaque-pixels/🧮️coverage/🧪️tests/🟦️.ts`: 7 pass, 0 fail (sharp channel extract, resize, composite).
- These prove fixtures and TypeScript twins, not the Rust.
- sharp's multiply and screen differ from W3C (and from our compositor) on translucent pixels, up to 22 levels in a probe. sharp checks those modes on opaque pixels only; translucent exactness is checked against a W3C formula written in the test.

## Edits for the edit phase

### 0. Registration
Raster `Cargo.toml`: add members and workspace dependencies
```toml
[workspace.dependencies.semio-s-artifact-raster-raster-merge-set]
path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️merge-layers/🪢️selection/📦️packages/🦀️rust"

[workspace.dependencies.semio-s-artifact-raster-raster-opaque-coverage]
path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🫥️select-opaque-pixels/🧮️coverage/📦️packages/🦀️rust"
```
Add `{ workspace = true }` dependencies: merge-set to `editor-commands`, `editor-merge`, `editor-panels`; opaque-coverage to `editor-commands`. Add both package names to the list in `📦️packages/🦀️rust/📜️script.ts`. Then `repo cargo … update --workspace --offline`.

**Size**: `editor-commands` was at 259,416 of 262,144. Edits 3 and 5 add to it, by estimate about 2 KB of the 2.7 KB left. Measure before building.

### 1. `X/🚪️io/🧩️composite-and-media/🧵️prepare/🦀️.rs`
- `struct Data`: add field `skip:Vec<String>`; in `Default` add `skip:Vec::new()`.
- In `impl RasterStackPreparation` add:
```rust
    /// ✂️ Leaves the named layers and their subtrees out of the captured range. Set before the first advance.
    pub fn skip(&mut self,ids:&[String]){if let Some(data)=self.data.as_mut(){data.skip=ids.to_vec();}}
```
- Phase `3`, replace `let (_,layer)=source(document,data)?;data.nodes+=1;` with
```rust
let (_,layer)=source(document,data)?;if data.skip.iter().any(|id|id==layer_node_id(layer)){data.at[data.depth]+=1;data.phase=18;return Ok(())}data.nodes+=1;
```

### 2. `X/🚪️io/🧩️composite-and-media/🧵️work/🦀️.rs`, after `from_layers`
```rust
    /// ✂️ Composites `layers` without the named subtrees, locks already judged by the caller.
    pub fn without(document:&RasterSnapshot,layers:&[RasterLayerNode],skip:&[String])->Result<Self,ValueError>{let mut work=Self::from_layers(document,layers,false)?;if let Some(preparing)=work.preparing.as_mut(){preparing.skip(skip);}Ok(work)}
```

### 3. `C/🥞️flatten-layers/🧵️work/🦀️.rs`
Import: `use semio_s_artifact_raster_raster_merge_set::{layer_at,MergeSet};`

`struct Data`: add `set:Option<MergeSet>`; in `Default` add `set:None`.

Add beside `fn reference`:
```rust
fn taken<'a>(set:Option<&MergeSet>,plan:&Plan,document:&'a RasterSnapshot,index:usize)->Result<&'a RasterLayerNode,ValueError>{match set{Some(set)=>set.removed.get(index).and_then(|path|layer_at(&document.layers,path)),None=>plan.roots(document)?.get(index)}.ok_or_else(||refused("raster.bake-selection-range-changed"))}
```
Replace `over_range` (whole function and docstring) with:
```rust
    /// 🧲️ A merge of an admitted set of layers.
    pub fn over_selection(command:&RasterCommand,document:&RasterSnapshot,set:MergeSet)->Result<Self,ValueError>{
        if document.layers.len()>4096{return Err(refused("raster.bake-layer-budget"))}let depth=set.parent_path.len();if depth>32{return Err(refused("raster.bake-depth-budget"))}
        let count=if depth==0{document.layers.len()}else{match layer_at(&document.layers,&set.parent_path){Some(RasterLayerNode::Group{children,..})=>children.len(),_=>return Err(refused("raster.bake-selection-path-changed"))}};
        let mut data=Data::default();data.plan.selected[..depth].copy_from_slice(&set.parent_path);data.plan.selected_depth=depth;data.plan.count=count;data.phase=1;data.set=Some(set);data.plan.roots(document)?;
        Ok(Self{default_name:"",document:document as*const _ as usize,command:command as*const _ as usize,data:ManuallyDrop::new(Some(data)),preparing:ManuallyDrop::new(None),hash:None,equality:None,retirement:Default::default(),pending:RetirementDemand{depth:1,..Default::default()},closing:false,failed:false})
    }
```
In `selected`, per phase:
- `1`: replace `let composite=RasterCompositeWork::from_layers(document,roots,true)?.anchored(grid);` with
```rust
let composite=match data.set.as_ref(){Some(set)=>RasterCompositeWork::without(document,roots,&set.skipped)?,None=>RasterCompositeWork::from_layers(document,roots,true)?}.anchored(grid);
```
- `22`: replace `if data.plan.inside(){` with
```rust
let inside=match data.set.as_ref(){Some(set)=>set.removed.iter().any(|path|data.plan.path[..=data.plan.depth].starts_with(path)),None=>data.plan.inside()};if inside{
```
- `25`: replace `let count=data.plan.count+` with `let count=data.set.as_ref().map_or(data.plan.count,|set|set.removed.len())+`.
- `26`:
```rust
            26=>{if data.cursor==data.set.as_ref().map_or(data.plan.count,|set|set.removed.len()){data.cursor=0;data.phase=28;}else{let node=taken(data.set.as_ref(),&data.plan,document,data.cursor)?;if copy(layer_node_id(node),&mut data.scratch,body,work,actual)?{data.phase=27;}}},
```
- `34`: replace `blend_mode:RasterBlendMode::Normal,` with `blend_mode:data.set.as_ref().map_or(RasterBlendMode::Normal,|set|set.blend),`.
- `35` and `36` (MERGE arms): replace `let top=&data.plan.roots(document)?[data.plan.count-1];` with
```rust
let last=data.set.as_ref().map_or(data.plan.count,|set|set.removed.len())-1;let top=taken(data.set.as_ref(),&data.plan,document,last)?;
```
and in `36` use `_ if MERGE=>{let last=data.set.as_ref().map_or(data.plan.count,|set|set.removed.len())-1;layer_name(taken(data.set.as_ref(),&data.plan,document,last)?)},`.
- `41`: replace `index:data.plan.start,` with `index:data.set.as_ref().map_or(data.plan.start,|set|set.insert),`.

### 4. `C/🧲️merge-layers/🧵️work/🦀️.rs`
- Imports: drop `merge_range`; add `use semio_s_artifact_raster_raster_merge_set::{merge_set, MergeNotes};`.
- Delete `parent_path`. Replace `admit`:
```rust
/// 🎟️ Admits the merge of `ids` as one bake of that set, with what the user has to be told about it.
pub fn admit(command: &RasterCommand, document: &RasterSnapshot, ids: &[String]) -> Result<(LayerBakeOwner<true>, MergeNotes), ValueError> {
    let set = merge_set(&document.layers, ids).map_err(refused)?;
    let notes = set.notes;
    Ok((LayerBakeOwner::over_selection(command, document, set)?, notes))
}
```
- `struct MergeLayersWork`: add `notes: MergeNotes,`.
- In `step`, replace `self.bake.adopt(admit(input.command, input.snapshot, &ids)?);` with
```rust
            let (owner, notes) = admit(input.command, input.snapshot, &ids)?;
            self.bake.adopt(owner);
            self.notes = notes;
```
- In the `Complete` arm, after the selection effect:
```rust
                let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
                emit.effects.extend(self.notes.notice(locale).map(|message| semio_plugin::Effect::Notify { message }));
```
- Crate docstring: "the selected set is admitted here…".

### 5. Alpha-to-selection
`C/🎯️select-pixels/🦀️.rs`:
- `pathless_method`: `matches!(method,"all"|"none"|"invert"|"colorRange"|"opaque")`.
- In `initialize_raster`, before `if request.method=="colorRange"{`:
```rust
        if request.method=="opaque"{
            if !self.points.is_empty(){return Err(refused("raster-selection-path-invalid"));}
            let count=self.count();self.matched.try_reserve_exact(count).map_err(|_|refused("raster-selection-reservation-failed"))?;self.stage=3;return Ok(());
        }
```
- Stage `3`, turn `let progress=if self.request.as_ref().is_some_and(|request|request.method=="colorRange"){` into a first branch
```rust
                let progress=if self.request.as_ref().is_some_and(|request|request.method=="opaque"){
                    let request=self.request.as_ref().ok_or_else(||refused("raster-selection-request-missing"))?;let before=self.matched.len();
                    let progress=semio_s_artifact_raster_raster_opaque_coverage::advance_layer(snapshot,&request.layer_id,&request.target,request.width,request.height,&mut self.matched,maximum_work.min(grant.maximum_copy_bytes.min(32768)),continue_work).map_err(refused)?;
                    self.cpu_units=self.matched.len()-before;self.pixel_writes=Some(self.cpu_units);Ok(progress)
                }else if self.request.as_ref().is_some_and(|request|request.method=="colorRange"){
```
- Stage `5`: `else if request.method=="colorRange"||request.method=="opaque"{&self.matched}`.
- Stage `6`, first line after `let count`: `if request.method=="opaque"&&self.run_count==0{return Err(refused("raster-selection-empty"));}`
- The source image is borrowed from the snapshot each turn; `validate_work_roots` already pins it.

Command wiring, one line each beside `selectAllPixels`:
| File | Edit |
| --- | --- |
| `C/🪜️commands-2/🦀️.rs` | `#[path = "../🫥️select-opaque-pixels/🦀️.rs"] pub mod select_opaque_pixels;`; description row `("selectOpaquePixels", ["Selects the opaque pixels of the selected layer, its mask included.", "Wählt die deckenden Pixel der ausgewählten Ebene samt Maske aus."])` |
| `C/🦀️.rs` | add to the `commands_2` re-export; `"selectOpaquePixels" as "select-opaque-pixels" => select_opaque_pixels::SelectOpaquePixels,`; add to the `use crate::commands::{…}` line |
| `C/🔭️view/📇️contracts/🦀️.rs` | id in the list at line 39; contract with `lanes: &[ArtifactToolPublicationLane::HostOnly]` |
| `X/✏️editor/🔁️action-bridge/🦀️.rs` | `"selectOpaquePixels" => RasterCommand::SelectOpaquePixels(decode(action, plain())?),` |
| `X/✏️editor/🧵️retained-commands/🦀️.rs` | add the variant to the `if let` pattern, the `use`, and `RasterCommand::SelectOpaquePixels(_) => select_opaque_pixels::on_layer(layer, &session),` |
| `X/✏️editor/🔌️app-assembly/🦀️.rs` | `.command(…"selectOpaquePixels", LocalizedLabel::native("Select Opaque Pixels", "Deckende Pixel auswählen"), "selection", ActionKind::View))`, `.action_describe` (text above), `.action_interactive_job("selectOpaquePixels", InteractiveJobClassification::Migrated)`, `.keybinding("mod+shift+a", "selectOpaquePixels")` |
| `X/✏️editor/🖥️app/🦀️.rs` | wherever `selectAllPixels` is listed |
| `…/🔌️app-assembly/🧪️tests/shortcuts.json` | `{ "keys": "mod+shift+a", "action": "selectOpaquePixels", "en": "Select Opaque Pixels", "de": "Deckende Pixel auswählen" },` |
| wire-and-action-bridge laws | command count +1 and the new row |
| `📌️panels/🔍️inspection/🌈️operations/🦀️.rs` | in the select loop add `("select-opaque", "opaque", labels.select_opaque)` |
| `🗣️terminology/🦀️.rs` | `select_opaque: native_en "Select Opaque Pixels", native_de "Deckende Pixel auswählen", reuse_en "Select Opaque Pixels", reuse_de "Deckende Pixel auswählen";` |

### 6. Merge texts, panel, clean-up
- `📌️panels/🔍️inspection/🦀️.rs` line 248–252: import only `selected_roots`; `let mergeable = semio_s_artifact_raster_raster_merge_set::merge_set(&document.layers, selected_ids).is_ok();`
- Terminology `merge_layers_hint` (native and reuse): "Select at least two visible, unlocked layers, or one group." / "Mindestens zwei sichtbare, entsperrte Ebenen oder eine Gruppe auswählen."
- `C/🪜️commands-2/🦀️.rs` and app-assembly description of `mergeLayers`: "Merges any selected layers into one pixel layer. Says where the picture may differ. Undo restores them." / "Vereint beliebige ausgewählte Ebenen zu einer Pixelebene. Meldet, wo das Bild abweichen kann. Rückgängig stellt sie wieder her."
- Fault notices: remove `raster.merge.not-adjacent`; add `("raster.merge.clipping-split", LocalizedLabel::native("A clipping group can only be merged as a whole. Select its base layer and every layer clipped to it.", "Eine Schnittmaskengruppe lässt sich nur ganz vereinen. Die Basisebene und alle darauf begrenzten Ebenen auswählen.")),`. Keep `backdrop-dependent` (merge down).
- `X/✏️editor/🖱️selection/🦀️.rs`: delete `MergeRange` and `merge_range` with their docstrings.
- `C/🧲️merge-layers`: delete `🟦️.ts` (old twin) and `🧪️tests/🧫️fixtures/🔣️.json` `admitted`/`refused`; in `🧪️tests/🦀️.rs` delete `outline`, `admission_matches_the_shared_vectors` and the `merge_range` import; in `🧪️tests/🟦️.ts` delete `parse`, the two `mergeRange` loops, and take the pixel test's range from `mergeSet` of `../🪢️selection/🟦️.ts`.

## Open after mounting
- Compile and run both new crates, `editor-merge`, `editor-commands`, `editor-panels`, wire and fault-notice laws.
- No test drives the generalised bake or the `opaque` method through a job; add cases for non-adjacent and cross-group merges to the fidelity test (real retained merge, then undo restores the document), and an `opaque` case to the select-pixels tests.
- A clipping layer that is unselected and hidden may clip to a different base after a merge; it shows only once unhidden.
- Browser check in both hosts: multi-select in the layer list, `mod+e`, the notice in EN and DE, `mod+shift+a`, undo.
