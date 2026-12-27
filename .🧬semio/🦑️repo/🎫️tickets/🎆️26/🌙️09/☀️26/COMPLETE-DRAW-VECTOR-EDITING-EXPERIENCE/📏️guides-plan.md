# 📏️ Ruler guides: phase B edit list

**2026-12-24: the list is `🧾️edits/guides.json` (batch 12b); it supersedes the steps below.** Changed against them: digest tags 40–43, SQLite table 42, `SnapGesture::with_guides`, the host drag lives in `📐️Canvas2dHost/📏️guides/🎛️session` (handles a turned view; grabs existing guides only under selection tools).

Written 2026-12-22, phase A. **Nothing here is compiled or run.** Phase B starts after "tree compiles". Guides land before fonts (agreed: fonts take binary tags 33/34 and SQLite table 41).

`D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`, `S` = `D/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `A` = `S/🧬️schema`, `M` = `D/🏅️standards/🔖️1/🪆️subsets/🏷️metadata`, `H` = `D/🔨️modules/🏠️host/🧰️owned`, `F` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`, `T` = this folder.

Every "after X" means: insert directly after the text X, which must match once. Reread each file first.

## Event form and why

| Event | Payload | Inverse | Against the state at its position |
| --- | --- | --- | --- |
| `create-guide` | `guideId, axis, position, locked` | `delete-guide` | equal guide exists: no-op; other guide under the id: `mutation.duplicate-id`; more than 1024 or unreachable position: `mutation.invariant` |
| `move-guide` | `guideId, position` | `move-guide` | missing: `mutation.target-missing`; locked: `mutation.target-mismatch`; same place: no-op |
| `set-guide-locked` | `guideId, locked` | `set-guide-locked` | missing: error; same value: no-op; last writer wins |
| `delete-guide` | `guideId` | `create-guide` | missing: no-op; locked: `mutation.target-mismatch` |

- Guides are a **map keyed by id**, not a list: a guide has no authored order, so two users adding at once cannot collide on an index, and undo restores the exact document. It reuses the asset map's diff shape (`entries: id -> guide | null`). This differs from the list in `🗂️document-structure.md`.
- **No `clear-guides` event.** "Clear all" is one edit of `delete-guide` per unlocked guide the author sees; a guide someone else adds meanwhile survives, and undo restores exactly the cleared ones.
- **No axis event.** Alt on an existing guide is one edit: `delete-guide` + `create-guide` under the same id.
- "Lock all" and "hide all" are local window configuration (`guidesLocked`, `guidesVisible`), as decided in `🗂️document-structure.md`; the per-guide lock is shared.
- Idempotent: repeating create or delete is a warning, never an error. No CRDT: events are totally ordered and checked in place.
- Known edge: undo of a create that someone else has locked since is refused (`delete-guide` on a locked guide).
- Several artboards later: add optional `artboardId` to `DrawingGuide`; positions stay document coordinates.
- Guide ids come from `prepare_identity`, so concurrent adds never clash.
- Retained semantic preparation (`🧬️mutations/🧳️retained`) does **not** recognise the guide events, exactly like `create-layer` and the image asset events. Only the retained diff predicates change.

## Already written (new, unmounted)

- `A/📏️guide/{🦀️.rs,🟦️.ts}` model
- `M/🧬️schema/🧬️mutations/{➕️create-guide,↔️move-guide,🔐️set-guide-locked,🗑️delete-guide}/` (manifest, schema, Rust and TS mutation/diff/inverse)
- `A/🧬️mutations/🧪️tests/🔬️guide-events/{🦀️.rs,🟦️.ts}`, cases `S/🧪️tests/🧫️fixtures/🧬️guide-events/🔣️.json`
- `E/🎮️commands/📏️guide/` (commands, planning, test, cases)
- `E/📌️panels/🔍️properties/📏️guides/🦀️.rs` inspector rows
- `F/📏️guides/✋️drag/` ruler drag and numeric entry, TS + Rust + shared cases
- `T/📏️guides-staged/` per-event quartets; `T/📏️guides-terms-draft.md`

## Order

1 model → 2 diff → 3 mutations → 4 host → 5 schemas, codecs, validation → 6 editor → 7 canvas host → 8 catalogs, tests, fixtures → 9 grep.

## 1. Model

`A/🦀️.rs`
- before `#[path="📝️text/🧵️path/🦀️.rs"]`: `#[path = "📏️guide/🦀️.rs"]\npub mod guide;\npub use guide::{DrawingGuide, DrawingGuideAxis};\n`
- `DrawingArtifact`: after `    pub artboard: Option<DrawingArtboard>,\n}\n//#endregion 🔖️Artifact` add inside the struct `    #[state(artifact)]\n    pub guides: semio_framework_value::paged::PagedMap<DrawingGuide, {usize::MAX}>,`
- `default_drawing_document`: after `assets: Default::default(),` add `guides: Default::default(),`
- `DrawingArtifact::default`: `assets: Default::default(), artboard: Some(...)` gains `, guides: Default::default()`
- `to_snapshot`: after `artboard: self.artboard.clone()` add `, guides: self.guides.clone()`; `from_snapshot`: after `artboard: snapshot.artboard` add `, guides: snapshot.guides`; `replace_document`: after `self.artboard = snapshot.artboard;` add `self.guides = snapshot.guides;`

`A/📸️snapshot/🦀️.rs`
- import `DrawingGuide` in the `use crate::{…}` line
- after `    pub artboard: Option<DrawingArtboard>,`:
```rust
    #[state(artifact)]
    #[value(default, skip_serializing_if = "semio_framework_value::paged::PagedMap::is_empty")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "semio_framework_value::paged::PagedMap::is_empty"))]
    pub guides: semio_framework_value::paged::PagedMap<DrawingGuide, {usize::MAX}>,
```
- `Default`: add `guides: semio_framework_value::paged::PagedMap::default()`
- `retire_decoded_drawing_snapshot`: destructure `…, artboard, guides }`; after `artboard.retire_decoded();` add `guides.retire_decoded();`

`A/📸️snapshot/🌱️minimal/🦀️.rs` — both literals: `assets: Default::default(),` → `assets: Default::default(), guides: Default::default(),` (two matches, both change).

Other literals without `..` (add `guides: Default::default()`): `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` (`reconstruct`), `S/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`, `S/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`, `✏️s/🔌️plugins/📏️layout/…/🚪️io/🔀️interchange/🪆️drawing/🦀️.rs`.

## 2. Diff

`A/🔺️diff/🦀️.rs`
- import `DrawingGuide` next to `DrawingArtboard`
- after `    pub artboard: Option<Option<DrawingArtboard>>,`:
```rust
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub guides: Option<DrawingGuidesDelta>,
```
- after the `DrawingAssetsDelta` struct:
```rust
/// 📏️ Guides by identity; no value removes the guide.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase", default))]
pub struct DrawingGuidesDelta {
    pub entries: RetainedOrderedMap<String, Option<DrawingGuide>>,
}
```
- after `diff_assets`:
```rust
/// 📏️ One guide written or, without a value, removed.
pub fn diff_guide(id: String, guide: Option<DrawingGuide>) -> DrawingDiff {
    DrawingDiff { guides: Some(DrawingGuidesDelta { entries: [(id, guide)].into() }), ..Default::default() }
}
```
(The skip keeps every committed diff fixture unchanged.)

`A/🔺️diff/🩹️apply-delta/🦀️.rs`
- import `DrawingGuide`, `DrawingGuidesDelta`
- after `apply_assets_delta`:
```rust
fn apply_guides_delta(guides: &mut PagedMap<DrawingGuide, {usize::MAX}>, delta: &DrawingGuidesDelta) -> protocol::MutationApplyResult<()> {
    for (key, value) in &delta.entries {
        if value.is_none() && guides.get(key).is_none() {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "removed guide does not exist").at([key.as_str()]));
        }
    }
    for (key, value) in &delta.entries {
        match value {
            Some(guide) => { guides.insert(key.clone(), *guide); }
            None => { guides.remove(key); }
        }
    }
    Ok(())
}
```
- after `impl DrawingAssetsDelta { … }`:
```rust
impl DrawingGuidesDelta {
    /// 🔁️ The entries that restore the BASE value of every guide this delta touches.
    pub(super) fn inverse(&self, base: &PagedMap<DrawingGuide, {usize::MAX}>) -> Self {
        Self { entries: self.entries.keys().map(|key| (key.clone(), base.get(key).copied())).collect() }
    }
}
```
- `absorb`: after the `match (&mut self.assets, other.assets) { … }` block:
```rust
        match (&mut self.guides, other.guides) {
            (Some(dst), Some(src)) => dst.entries.cold_extend(src.entries.into_entries()),
            (None, Some(src)) => self.guides = Some(src),
            _ => {}
        }
```
- `apply`: after `next.artboard = artboard.clone();\n        }` add `if let Some(guides) = &self.guides { apply_guides_delta(&mut next.guides, guides).map_err(|error| error.under(["guides"]))?; }`
- `is_empty`: append `&& self.guides.as_ref().is_none_or(|guides| guides.entries.is_empty())`
- `inverse`: after `artboard: self.artboard.as_ref().map(|_| base.artboard.clone()),` add `guides: self.guides.as_ref().map(|delta| delta.inverse(&base.guides)),`

`A/🔺️diff/🧳️retained/🦀️.rs` — `artboard_only` and `empty` gain `&&d.guides.is_none()`; in `patch` change `||v.artboard.is_some(){return Err(bad())}` to `||v.artboard.is_some()||v.guides.is_some(){return Err(bad())}`.

`A/🔺️diff/🧳️retained/✋️transforms/🦀️.rs` — in `count`: `||d.artboard.is_some()` → `||d.artboard.is_some()||d.guides.is_some()`.

## 3. Mutations

`M/🦀️.rs`, after the `set_artboard` module (four blocks, same shape):
```rust
#[path = "."]
pub mod create_guide {
    #[path = "🧬️schema/🧬️mutations/➕️create-guide/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "🧬️schema/🧬️mutations/➕️create-guide/↩️inverse/🦀️.rs"]
    pub mod inverse;
    #[path = "🧬️schema/🧬️mutations/➕️create-guide/🦠️mutation/🦀️.rs"]
    pub mod mutation;
}
```
then `move_guide` (`↔️move-guide`), `set_guide_locked` (`🔐️set-guide-locked`), `delete_guide` (`🗑️delete-guide`).

`A/🧬️mutations/🦀️.rs`
- after `    ReplaceTextPath(ReplaceTextPath),`: `    CreateGuide(CreateGuide),\n    MoveGuide(MoveGuide),\n    SetGuideLocked(SetGuideLocked),\n    DeleteGuide(DeleteGuide),`
- after `    "replace-text-path",`: `    "create-guide",\n    "move-guide",\n    "set-guide-locked",\n    "delete-guide",`
- before `//#region 🔖️Apply`: `use semio_s_artifact_draw_drawing_metadata::{create_guide::mutation::CreateGuide, delete_guide::mutation::DeleteGuide, move_guide::mutation::MoveGuide, set_guide_locked::mutation::SetGuideLocked};`
- after the `mod tests;` of `🔬️unit`: `#[cfg(test)]\n#[path = "🧪️tests/🔬️guide-events/🦀️.rs"]\nmod guide_events_tests;`
- binary/text codecs are derived; check `🚪️io/{💾️binary,📝️text}/🧬️mutations/🦀️.rs` for a variant match while grepping.

## 4. Host (`H`)

`🧩️mutation-candidate/🦀️.rs`, after `drawing_mutation_asset_id`:
```rust
pub(super) fn drawing_mutation_guide_id(mutation: &DrawingMutation) -> &DrawingNativeText { match mutation { DrawingMutation::CreateGuide(value) => &value.guide_id, DrawingMutation::MoveGuide(value) => &value.guide_id, DrawingMutation::SetGuideLocked(value) => &value.guide_id, _ => unreachable!("guide id clone source is projected from its own variant") } }
```

`🪜️candidate-step/🦀️.rs` — `GUIDES` below = `DrawingMutation::CreateGuide(_) | DrawingMutation::MoveGuide(_) | DrawingMutation::SetGuideLocked(_) | DrawingMutation::DeleteGuide(_)`, written out.
- BindOverlay `matches!(mutation, DrawingMutation::ImportImageAsset(_) | DrawingMutation::RemoveImageAsset(_) | DrawingMutation::DuplicateLayer(_) | …)`: add `| GUIDES` (goes straight to Apply).
- `step_preflight_mutation`, the `matches!` leading to `PrepareOwnedValue`: add `| GUIDES`.
- `step_prepare_owned_value`, before `            _ => {}`:
```rust
            DrawingMutation::CreateGuide(_) | DrawingMutation::MoveGuide(_) | DrawingMutation::SetGuideLocked(_) => { if !self.prepare_native_text(mutation_ref.project(15, drawing_mutation_guide_id), cx)? { return Ok(false); } }
```
- `step_apply`, first `match mutation`, before the `SetArtboard` arm of the end (arms return like the asset arms; no-ops must not fail because history may hold them):
```rust
            DrawingMutation::CreateGuide(value)=>{
                let key=self.text_clone.as_mut().ok_or("drawing-store.guide-key-clone")?.take().ok_or("drawing-store.guide-key-incomplete")?;
                if source.guides.get(&value.guide_id).is_none(){source.guides.insert(key,DrawingGuide{axis:value.axis,position:value.position,locked:value.locked});}
                drop(self.text_clone.take());
                self.overlay.as_mut().ok_or("drawing-store.mutation-overlay-missing")?.commit(source)?;self.phase=DrawingMutationCandidatePhase::Complete;cx.consume_fuel(1);return Ok(false);
            }
            DrawingMutation::MoveGuide(value)=>{
                let key=self.text_clone.as_mut().ok_or("drawing-store.guide-key-clone")?.take().ok_or("drawing-store.guide-key-incomplete")?;
                let mut guide=source.guides.get(&value.guide_id).copied().ok_or("drawing-store.guide-missing")?;
                guide.position=value.position;source.guides.insert(key,guide);drop(self.text_clone.take());
                self.overlay.as_mut().ok_or("drawing-store.mutation-overlay-missing")?.commit(source)?;self.phase=DrawingMutationCandidatePhase::Complete;cx.consume_fuel(1);return Ok(false);
            }
            DrawingMutation::SetGuideLocked(value)=>{
                let key=self.text_clone.as_mut().ok_or("drawing-store.guide-key-clone")?.take().ok_or("drawing-store.guide-key-incomplete")?;
                let mut guide=source.guides.get(&value.guide_id).copied().ok_or("drawing-store.guide-missing")?;
                guide.locked=value.locked;source.guides.insert(key,guide);drop(self.text_clone.take());
                self.overlay.as_mut().ok_or("drawing-store.mutation-overlay-missing")?.commit(source)?;self.phase=DrawingMutationCandidatePhase::Complete;cx.consume_fuel(1);return Ok(false);
            }
            DrawingMutation::DeleteGuide(value)=>{
                source.guides.remove(&value.guide_id);
                self.overlay.as_mut().ok_or("drawing-store.mutation-overlay-missing")?.commit(source)?;self.phase=DrawingMutationCandidatePhase::Complete;cx.consume_fuel(1);return Ok(false);
            }
```
- the second (trailing) match: after the `ImportImageAsset | RemoveImageAsset => unreachable!` arm add `GUIDES => unreachable!("guide events commit before scalar mutation")`.
- import `DrawingGuide` and `drawing_mutation_guide_id`. Verify while reading that `text_clone` is the slot `prepare_native_text` fills.

`🔏️digest/🧾️mutation-digest/🦀️.rs`
- `variant`: after `DrawingMutation::ReplaceTextPath(_) => 28,`: `CreateGuide(_) => 29, MoveGuide(_) => 30, SetGuideLocked(_) => 31, DeleteGuide(_) => 32`
- per-variant match: `DrawingMutation::RemoveImageAsset(_) | DrawingMutation::DeleteLayer(_) =>` gains `| DrawingMutation::DeleteGuide(_)`; before it:
```rust
            DrawingMutation::CreateGuide(value)=>match self.phase{2=>{self.credit.observe(digest,3,&[value.axis.index() as u8,u8::from(value.locked)],cx)?;self.phase=3;Ok(false)},3=>{self.credit.scalar_f64(digest,4,value.position,cx)?;self.phase=4;Ok(false)},_=>self.finish(digest,cx)}
            DrawingMutation::MoveGuide(value)=>if self.phase==2{self.credit.scalar_f64(digest,3,value.position,cx)?;self.phase=3;Ok(false)}else{self.finish(digest,cx)}
            DrawingMutation::SetGuideLocked(value)=>if self.phase==2{self.credit.observe(digest,3,&[u8::from(value.locked)],cx)?;self.phase=3;Ok(false)}else{self.finish(digest,cx)}
```
- `drawing_mutation_target_owner`: four arms `DrawingMutation::X(value) => Some(&value.guide_id),`

`📐️footprint/🦀️.rs`
- `DrawingRecordFootprintSource::field`, Snapshot arm: `match index { 0 => Some(&value.schema), 1 => Some(&value.id), 2 => value.title.as_ref(), _ => value.guides.entry_at(index - 3).map(|(key, _)| key) },`
- add to the impl:
```rust
    /// 🔢️ How many owned texts the record holds beside its collections.
    pub fn fields(self) -> usize {
        match self { Self::Snapshot(value) => 3 + value.guides.len(), Self::Asset(..) => 3 }
    }
```
- cursor phase 0, after the `value.assets.retained_entries()` add: `self.add(value.guides.retained_entries().capacity().checked_add(1).ok_or("drawing-store.record-footprint-item-overflow")?, value.guides.retained_entries().allocated_bytes())?;`
- phase 1: `if self.field < 3 {` → `if self.field < source.fields() {`

## 5. Schemas, codecs, validation

`A/🟦️.ts`: import `{parseDrawingGuide,type DrawingGuide,type DrawingGuides} from "./📏️guide/🟦️.ts"` and re-export `export type {DrawingGuide,DrawingGuides};`; in `DrawingArtifact` after `artboard?: DrawingArtboard;` add `/** 📏️ @state artifact */\n  guides?: DrawingGuides;`; in `parseDrawingArtifact` after the `artboard:` row: `guides: row["guides"] === undefined ? undefined : Object.fromEntries(Object.entries(drawingDrawingArtifactGuardObject(row["guides"], `${at}.guides`)).map(([key, item]) => [key, parseDrawingGuide(item, `${at}.guides.${key}`)])),`
`A/📸️snapshot/🟦️.ts`: same field and parser row.
`A/🔺️diff/🟦️.ts`: `guides?: DrawingGuidesDelta;`, `export interface DrawingGuidesDelta {\n  entries: Record<string, DrawingGuide | null>;\n}`, parser row `...(Object.hasOwn(row, "guides") ? { guides: row["guides"] == null ? undefined : { entries: Object.fromEntries(Object.entries(drawingDrawingDiffGuardObject(drawingDrawingDiffGuardObject(row["guides"], `${at}.guides`)["entries"], `${at}.guides.entries`)).map(([key, item]) => [key, item === null ? null : parseDrawingGuide(item, `${at}.guides.entries.${key}`)])) } } : {}),`

`A/🔣️.json`: property `"guides": {"type":"object","maxProperties":1024,"additionalProperties":{"$ref":"#/$defs/DrawingGuide"},"x-semio-state":"artifact"}` after `artboard`; `$defs.DrawingGuide`: `{"title":"DrawingGuide","type":"object","additionalProperties":false,"required":["axis","position","locked"],"properties":{"axis":{"type":"string","enum":["x","y"]},"position":{"type":"number","format":"double","minimum":-10000000,"maximum":10000000},"locked":{"type":"boolean"}}}`.
`A/📸️snapshot/🔣️.json`: same property with `$ref` `https://json.schemas.assets.semio-tech.com/s/drawing/drawing/artifact.json#/$defs/DrawingGuide`.
`A/🔺️diff/🔣️.json`: property `guides` = `anyOf [{"$ref":"#/$defs/DrawingGuidesDelta"},{"type":"null"}]`; `$defs.DrawingGuidesDelta`: object, `entries` object with `additionalProperties: anyOf [artifact DrawingGuide, null]`.
`A/🛰️.proto`: `optional` none needed: after `optional DrawingArtboard artboard = 6;` add `  // @state artifact\n  map<string, DrawingGuide> guides = 7;` and `message DrawingGuide { string axis = 1; double position = 2; bool locked = 3; }` after `message DrawingArtboard`.
`A/📸️snapshot/🛰️.proto`: `  map<string, semio.s.draw.drawing.artifact.DrawingGuide> guides = 7;`
`A/🔺️diff/🛰️.proto`: `message DrawingGuidesDeltaEntry { string key = 1; optional semio.s.draw.drawing.artifact.DrawingGuide value = 2; }`, `message DrawingGuidesDelta { repeated DrawingGuidesDeltaEntry entries = 1; }`, `optional DrawingGuidesDelta guides = 7;`
`A/🔗️.graphql`: `guides: [DrawingGuideEntry!]! @state(class: ARTIFACT)`, `enum DrawingGuideAxis { x y }`, `type DrawingGuide { axis: DrawingGuideAxis! position: Float! locked: Boolean! }`, `type DrawingGuideEntry { key: String! value: DrawingGuide! }`. `A/📸️snapshot/🔗️.graphql`: field plus `# import DrawingGuideEntry from "../🔗️.graphql"`. `A/🔺️diff/🔗️.graphql`: `guides: DrawingGuidesDelta @state(class: ARTIFACT)` with `DrawingGuidesDelta`/`Entry` like the assets pair.
`A/🧬️mutations/🔣️.json`: four `$ref` entries `…/draw/drawing/1/metadata/mutation/{create-guide,move-guide,set-guide-locked,delete-guide}/schema.json`.
`A/🧬️mutations/🟦️.ts`: four `import type {…} from "../../../🏷️metadata/🧬️schema/🧬️mutations/<dir>/🦠️mutation/🟦️.ts";` and union rows `| ({ mutation: "createGuide" } & CreateGuide)` etc.
`A/🧬️mutations/🔗️.graphql`: `type CreateGuide { guideId: ID! axis: DrawingGuideAxis! position: Float! locked: Boolean! }`, `type MoveGuide { guideId: ID! position: Float! }`, `type SetGuideLocked { guideId: ID! locked: Boolean! }`, `type DeleteGuide { guideId: ID! }`, four union members.

Text grammars, `S/🚪️io/📝️text/📸️snapshot/`:
- `📖️.grammar.semio`: `assets opt-artboard` → `assets opt-artboard opt-guides`; add `opt-guides = ("guides" "=" "{" NL? guide-entry* "}" NL)?` and `guide-entry = text "=" "{" "axis=" ("x" / "y") SP "position=" number SP "locked=" bool "}"`
- `🅰️.g4`: `optAssets optArtboard` → `optAssets optArtboard optGuides`; `optGuides: ('guides' '=' '{' NL guideEntry* '}' NL)? ;` `guideEntry: IDENT '=' '{' 'axis=' ('x' | 'y') SP 'position=' number SP 'locked=' bool '}' ;`
- `🔤️.ebnf`: `opt assets, opt artboard` → `…, opt guides`; matching two rules.
`S/🚪️io/📝️text/🧬️mutations/`: `create-guide = "create-guide" SP id SP ("x" / "y") SP number SP bool`, `move-guide = "move-guide" SP id SP number`, `set-guide-locked = "set-guide-locked" SP id SP bool`, `delete-guide = "delete-guide" SP id`, added to the `mutation` alternatives of all three files.
The exact print form of the map comes from the DSL engine; confirm with the text round-trip test.
`S/🚪️io/📝️text/🔺️diff/🟦️.ts`: after the `row.artboard` line: `if(row.guides!=null)row.guides=decodedDrawingValue(row.guides);`

SQLite `S/🚪️io/🪶️sqlite/📸️snapshot/`:
- `🗄️.sql` after the `draw_asset_sample` table: `CREATE TABLE draw_guide(id INTEGER PRIMARY KEY, document INTEGER NOT NULL REFERENCES draw_document(id), ordinal INTEGER NOT NULL, key TEXT NOT NULL, axis TEXT NOT NULL CHECK(axis IN ('x','y')), position INTEGER NOT NULL REFERENCES draw_scalar(id), locked INTEGER NOT NULL CHECK(locked IN (0,1)));`
- `🦀️.rs`: `TABLES` `39` → `40`, insert `("draw_guide",7),` after `("draw_asset_sample",7),`. In `project` before `p.check_rows(s.layers.len())?;`:
```rust
 p.check_rows(s.guides.len())?;for(i,(key,v))in s.guides.iter().enumerate(){let position=scalar(&mut p,v.position)?;p.insert("draw_guide",&[Cell::Integer(1),Cell::Integer(ordinal(i)?),Cell::PagedText(key),Cell::Text(v.axis.as_str()),Cell::Integer(position),Cell::Integer(i64::from(v.locked))])?;}
```
  In `reconstruct` before `enum Task<'a>`:
```rust
 for row in r.list("draw_guide",1,1,2)?{let key=r.text(row,3)?;if s.guides.last_key_value().is_some_and(|(v,_)|v>=&key){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw guide keys must be strictly ordered"));}let axis=DrawingGuideAxis::parse(row.text(4)?).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e))?;let position=r.real(row,5)?;s.guides.insert(key,DrawingGuide{axis,position,locked:row.integer(6)?==1});}
```
- `🟦️.ts`: after the assets loop in `drawSnapshotToSqliteDatabase`:
```ts
 const guides=Object.entries(s.guides??{});p.checkRowsAdditional(guides.length);await artifactSqliteOrderKeyEntries(guides,options);
 for(let i=0;i<guides.length;i++){const[key,value]=guides[i]!;await put("guide",[1n,BigInt(i),key,member(value.axis,["x","y"]),await scalar(value.position),bool(value.locked)]);}
```
  in `names` insert `"guide",` after `"asset_sample",`, in `widths` insert `7,` at the same index; after the assets reconstruction loop:
```ts
 const guideRows=await list("guide",1n);if(guideRows.length){result.guides=Object.fromEntries(guideRows.map(row=>[string(row,3),{axis:member(string(row,4),["x","y"]) as "x"|"y",position:scalar(row,5),locked:boolean(row,6)}]));}
```
- `🧪️tests/🟦️.ts`: `toEqual({n:39})` → `toEqual({n:40})`; add one guide to its fixture snapshot.

Validation:
- `A/✅️validation/🦀️.rs` phase 1, before `if !self.done{self.walk.start(root);`: `if !self.done&&(root.guides.len()>crate::guide::DRAWING_GUIDE_LIMIT||root.guides.iter().any(|(id,guide)|!guide.valid()||id.is_empty()||id.len()>crate::guide::DRAWING_GUIDE_ID_BYTES)){self.refuse("drawing.document.guides")}`
- `A/✅️validation/🟦️.ts`: where `validate` and the cursor check `artboard`, add the same rule with `drawingGuideValid`, `drawingGuideIdValid`, code `drawing.document.guides`.
- `A/✅️validation/🔮️oracle.mjs`: after the artboard check: `if(d.guides!==undefined)check(d.guides,{type:'object',maxProperties:1024,additionalProperties:{type:'object',required:['axis','position','locked'],additionalProperties:false,properties:{axis:{enum:['x','y']},position:{type:'number',minimum:-10000000,maximum:10000000},locked:{type:'boolean'}}}});`
- `A/📢️fault-notices/🦀️.rs`: rows from the terms draft, plus `("drawing.document.guides", LocalizedLabel::native("The drawing holds a guide that is not valid.", "Die Zeichnung enthält eine ungültige Hilfslinie.")),`

## 6. Editor

`E/🎮️commands/🦀️.rs`: `#[path = "📏️guide/🦀️.rs"]\nmod guide;\npub use guide::{add_guide, clear_guides, lock_guide, move_guide, remove_guide};`
`E/🎮️commands/🔭️view-window/🦀️.rs`: after the `"setRulersVisible" =>` arm: `"setGuidesVisible" => config.guides_visible = pressed.unwrap_or(!config.guides_visible),` and `"setGuidesLocked" => config.guides_locked = pressed.unwrap_or(!config.guides_locked),`; after `view_command!(set_rulers_visible, …);`: `view_command!(set_guides_visible, SetGuidesVisible, "guides-visible", pressed: Option<bool>);` and `view_command!(set_guides_locked, SetGuidesLocked, "guides-locked", pressed: Option<bool>);`

`E/🦀️.rs`: extend the `view_window::{…}` import with `set_guides_visible, set_guides_locked`; import `{add_guide, clear_guides, lock_guide, move_guide, remove_guide}`; dispatch rows after `"fitArtboardToDrawing" …`:
```rust
        "addGuide" as "guide-add" => add_guide::AddGuide,
        "moveGuide" as "guide-move" => move_guide::MoveGuide,
        "removeGuide" as "guide-remove" => remove_guide::RemoveGuide,
        "lockGuide" as "guide-lock" => lock_guide::LockGuide,
        "clearGuides" as "guides-clear" => clear_guides::ClearGuides,
        "setGuidesVisible" as "guides-visible" => set_guides_visible::SetGuidesVisible,
        "setGuidesLocked" as "guides-locked" => set_guides_locked::SetGuidesLocked,
```
`E/🌉️args-bridge/🦀️.rs`: `"setGridSpacing" | "setArtboardSize" => {` → `"setGridSpacing" | "setArtboardSize" | "addGuide" | "moveGuide" => {`; add arm `"addGuide" if !entries.contains_key("axis") => { entries.insert("axis".into(), default_text("x")); }` before it only if a palette call without axis is possible (the manifest passes the axis).
`E/🧾️bounded-commands/🦀️.rs`:
- `DRAWING_BOUNDED_TOOL_IDS` after `"setRulersVisible",`: the seven ids
- contracts: five `lanes: &[…Artifact]` rows for the guide edits, two `WindowConfig` rows for the view switches
- the `match command` lists at both places naming `DrawingCommand::SetRulersVisible(_)`: add `DrawingCommand::SetGuidesVisible(_) | DrawingCommand::SetGuidesLocked(_)`; inside `let (pressed, value)`: two arms `(payload.pressed, None)`. The five edit commands fall through to the generic handler like `deleteLayer` — confirm while reading.
`E/🔏️proof-catalogs/🦀️.rs`: in the bounded `tools` list after `"setRulersVisible",` the seven ids.
`E/🛂️manifest/🦀️.rs` after `.action_interactive_job("fitArtboardToDrawing", …)`, one block per command (all `Migrated`):
```rust
            .command(semio_plugin::CommandDefinition::bounded_catalog("addGuide", LocalizedLabel::native("Add Vertical Guide", "Vertikale Hilfslinie hinzufügen"), "view", ActionKind::Mutation)
                .describe(LocalizedLabel::native("Adds a ruler guide in the middle of the artboard.", "Fügt eine Hilfslinie in der Mitte der Zeichenfläche hinzu."))
                .use_when(["add a guide", "place a ruler line"]))
            .action_interactive_job("addGuide", semio_plugin::InteractiveJobClassification::Migrated)
```
with `with_args` giving `axis` (`x`/`y`, one palette entry each with EN/DE labels, using the same helper the manifest uses for `editSelection` options); `clearGuides` ("Clear Guides" / "Alle Hilfslinien entfernen"), `setGuidesVisible` ("Show Guides" / "Hilfslinien anzeigen"), `setGuidesLocked` ("Lock All Guides" / "Alle Hilfslinien sperren") as commands; `moveGuide`, `removeGuide`, `lockGuide` via `drawing_internal_action(…, ActionKind::Mutation)`. Keybindings: `.keybinding("mod+;", "setGuidesVisible")`, `.keybinding("mod+alt+;", "setGuidesLocked")` (check the law tests for conflicts).
`E/🗣️terminology/🦀️.rs`: rows from `T/📏️guides-terms-draft.md`.

Config `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/`:
- `🦀️.rs`: add `guides_visible: bool` and `guides_locked: bool` directly after every `rulers_visible` occurrence (lines 17, 48 default `guides_visible: true, guides_locked: false`, 120 as `Option<bool>` with the skip attribute, 172 merge, 227, 234, 240, 260, 282 ×2, 327, 345, 354, 493), each copying the `rulers_visible` expression.
- `🧬️schema/🟦️.ts`: fields `guidesVisible`, `guidesLocked` in the interface, mutation type, `flags`, result and `apply…`; `keys.length !== 21` → `23`.
- `🧬️schema/{🔣️.json (required + properties), 🔗️.graphql, 🛰️.proto (new numbers)}`
- `🧪️tests/🧫️fixtures/🔬️window/🔣️.json` (beside all 5 `rulersVisible`), `🔬️window/{🦀️.rs,🟦️.ts}` expected values and key list.

Canvas `…/🖼️canvas/🦀️.rs`, after `if config.rulers_visible { meta.push(("rulers"…)); }`:
```rust
    if config.rulers_visible || config.guides_visible && !document.guides.is_empty() {
        let items = document.guides.iter().map(|(id, guide)| DslValue::object([("id".to_string(), DslValue::String(id.to_string())), ("axis".to_string(), DslValue::String(guide.axis.as_str().to_string())), ("position".to_string(), DslValue::float(guide.position)), ("locked".to_string(), DslValue::Bool(guide.locked))])).collect();
        meta.push(("rulerGuides".to_string(), DslValue::object([("visible".to_string(), DslValue::Bool(config.guides_visible)), ("locked".to_string(), DslValue::Bool(config.guides_locked)), ("fieldLabel".to_string(), DslValue::String(labels.guide_position.as_str().to_string())), ("items".to_string(), DslValue::Array(items))])));
    }
```
`…/☑️options/📏️guides/🦀️.rs`: two toggles after the rulers one: `setGuidesVisible` (`labels.show_guides`, `config.guides_visible`, icon `ruler`), `setGuidesLocked` (`labels.lock_guides`, `config.guides_locked`, icon `lock`).
`E/📌️panels/🔍️properties/🦀️.rs`: `#[path="📏️guides/🦀️.rs"]\npub mod guides_section;`; in `artboard_section`, between the arrange and find sections: end the chain with `?;`, call `guides_section::guides_section(builder, document, labels, windows)?` and continue with the find section and `.build()`.

Snapping `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🧲️snapping/🦀️.rs`:
- import `semio_s_artifact_draw_drawing_geometry::guides::{guide_snap_index, GuideLine}`
- `SnapGesture::new` gains `guides: bool` after `objects`; `let index` → `let mut index`, then:
```rust
        if let Some(document) = document.filter(|_| guides) {
            let lines: Vec<GuideLine> = document.guides.iter().map(|(_, guide)| GuideLine { axis: guide.axis.index(), position: guide.position, locked: guide.locked }).collect();
            index.append(&guide_snap_index(&lines, region));
        }
```
- `snap_gesture`: `let guides = self.window_config.guides_visible;`, pass it in both `SnapGesture::new` calls (check for test callers).
- `snap_pointer`: `!(self.window_config.snap_to_objects || grid.is_some())` → `!(self.window_config.snap_to_objects || grid.is_some() || self.window_config.guides_visible && self.base.as_ref().is_some_and(|base| !base.document.guides.is_empty()))`
- Check that `assemble` adds scene runs only when `self.objects`.

## 7. Canvas host (framework)

- `F/🖍️layer-paint/🟦️.ts`, after `readonly rulers?: boolean;`: `/** 📏️ On the meta layer: the guides the host draws and drags. */\n  readonly rulerGuides?: { readonly visible: boolean; readonly locked: boolean; readonly fieldLabel: string; readonly items: readonly CanvasGuideV1[] };` (import the type from `../📏️guides/✋️drag/🟦️.ts`).
- `F/🗂️layers-session/🟦️.ts`:
  - `private guideDrag: CanvasGuideDragV1 | null = null;` and `private guideScene(): CanvasGuideSceneV1` built from the meta record, `this.camera`, logical size, `this.readInsets?.()`.
  - `pointerDown`: after the pan branch, for `button === 0`: `this.guideDrag = canvasGuidePressV1({ x, y, alt: !!modifiers?.alt, shift: !!modifiers?.shift }, this.guideScene()); if (this.guideDrag) { this.invalidate(); return; }`
  - `pointerMove`: if `guideDrag`, `canvasGuideMoveV1`, repaint, return. `pointerUp`: `const command = canvasGuideReleaseV1(this.guideDrag)`, dispatch `this.onPointer?.(command.action, command.args)`, clear, return. `pointerCancel` and Escape: clear.
  - paint: after the grid, lines for every visible item and the dragged one (dashed, faint when `discard`), in screen pixels under the rulers; keep the dragged line until the next revision arrives.
  - `doubleClick`: first `canvasGuideEntryV1`; when it returns an entry, show a number input at the pointer (`aria-label` = `fieldLabel`), Enter → `canvasGuideEnterV1` → dispatch, Escape or blur closes. Needs a small overlay in `F/🟦️.tsx` beside the text overlay.
  - hover cursor `ew-resize`/`ns-resize` over a grabbable guide.
- `F/🎯️targets/🧊️wgpu/🦀️.rs`: `#[path = "../../📏️guides/✋️drag/🦀️.rs"]\npub mod guide_drag;` (its tests run there; the wgpu host has no rulers yet, so no wiring).
- `F/📏️guides/🟦️.ts` keeps `CANVAS_RULER_THICKNESS_PX`; no change.

## 8. Catalogs, tests, fixtures

- `M/🔮️oracles/🔣️.json`: four names in the `kinds`, four `vectors` (`scenarios` `adds-a-guide`/`➕️adds`, `moves-a-guide`/`↔️moves`, `locks-a-guide`/`🔐️locks`, `removes-a-guide`/`🗑️removes`), four `mutationManifests[0].mutations` entries copied from `rename-layer` with `productionDispatch` `{operation: kind, bridgeVersion: 1, variant}`.
- move `T/📏️guides-staged/*` to `M/🧪️tests/🧫️fixtures/🧬️mutations/` (20 files).
- `M/🧪️tests/🪪️mutate-drawing-1-metadata/{🦀️.rs (KINDS, fixture_text arms),🥒️.feature (both Examples)}` and the same two files of `S/🧪️tests/🪪️mutate-drawing-1-any-metadata/`.
- `S/🔮️oracles/🔣️.json`: four kinds in `drawing-1-any-metadata`.
- `D/🏅️standards/🔖️1/🪆️subsets/🔣️.json`: metadata note gains `ruler guides`.
- `E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`: seven `DrawingCommand` samples.
- `✏️s/🔌️plugins/🖍️draw/🧪️tests/🧫️fixtures/🧪️publication-authority/🔣️.json`: five `artifact`-lane, two `window-config` entries (copy the neighbouring lane spelling).
- Generated, do not hand edit: schema catalog and `🗂️schema-document-index/…/🖍️draw.json`; regenerate through `repo` if a gate asks.

## 9. Grep before reporting

`DrawingSnapshot {`, `DrawingArtifact {`, `DrawingDiff {`, `DrawingCanvasWindowConfig {` without `..` (all crates, tests included); `match` over `DrawingMutation` without `_` (`DrawingMutation::ReplaceTextPath`); `SnapGesture::new`.

Tests to hand to main: the guide-events Rust and TS tests, `📏️guide` command test, `🔬️kinds-catalog` (both), SQLite snapshot TS, text and binary snapshot tests, both mutate-metadata cases, window config tests, framework guide drag tests (TS and Rust).

## Limits

- Positions are plain document units; the document has no unit setting.
- A locked or hidden guide has no canvas handle; keyboard and screen-reader access is the inspector's "Ruler Guides" rows (shown with nothing selected) and the palette.
- Guides are never exported or copied: exporters read only layers, assets and artboard — recheck `📤️export` and clipboard while applying.
- The wgpu host draws neither rulers nor guides.
