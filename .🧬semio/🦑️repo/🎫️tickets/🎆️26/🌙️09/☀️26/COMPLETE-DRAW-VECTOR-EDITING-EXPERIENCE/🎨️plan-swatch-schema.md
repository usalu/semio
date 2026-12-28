# 🎨️ Plan: swatch schema, batches 3 and 4

`D`, `S` as in the session brief; `M` = `D/🏅️standards/🔖️1/🪆️subsets/🏷️metadata`; `H` = `D/🔨️modules/🏠️host/🧰️owned`. Design: `🎨️colour-persistence-design.md`. Pattern and anchor lists: `📏️guides-plan.md` (a new collection) and `🧵️plan-width-profile.md` (a new paint field).

## Failures, unverified, open decisions

- **Nothing applied, compiled or run.** The one new module, `S/🧬️schema/🎨️fill/📚️swatch-groups/🧾️events` (Rust, TS, fixture, tests), passed its 5 TS tests under Node with a `bun:test` stand-in; its Rust was never compiled.
- **Every anchor in the snapshot, diff, mutation list, host and SQLite types must be re-read after batch 2.** Batches 1 and 2 change exactly those places. Edits below are therefore stated relative to the `guides` field that batch 2 adds.
- The host code (§B3.6, §B4.7) follows `SetArtboard` and `apply_selection_transform` as read; it is uncompiled, and its grant accounting is the weakest part. Not given as final text: the text grammars (the printed form comes from the DSL engine), and the SQLite TypeScript reader for the new tables. Each needs a compile and a round trip.
- Decision: the diff replaces the **whole library** (`swatchGroups`), not single entries. It is at most 64 groups and 1024 swatches, the inverse is the base value, and no order maps are needed. Events stay small.
- Decision: events live in the `🏷️metadata` subset, beside guides and artboard.
- Every swatch inverse is **one** event (undo of `delete-swatches` is one `create-swatches` with placed swatches), so the order in which a store replays inverse steps cannot matter; see §B3.7.
- `DrawingPlacedSwatch` is a record in the model beside `DrawingSwatch`, same derives: `{group_id: PagedUtf8, index: u64, #[dsl(block)] swatch: DrawingSwatch}`.
- `DrawingSwatch` colour is stored as given (floats); names 1–256 bytes, ids 1–64 characters, as the module checks.
- Digest tags: swatch links take **270, 271, 272** (solid, stop, stroke). 260 and 261 are in use; 256–259 belong to the width profile. Re-check before editing.
- Batch 4 makes `StrokeStyle`, `GradientStop` and `FillStyle::Solid` edits touch the same lines as the width profile. Apply `🧵️plan-width-profile.md` first, then §B4.

# Batch 3: `swatchGroups`

## B3.0 Before editing
Encode the recorded-bytes drawings (`S/🚪️io/🧪️tests/📼️recorded-bytes`) with the tree as it is after batch 2. They must not change: the new field is last and absent when empty.

## B3.1 Model

Mount the module: in `S/🧬️schema/🎨️fill/📚️swatch-groups/🦀️.rs` before `#[cfg(test)]` add `#[path = "🧾️events/🦀️.rs"]\npub mod events;` (the file then has to be mounted from `🎨️fill/🦀️.rs`: `#[path="📚️swatch-groups/🦀️.rs"]\npub mod swatch_groups;` after `pub mod swatches;`).

`S/🧬️schema/🦀️.rs`, after the `GradientStop` struct:

````rust
/// 🎨️ A named colour of the document; only a global one can be linked by a paint.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingSwatch {
    pub id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub name: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub color: [f64; 4],
    pub global: bool,
}

/// 📚️ One named group of swatches, in authored order.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingSwatchGroup {
    pub id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub name: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    #[dsl(table)]
    pub swatches: semio_framework_value_persistent::list::PagedList<DrawingSwatch, {usize::MAX}>,
}

/// 📚️ The persisted groups.
pub type DrawingSwatchGroups = semio_framework_value_persistent::list::PagedList<DrawingSwatchGroup, {usize::MAX}>;

/// 🔁️ The groups as the pure swatch operations read them.
pub fn swatch_library(groups: &DrawingSwatchGroups) -> Vec<fill::swatch_groups::SwatchGroup> {
    groups.iter().map(|group| fill::swatch_groups::SwatchGroup { id: group.id.to_string_owner(), name: group.name.to_string_owner(), swatches: group.swatches.iter().map(|swatch| fill::swatch_groups::Swatch { id: swatch.id.to_string_owner(), name: swatch.name.to_string_owner(), color: swatch.color, global: swatch.global }).collect() }).collect()
}

/// 🔁️ The persisted form of an edited library.
pub fn swatch_record(groups: &[fill::swatch_groups::SwatchGroup]) -> DrawingSwatchGroups {
    groups.iter().map(|group| DrawingSwatchGroup { id: group.id.clone().into(), name: group.name.clone().into(), swatches: group.swatches.iter().map(|swatch| DrawingSwatch { id: swatch.id.clone().into(), name: swatch.name.clone().into(), color: swatch.color, global: swatch.global }).collect() }).collect()
}
````

`DrawingArtifact`, `DrawingSnapshot` (`S/🧬️schema/📸️snapshot/🦀️.rs`): wherever batch 2 wrote `guides`, add the line after it:

````rust
    #[state(artifact)]
    #[value(default, skip_serializing_if = "semio_framework_value_persistent::list::PagedList::is_empty")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "semio_framework_value_persistent::list::PagedList::is_empty"))]
    pub swatch_groups: DrawingSwatchGroups,
````
and `swatch_groups: Default::default()` / `self.swatch_groups.clone()` / `snapshot.swatch_groups` in `default_drawing_document`, `Default`, `to_snapshot`, `from_snapshot`, `replace_document`, `retire_decoded_drawing_snapshot` (+ `swatch_groups.retire_decoded();`), both literals of `📸️snapshot/🌱️minimal`, and every literal without `..` listed in guides plan §1.

TS: `S/🧬️schema/🟦️.ts` and `📸️snapshot/🟦️.ts`: `swatchGroups?: DrawingSwatchGroup[]`, `export interface DrawingSwatch {id:string;name:string;color:DrawingColor;global:boolean}`, `export interface DrawingSwatchGroup {id:string;name:string;swatches:DrawingSwatch[]}`, parser with `ownedArray`/`ownedRecord`/`ownedText`/`ownedColor`, `global` checked as boolean.

## B3.2 Validation and notices

`S/🧬️schema/✅️validation/🦀️.rs`, beside the guides rule of batch 2:

````rust
if !self.done && !swatches_valid(&root.swatch_groups) { self.refuse("drawing.document.swatches") }
````
````rust
/// ✅️ At most 64 groups and 1024 swatches, ids unique and short, names and colours in range.
fn swatches_valid(groups: &crate::DrawingSwatchGroups) -> bool {
    use crate::fill::swatch_groups::{SWATCH_CAPACITY, SWATCH_GROUP_CAPACITY, SWATCH_ID_LIMIT, SWATCH_NAME_BYTES};
    if groups.len() > SWATCH_GROUP_CAPACITY || groups.iter().map(|group| group.swatches.len()).sum::<usize>() > SWATCH_CAPACITY { return false }
    let id = |value: &str| !value.is_empty() && value.chars().count() <= SWATCH_ID_LIMIT && !value.chars().any(|c| c.is_whitespace() || c.is_control());
    let name = |value: &str| !value.trim().is_empty() && value.len() <= SWATCH_NAME_BYTES && !value.chars().any(char::is_control);
    let (mut group_ids, mut ids) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    groups.iter().all(|group| id(&group.id.to_string_owner()) && group_ids.insert(group.id.to_string_owner()) && name(&group.name.to_string_owner())
        && group.swatches.iter().all(|swatch| id(&swatch.id.to_string_owner()) && ids.insert(swatch.id.to_string_owner()) && name(&swatch.name.to_string_owner()) && swatch.color.iter().all(|c| c.is_finite() && (0.0..=1.0).contains(c))))
}
````
`✅️validation/🟦️.ts`: the same rule, code `drawing.document.swatches`. `🔮️oracle.mjs`: after the guides check, `if(d.swatchGroups!==undefined)check(d.swatchGroups,{type:'array',maxItems:64,items:{type:'object',required:['id','name','swatches'],properties:{swatches:{type:'array',maxItems:1024,items:{type:'object',required:['id','name','color','global'],properties:{color:{type:'array',minItems:4,maxItems:4,items:{type:'number',minimum:0,maximum:1}},global:{type:'boolean'}}}}}}});` plus a uniqueness check of ids. `✅️validation/🧪️.json`: one valid case, one with a repeated swatch id.

`S/🧬️schema/📢️fault-notices/🦀️.rs` rows:
- `drawing.document.swatches`: "The drawing holds a swatch that is not valid." / "Die Zeichnung enthält ein ungültiges Farbfeld."
- `drawing.swatch.duplicate-id`: "That swatch already exists." / "Dieses Farbfeld gibt es bereits."
- `drawing.swatch.unknown`: "That swatch or group no longer exists." / "Dieses Farbfeld oder diese Gruppe gibt es nicht mehr."
- `drawing.swatch.name`: "Give it a name of up to 256 characters." / "Gib einen Namen mit höchstens 256 Zeichen an."
- `drawing.swatch.full`: "The library is full: 64 groups, 1024 swatches." / "Die Bibliothek ist voll: 64 Gruppen, 1024 Farbfelder."

## B3.3 Schemas

- `S/🧬️schema/🔣️.json`: property `swatchGroups` after `guides`: `{"type":"array","maxItems":64,"items":{"$ref":"#/$defs/DrawingSwatchGroup"},"x-semio-state":"artifact"}`; `$defs.DrawingSwatch` `{type:object, additionalProperties:false, required:[id,name,color,global], properties:{id:{type:string,minLength:1,maxLength:64},name:{type:string,minLength:1,maxLength:256},color:{type:array,minItems:4,maxItems:4,items:{type:number,minimum:0,maximum:1}},global:{type:boolean}}}`; `$defs.DrawingSwatchGroup` `{required:[id,name,swatches], swatches:{type:array,maxItems:1024,items:DrawingSwatch}}`. Add `x-semio-ui` en/de labels per property if the schema laws ask (Swatches/Farbfelder, Name/Name, Colour/Farbe, Global/Global). Same `$ref` property in `📸️snapshot/🔣️.json`; nullable in `🔺️diff/🔣️.json`.
- `🔗️.graphql`: `swatchGroups: [DrawingSwatchGroup!]! @state(class: ARTIFACT)`, `type DrawingSwatch { id: ID! name: String! color: [Float!]! global: Boolean! }`, `type DrawingSwatchGroup { id: ID! name: String! swatches: [DrawingSwatch!]! }`; snapshot and diff graphql import them.
- `🛰️.proto`: `message DrawingSwatch { string id = 1; string name = 2; repeated double color = 3; bool global = 4; }`, `message DrawingSwatchGroup { string id = 1; string name = 2; repeated DrawingSwatch swatches = 3; }`, `repeated DrawingSwatchGroup swatch_groups = <next after guides>;`; diff: `message DrawingSwatchLibrary { repeated DrawingSwatchGroup groups = 1; }`, `optional DrawingSwatchLibrary swatch_groups = <next>;`.

## B3.4 Diff (`S/🧬️schema/🔺️diff`)

`🦀️.rs`, after the `guides` delta field: `pub swatch_groups: Option<DrawingSwatchLibrary>` with the same attributes as `guides`, and

````rust
/// 📚️ The whole library after a swatch event.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase", default))]
pub struct DrawingSwatchLibrary {
    pub groups: semio_framework_value_persistent::list::PagedList<DrawingSwatchGroup, {usize::MAX}>,
}

pub fn diff_swatches(groups: DrawingSwatchGroups) -> DrawingDiff {
    DrawingDiff { swatch_groups: Some(DrawingSwatchLibrary { groups }), ..Default::default() }
}
````
`🩹️apply-delta/🦀️.rs`: `absorb` `if other.swatch_groups.is_some() { self.swatch_groups = other.swatch_groups; }`; `apply` `if let Some(library) = &self.swatch_groups { next.swatch_groups = library.groups.clone(); }`; `is_empty` `&& self.swatch_groups.is_none()`; `inverse` `swatch_groups: self.swatch_groups.as_ref().map(|_| DrawingSwatchLibrary { groups: base.swatch_groups.clone() }),`. `🧳️retained` and `✋️transforms`: add the field beside every `guides` mention. `🔺️diff/🟦️.ts`: `swatchGroups?: {groups: DrawingSwatchGroup[]}` and its parser row; `S/🚪️io/📝️text/🔺️diff/🟦️.ts` after the guides line.

## B3.5 Mutations (`M/🧬️schema/🧬️mutations/…`)

Each folder has the files of `🖼️set-artboard` (`🔣️.json`, `🧬️schema/🔣️.json`, `🦠️mutation/{🦀️.rs,🟦️.ts}`, `🔺️diff/{🦀️.rs,🟦️.ts}`, `↩️inverse/{🦀️.rs,🟦️.ts}`). Mount in `M/🦀️.rs` like the guide modules; variants, kind names and imports in `S/🧬️schema/🧬️mutations/🦀️.rs` like guides plan §3; digest variants after the guide variants.

| Folder / kind | Fields | `SwatchEvent` | Inverse |
| --- | --- | --- | --- |
| `➕️create-swatch-group` | `group: DrawingSwatchGroup, index: u64` | `CreateGroup` | `delete-swatch-group` |
| `🗑️delete-swatch-group` | `group_id` | `DeleteGroup` | `create-swatch-group` |
| `✏️rename-swatch-group` | `group_id, name` | `RenameGroup` | same kind, old name |
| `➕️create-swatches` | `swatches: PagedList<DrawingPlacedSwatch{group_id, index: u64, swatch}>` (batch 4: `links`), inserted in the given order | `CreateSwatches` | `delete-swatches` |
| `🗑️delete-swatches` | `swatch_ids: PagedList<PagedUtf8>` | `DeleteSwatches` | one `create-swatches` with every swatch, ascending index per group |
| `↔️move-swatch` | `swatch_id, group_id, index: u64` | `MoveSwatch` | same kind, old place |
| `✏️rename-swatch` | `swatch_id, name` | `RenameSwatch` | same kind |
| `🎨️recolor-swatch` | `swatch_id, color: [f64;4]` | `RecolourSwatch` | same kind |

One shared helper in the metadata crate (`M/🧬️schema/🧬️mutations/📚️swatch-event/🔺️diff/🦀️.rs`):

````rust
//! 🔺️ Every swatch event is its pure rule applied to the base library.
use semio_s_artifact_draw_drawing_diff::{diff_swatches, DrawingDiff};
use semio_s_artifact_draw_drawing_model::fill::swatch_groups::{events::{apply_swatch_event, SwatchEvent}, SwatchRefusal};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{swatch_library, swatch_record};

pub fn diff(event: &SwatchEvent, base: &DrawingSnapshot, target: String) -> protocol::MutationOutcome<DrawingDiff> {
    match apply_swatch_event(&swatch_library(&base.swatch_groups), event) {
        Ok(Some(groups)) => protocol::MutationOutcome::new(diff_swatches(swatch_record(&groups))),
        Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", "The swatch library is unchanged."),
        Err(refusal) => protocol::MutationOutcome::error(match refusal { SwatchRefusal::DuplicateId => "mutation.duplicate-id", SwatchRefusal::UnknownGroup | SwatchRefusal::UnknownSwatch => "mutation.target-missing", _ => "mutation.invariant" }, "The swatch event does not fit the library.", [target]),
    }
}
````
Template (`rename-swatch-group`; the others differ in fields, event and inverse):

````rust
//! ✏️ A swatch group takes a new name.
use semio_s_artifact_draw_drawing_diff::DrawingDiff;
use semio_s_artifact_draw_drawing_model::fill::swatch_groups::events::SwatchEvent;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
type Text = semio_framework_value::paged::PagedUtf8<{usize::MAX}>;
#[derive(Clone,Debug,PartialEq,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_dsl_record_derive::DslOwnedReceiving,dsl::MutationLeaf,semio_framework_value::CanonicalJsonTree,semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract=::protocol)]
#[cfg_attr(any(test,feature="testkit"),derive(serde::Serialize,serde::Deserialize))]
#[value(rename_all="camelCase")]
#[cfg_attr(any(test,feature="testkit"),serde(rename_all="camelCase"))]
#[dsl(keyword="rename-swatch-group")]
pub struct RenameSwatchGroup { pub group_id: Text, pub name: Text }
pub fn rename_swatch_group<Op:From<RenameSwatchGroup>>(group_id: String, name: String) -> Op { RenameSwatchGroup { group_id: group_id.into(), name: name.into() }.into() }
impl RenameSwatchGroup {
    pub fn event(&self) -> SwatchEvent { SwatchEvent::RenameGroup { id: self.group_id.to_string_owner(), name: self.name.to_string_owner() } }
}
impl<Op> protocol::MutationKind<DrawingSnapshot,Op> for RenameSwatchGroup where Op: protocol::Mutation<DrawingSnapshot,Diff=DrawingDiff>+From<RenameSwatchGroup> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "rename", entity: "swatch-group", kind: "rename-swatch-group", record: "RenamedSwatchGroup" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Rename swatch group", "Farbfeldgruppe umbenennen") }
    fn target(&self) -> Vec<String> { vec![self.group_id.to_string_owner()] }
}
impl<Op> protocol::ColdMutationKind<DrawingSnapshot,Op> for RenameSwatchGroup where Op: protocol::ColdMutation<DrawingSnapshot,ReferenceDiff=DrawingDiff>+From<RenameSwatchGroup> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> { crate::swatch_event::diff::diff(&self.event(), base, self.group_id.to_string_owner()) }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.swatch_groups.iter().find(|group| group.id == self.group_id && group.name != self.name).map(|group| rename_swatch_group(self.group_id.to_string_owner(), group.name.to_string_owner())).into_iter().collect())
    }
}
````
Labels EN/DE: Add swatch group/Farbfeldgruppe hinzufügen, Delete swatch group/Farbfeldgruppe löschen, Rename swatch group/Farbfeldgruppe umbenennen, Add swatches/Farbfelder hinzufügen, Delete swatches/Farbfelder löschen, Move swatch/Farbfeld verschieben, Rename swatch/Farbfeld umbenennen, Recolour swatch/Farbfeld umfärben.

Batch 3 refuses `global: true` in `create-swatches` and `create-swatch-group` (validator of the event: `mutation.invariant`); batch 4 removes that check.

Mutation JSON schema, TS, graphql, grammar rows: as guides plan §5, with `$id …/draw/drawing/1/metadata/mutation/<kind>/schema.json`, `mutation` const in camelCase, `binaryTag` the next free numbers after the guide events.

## B3.6 Host (`H`), SQLite, clipboard

Lines marked **[after batch 1/2]** depend on those batches and must be re-read.

**Retirement**, `H/♻️retirement/🦀️.rs` (derived, so variants only), inside `pub enum DrawingRetirementOwner {` add `SwatchGroups(semio_s_artifact_draw_drawing_model::DrawingSwatchGroups),`; batch 4 adds `Fills(PagedList<FillStyle>),`, `Strokes(PagedList<StrokeStyle>),` and `Repainted(crate::DrawingRepainted),`. The law fixture behind `law["variants"]` (`🧬️snapshot-laws`) gets one row per variant, in the same order.

**Events**, `H/🧩️mutation-candidate/🦀️.rs`, beside `apply_selection_transform` (same pattern: the leaf's own diff, then move the result in):

````rust
    /// 📚️ Applies one swatch event through its own diff and retires the replaced library. An event that changes nothing leaves the candidate as it is.
    pub(super) fn apply_swatch_mutation(&mut self, source: &mut DrawingSnapshot, mutation: &DrawingMutation) -> Result<(), &'static str> {
        let outcome = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, source);
        if !outcome.is_applicable(protocol::MergePolicy::default()) {
            return Err("drawing-store.swatch-event-rejected");
        }
        if let Some(library) = outcome.diff().swatch_groups.as_ref() {
            let old = std::mem::replace(&mut source.swatch_groups, library.groups.clone());
            *self.retire_pending = Some(DrawingRetirementOwner::SwatchGroups(old));
        }
        Ok(())
    }
````
**The one bounded turn**, `H/🪜️candidate-step/🦀️.rs`, directly before `if let DrawingMutation::SetArtboard(value)=mutation{` and modelled on it:

````rust
        if matches!(mutation, DrawingMutation::CreateSwatchGroup(_) | DrawingMutation::DeleteSwatchGroup(_) | DrawingMutation::RenameSwatchGroup(_) | DrawingMutation::CreateSwatches(_) | DrawingMutation::DeleteSwatches(_) | DrawingMutation::MoveSwatch(_) | DrawingMutation::RenameSwatch(_) | DrawingMutation::RecolorSwatch(_)) && self.phase == DrawingMutationCandidatePhase::PreflightSource {
            let copy = drawing_swatch_copy_bytes(&access.read().swatch_groups) + 2 * size_of::<DrawingMutationOverlayPatch>() + size_of::<DrawingMutationCandidatePhase>();
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy {
                return Ok(false);
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }).map_err(|_| "drawing-store.swatch-original-receipt")?;
            cx.consume_fuel(copy.max(1) as u64);
            let source = access.write()?;
            self.apply_swatch_mutation(source, mutation)?;
            let mut overlay = DrawingMutationOverlayPatch::bind(source);
            overlay.commit(source)?;
            self.overlay = Some(overlay);
            self.phase = DrawingMutationCandidatePhase::Complete;
            return Ok(false);
        }
````
and in the same file, outside the `impl`:

````rust
/// 🧮️ The bytes one rewrite of the library copies; at most about 400 KiB at the library limits.
fn drawing_swatch_copy_bytes(groups: &semio_s_artifact_draw_drawing_model::DrawingSwatchGroups) -> usize {
    groups.iter().map(|group| group.id.len() + group.name.len() + group.swatches.iter().map(|swatch| swatch.id.len() + swatch.name.len() + 4 * size_of::<f64>() + 1).sum::<usize>()).sum()
}
````
The trailing `match` of `step_apply` gets `DrawingMutation::CreateSwatchGroup(_) | … => unreachable!("swatch events commit before scalar mutation")`.

Not verified: that a grant of up to 400 KiB is ever offered (a smaller maximum would stall the turn; then the library rewrite needs a paged clone authority like the fill clone), and whether the digest preflight may be skipped as `SetArtboard` skips it.

- Mutation digest and footprint: as guides plan §4, one variant number per event after the guide events **[after batch 1/2]**; footprint counts groups, swatches and their texts.
- SQLite `🗄️.sql`, after `draw_guide` **[after batch 1/2]**:
````sql
CREATE TABLE draw_swatch_group(id INTEGER PRIMARY KEY, document INTEGER NOT NULL REFERENCES draw_document(id), ordinal INTEGER NOT NULL, key TEXT NOT NULL, name TEXT NOT NULL);
CREATE TABLE draw_swatch(id INTEGER PRIMARY KEY, swatch_group INTEGER NOT NULL REFERENCES draw_swatch_group(id), ordinal INTEGER NOT NULL, key TEXT NOT NULL, name TEXT NOT NULL, r INTEGER NOT NULL REFERENCES draw_scalar(id), g INTEGER NOT NULL REFERENCES draw_scalar(id), b INTEGER NOT NULL REFERENCES draw_scalar(id), a INTEGER NOT NULL REFERENCES draw_scalar(id), global INTEGER NOT NULL CHECK(global IN (0,1)));
````
`🦀️.rs`: `TABLES` count +2 with `("draw_swatch_group",5),("draw_swatch",10)` after `("draw_guide",7)` **[after batch 1/2]**; write and read like the guide rows. `🟦️.ts`: `names`/`widths` at the same index, writer and reader loops; `🧪️tests/🟦️.ts` table count.
- Clipboard: the library is not copied. Nothing changes in batch 3.
- Exports and importers ignore the library (check no exhaustive destructure of the snapshot in `📤️export`).

## B3.7 Tests

`🧾️events` TS and Rust tests; per mutation folder a `🧪️tests` case set as guides (`M/🧪️tests/🧫️fixtures/🧬️mutations`), oracle rows in `M/🔮️oracles/🔣️.json`, the two mutate-metadata tests, command-laws samples, text/binary/SQLite snapshot round trips with one group of two swatches, and `assert_mutation_inverse_law` for every swatch mutation.

**Two events in one edit.** What was read:

- `📡️spr/🧮️fold/🦀️.rs` 32–44: `let mut current = base.clone();` … `let diff = op.diff(&current).into_parts().0;` … `current = next` … `folded.absorb(diff);`
- `🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs` 428 `let mut back = forwards[op_index].inverse(&*snapshot)…`, 473 `fold_operation_into::<P, Mutation>(&mut *snapshot, …)`
- `🏪️store/🔁️replay/🧮️effective-operations-and-folds/🦀️.rs` 270 `let outcome = operation.diff(state)…`

Each diff of an edit is built on the state the earlier one left, so a whole-library diff already holds the earlier changes and `absorb` taking the later one is right. It would lose changes only for diffs built against the same base. The pure rule is tested with `edits` in the `🧾️events` fixture (passed, TypeScript). The diff level, `S/🧬️schema/🧬️mutations/🧪️tests/🔬️swatch-events/🦀️.rs`:

````rust
//! 🧪️ Two swatch events of one edit keep both changes through diff and absorb.
use super::*;
use protocol::{ColdMutation, ColdMutationDiff};

#[test]
fn two_swatch_events_of_one_edit_keep_both_changes() {
    let swatch = |id: &str| semio_s_artifact_draw_drawing_model::DrawingSwatch { id: id.into(), name: id.into(), color: [0.0, 0.0, 0.0, 1.0], global: false };
    let group = semio_s_artifact_draw_drawing_model::DrawingSwatchGroup { id: "a".into(), name: "A".into(), swatches: [swatch("red")].into_iter().collect() };
    let base = DrawingSnapshot { swatch_groups: [group].into_iter().collect(), ..Default::default() };
    let edit: Vec<DrawingMutation> = vec![create_swatches(vec![placed("a", 0, swatch("x"))]), create_swatches(vec![placed("a", 1, swatch("y"))])];
    let (mut current, mut folded) = (base.clone(), DrawingDiff::default());
    for mutation in &edit {
        let diff = <DrawingMutation as ColdMutation<DrawingSnapshot>>::diff(mutation, &current).into_parts().0;
        current = protocol::apply_diff_cold(&diff, &current).unwrap();
        folded.absorb(diff);
    }
    let after = protocol::apply_diff_cold(&folded, &base).unwrap();
    assert_eq!(after.swatch_groups.get(0).unwrap().swatches.iter().map(|entry| entry.id.to_string_owner()).collect::<Vec<_>>(), ["x", "y", "red"]);
    assert_eq!(after, current);
}
````
(`create_swatches` and `placed` are the constructors of the mutation folder.)

**Inverse order.** `assert_mutation_inverse_law` applies `inverse()` **reversed** (`⚖️protocol-laws/🧮️operation-and-mutation-laws/🦀️.rs` 69 `backward.reverse();`; `🧮️fold/🦀️.rs` 51 says the store reverses the whole vector), while the store also reverses each operation's part (line 429 above). Which order the live store ends up applying for one mutation with several inverse steps was not resolved. The design therefore never has more than one: undoing `delete-swatches` is **one** `create-swatches` that carries every swatch with its group and position.

# Batch 4: `swatch?` on paint (with `widthProfile?`)

## B4.1 Model, `S/🧬️schema/🦀️.rs` — append only

Find:
````
pub struct GradientStop {
    pub offset: f64,
    pub color: [f64; 4],
}
````
Replace with:
````
pub struct GradientStop {
    pub offset: f64,
    pub color: [f64; 4],
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub swatch: Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>,
}
````
Find:
````
    Solid {
        color: [f64; 4],
    },
````
Replace with:
````
    Solid {
        color: [f64; 4],
        #[value(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
        swatch: Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>,
    },
````
`StrokeStyle`: in the replacement text of `🧵️plan-width-profile.md` §1, put the same two attributes and `pub swatch: Option<…>,` **between** `paint` and `width_profile`. `StrokeStyle::solid` gains `swatch: None`. **`decorated()` must gain `|| self.width_profile.is_some()` in this batch** (`🧵️plan-width-profile.md`): without it a stroke with a profile reaches the canvas and every exporter as a plain stroke. `swatch` itself does not affect it. First re-run the field-after-paint proof (`S/🚪️io/🧪️tests/🧱️field-after-paint`) with a gradient stroke that has both fields.

## B4.2 Construction and match sites

Rule: a literal takes `swatch: None`; a pattern takes `..`; a copy of a paint keeps the source's `swatch`; a **new colour** drops it. Rust files that contain `Solid {`, `GradientStop {` or `StrokeStyle {` (counted 2026-12-22):

- `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs` (2)
- `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🔤️text-edit/🦀️.rs` (2)
- `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🦀️.rs` (2)
- `S/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🧪️tests/✍️draft/🦀️.rs` (1)
- `S/✏️editor/🎮️commands/➕️add-layer/🧪️tests/🔬️unit/🦀️.rs` (1)
- `S/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs` (1)
- `S/✏️editor/📋️clipboard/🛫️encode/🦀️.rs` (1)
- `S/✏️editor/📌️panels/🔍️properties/🦀️.rs` (3)
- `S/✏️editor/🕹️interaction/🧪️tests/⏱️latency-bench/🦀️.rs` (1)
- `S/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs` (8)
- `S/✏️editor/🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs` (3)
- `S/✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs` (3)
- `S/✏️editor/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs` (1)
- `S/✏️editor/🧪️tests/🔬️unit-2/🔷️node-laws/🦀️.rs` (1)
- `S/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs` (5)
- `S/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs` (5)
- `S/🚪️io/📤️export/📦️owned/🦀️.rs` (1)
- `S/🚪️io/📤️export/🦀️.rs` (1)
- `S/🚪️io/📤️export/🧵️serializers/🎟️work/📐️scope-geometry/🦀️.rs` (1)
- `S/🚪️io/📤️export/🧵️serializers/🎟️work/📐️scope-geometry/🧪️tests/🔬️unit/🦀️.rs` (1)
- `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🦀️.rs` (2)
- `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs` (2)
- `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/🧵️write/🦀️.rs` (1)
- `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs` (12)
- `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/📥️insert/🦀️.rs` (1)
- `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🦀️.rs` (5)
- `S/🚪️io/🧪️tests/🔬️unit/🦀️.rs` (4)
- `S/🚪️io/🧪️tests/🧱️field-after-paint/🦀️.rs` (2)
- `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` (5)
- `S/🧬️schema/✅️validation/🦀️.rs` (2)
- `S/🧬️schema/🎨️fill/🎨️sampling/🦀️.rs` (3)
- `S/🧬️schema/🎨️fill/🎨️sampling/🧪️tests/🔬️unit/🦀️.rs` (4)
- `S/🧬️schema/🎨️fill/🖌️stroke-paint/🦀️.rs` (2)
- `S/🧬️schema/🎨️fill/🖍️swatches/🦀️.rs` (1)
- `S/🧬️schema/🎨️fill/🦀️.rs` (6)
- `S/🧬️schema/🎬️scene/🎀️decoration/🦀️.rs` (1)
- `S/🧬️schema/🎬️scene/👁️view/🧪️tests/🔬️unit/🦀️.rs` (1)
- `S/🧬️schema/🎬️scene/📋️prepare/🦀️.rs` (6)
- `S/🧬️schema/🎬️scene/📷️raster/🧪️tests/🔬️unit/🦀️.rs` (4)
- `S/🧬️schema/🎬️scene/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs` (1)
- `S/🧬️schema/🏭️layer-factories/🦀️.rs` (1)
- `S/🧬️schema/🦀️.rs` (4)
- `S/🧬️schema/🧬️mutations/🦀️.rs` (3)
- `S/🧬️schema/🧮️geometry/📷️raster/🦀️.rs` (1)
- `S/🧬️schema/🧮️geometry/📷️raster/🧪️tests/🔬️unit/🦀️.rs` (1)
- `S/🧬️schema/🧵️vector/🦀️.rs` (5)
- `D/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧬️schema/🧬️mutations/🎨️replace-layer-fill/🧪️tests/🌈️solid/🦀️.rs` (1)
- `H/🏟️arena/🧬️snapshot-clone/🦀️.rs` (1)
- `H/🔏️digest/🧮️semantic-digest/🦀️.rs` (2)
- `H/🧩️mutation-candidate/🦀️.rs` (1)
- `H/🧪️tests/🔬️retained-mutation-authority/🔏️digest-laws/🦀️.rs` (11)
- `H/🧪️tests/🔬️retained-mutation-authority/🧩️candidate-laws/🦀️.rs` (3)
- `H/🧪️tests/🔬️retained-mutation-authority/🧬️snapshot-laws/🦀️.rs` (2)
- `H/🧪️tests/🔬️retained-mutation-authority/🧰️kit/🦀️.rs` (2)

Plus the flow and layout plugins: `🌊️flow/🧩️extensions/🖍️draw/{🎨️style,🔷️shapes,🧪️tests/🔬️unit}`, `📏️layout/…/{✏️editor/⚙️engine/🎬️scene/🧵️drawing,🚪️io/🔀️interchange/{📐️step/🖍️background,🪆️drawing}}`. Semantic sites that must decide, not just compile:

- `🎨️fill/🦀️.rs` `edit_fill`: `Color` sets `swatch=None` on the edited solid or stop; `Alpha` sets `None` too (the colour no longer equals the swatch); `Type` to solid carries the source's link; default stops carry it on offset 0 only; `AddStop` samples → `None`.
- `🎨️fill/🖌️stroke-paint`: `stroke_fill` builds `Solid{color: stroke.color, swatch: stroke.swatch.clone()}`; `edit_stroke_paint` writes `next.swatch = swatch` with the colour, and `next.swatch = None` when it sets `paint`. TS twin likewise; add two fixture rows.
- `🧬️mutations/🦀️.rs` `strokeColor`: `stroke.swatch = None` beside `stroke.paint = None`; `fillColor`, `strokeColor` through `apply` of a swatch set both.
- SVG/PDF/EPS writers: ignore the link (plain colours).

TS: `DrawingGradientStop {…;swatch?:string}`, the solid arm of `DrawingFill`, `DrawingStroke {…;paint?;swatch?;widthProfile?}`; `ownedStops`, `ownedPaint` `case'solid'` and the stroke parser copy it only when present; `🎨️fill/🖌️paint-model/🟦️.ts` the same.

## B4.3 Schemas

- `🔣️.json`: `swatch: {type:string,minLength:1,maxLength:64}` on the solid fill, gradient stop and stroke (x-semio-ui "Swatch"/"Farbfeld" if required); same in `🖊️stroke/🧬️schema`, `replace-layer-fill`, `replace-layer-stroke` schemas.
- `🔗️.graphql`: `type DrawingSolidFill { color: [Float!]! swatch: ID }`, `type DrawingGradientStop { offset: Float! color: [Float!]! swatch: ID }`, `StrokeStyle … swatch: ID` (also `🧬️mutations/🔗️.graphql`).
- `🛰️.proto`: find `message DrawingSolidFill { repeated double color=1; }` → `… color=1; optional string swatch=2; }`; find `message DrawingGradientStop { double offset=1;repeated double color=2; }` → `… color=2; optional string swatch=3; }`; stroke `optional string swatch = 12;`, `width_profile = 13`.
- Text grammars: `swatch=<text>` after `color` in solid and stop, after the paint block in stroke; copy the printed form from the round trip.

## B4.4 Digest, clone work, SQLite, clipboard

- Digest (`H/🔏️digest/🧮️semantic-digest`): `FillStyle::Solid` arm: after the four channels, when `swatch` is present observe tag 270 (`observe_owned_string`); absent emits nothing, so today's digests stay. Stops: a fifth field, tag 271, only when present. Stroke: tag 272 after the paint, beside the profile block.
- Clone work: `drawing_fill_clone_work_totals`: `Solid{swatch,..}` → `(swatch.is_some() as usize, swatch.as_ref().map_or(0, |id| id.len()))`; stops add each link; stroke adds its own.
- SQLite: `swatch TEXT` (nullable, last column) on `draw_fill_solid`, `draw_gradient_stop`, `draw_stroke`; `TABLES` column counts +1 each; TS `widths` +1 and the three row readers. This changes the layout of every export: replace the recorded SQLite fixtures once, by hand, and name the change in `🧭️schema-order-dec22.md`.
- Clipboard `🛫️encode`: `Solid{color,swatch}` arm and `Stop` push `"swatch"` when present; `Stroke` too. Decode: unchanged derives. On paste the events settle the link (B4.5), so a foreign document keeps the colour and loses the link.

## B4.5 `settle_paint` in every event that carries paint

`S/🧬️schema/🦀️.rs`:

````rust
/// 🤝️ `fill` agreeing with the library: a link takes its global swatch's colour, or goes.
pub fn settle_fill(groups: &DrawingSwatchGroups, fill: &FillStyle) -> FillStyle {
    let settle = |color: [f64; 4], swatch: &Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>| match swatch {
        None => (color, None),
        Some(id) => match groups.iter().flat_map(|group| group.swatches.iter()).find(|entry| entry.global && entry.id == *id) {
            Some(entry) => (entry.color, Some(id.clone())),
            None => (color, None),
        },
    };
    let mut next = fill.clone();
    match &mut next {
        FillStyle::Solid { color, swatch } => (*color, *swatch) = settle(*color, swatch),
        FillStyle::LinearGradient { stops, .. } | FillStyle::RadialGradient { stops, .. } | FillStyle::ConicGradient { stops, .. } => {
            for index in 0..stops.len() {
                if let Some(stop) = stops.get_mut(index) {
                    (stop.color, stop.swatch) = settle(stop.color, &stop.swatch);
                }
            }
        }
        FillStyle::Pattern { .. } => {}
    }
    next
}

/// 🤝️ The same for a stroke: its solid colour and its paint.
pub fn settle_stroke(groups: &DrawingSwatchGroups, stroke: &StrokeStyle) -> StrokeStyle {
    let mut next = stroke.clone();
    if let FillStyle::Solid { color, swatch } = settle_fill(groups, &FillStyle::Solid { color: stroke.color, swatch: stroke.swatch.clone() }) {
        (next.color, next.swatch) = (color, swatch);
    }
    next.paint = stroke.paint.as_ref().map(|paint| settle_fill(groups, paint));
    next
}
````
(This is `settle_paint` of the module on the persisted types; a test feeds both the same rows.)

Call it, on the payload against `base.swatch_groups`, in: `replace-layer-fill` diff (compare the **settled** value for the no-op test), `replace-layer-stroke` diff, `create-layer` diff (walk the new subtree), `update-text` if it carries paint, the field patches of `🧬️mutations/🦀️.rs`, and the same places of the retained candidate step (the host applies these without the cold diff). `duplicate-layer` copies settled paint. Undo inverses are these events, so they are covered; style transfer and paste emit them.

## B4.6 Swatch events that change paints

`recolor-swatch`, `delete-swatches`, `delete-swatch-group`, `set-swatch-global` (new folder `🌐️set-swatch-global`, fields `swatch_id, global`, label "Make swatch global"/"Farbfeld global machen"): the diff is the new library **plus** one fill or stroke change per layer whose settled value differs:

````rust
pub fn repaint(base: &DrawingSnapshot, groups: DrawingSwatchGroups) -> DrawingDiff {
    let mut diff = diff_swatches(groups.clone());
    visit_drawing_layers(&base.layers, |layer| {
        let attributes = &layer_base(layer).attributes;
        if let Some(fill) = &attributes.fill {
            let settled = settle_fill(&groups, fill);
            if settled != *fill { diff.absorb(diff_set_fill(&layer_base(layer).id, &Some(settled))); }
        }
        if let Some(stroke) = &attributes.stroke {
            let settled = settle_stroke(&groups, stroke);
            if settled != *stroke { diff.absorb(diff_set_stroke(&layer_base(layer).id, &Some(settled))); }
        }
    });
    diff
}
````
(`visit_drawing_layers` and `diff_set_stroke`: use the existing walker and stroke diff constructor; names unchecked.) Delete and un-global keep the carried colour and drop the link. Inverses restore links: `delete-swatches` → `create-swatches` with `links: [{layer_id, slot, swatch_id}]` read from base (slot `fill`, `stroke` or a stop index); `set-swatch-global false` → the flag plus one `create`-style relink (same `links` field on `set-swatch-global`). A link is restored only if the slot exists, is unlinked and has the swatch's colour. The host does this as the resumable walk of §B4.7.

## B4.7 Host: the bounded repaint and settling

**Settling in the scalar arms** (`H/🪜️candidate-step/🦀️.rs`, `step_apply`). In the `ReplaceLayerFill` arm, between building `replacement` and the `std::mem::replace`:

````rust
                let settled = replacement.as_ref().map(|fill| semio_s_artifact_draw_drawing_model::settle_fill(&source.swatch_groups, fill));
````
put `settled` into the layer instead of `replacement`, and retire both old and clone as `DrawingRetirementOwner::Fills(old.into_iter().chain(replacement).collect())`. `ReplaceLayerStroke` the same with `settle_stroke` and `Strokes`. `CreateLayer` settles the pending subtree before the rebuild. The fill and stroke clone authorities (`H/🏟️arena/🧬️snapshot-clone/🦀️.rs`) copy the `swatch` link as one more text each.

**Repaint**, new file `H/🎨️repaint/🦀️.rs`, mounted in the host root:

````rust
//! 🎨️ Finds, a bounded number of layers per turn, every paint a swatch event changes, and writes nothing until all are found.
use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, settle_fill, settle_stroke, DrawingLayerNode, DrawingSwatchGroups, FillStyle, StrokeStyle};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_framework_value_persistent::list::PagedList;

pub const DRAWING_REPAINT_LAYERS_PER_TURN: usize = 256;
type Layers = PagedList<DrawingLayerNode, {usize::MAX}>;

/// ♻️ What the repaint replaced, retired as one owner.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct DrawingRepainted {
    pub groups: DrawingSwatchGroups,
    pub fills: PagedList<FillStyle, {usize::MAX}>,
    pub strokes: PagedList<StrokeStyle, {usize::MAX}>,
}

/// 🚶️ A pre-order walk over the layer tree that survives between turns.
pub struct DrawingRepaint {
    groups: DrawingSwatchGroups,
    path: Vec<usize>,
    started: bool,
    changes: Vec<(Vec<usize>, Option<FillStyle>, Option<StrokeStyle>)>,
    pub visited: usize,
}

fn children(node: &DrawingLayerNode) -> Option<&Layers> {
    match node {
        DrawingLayerNode::Group(group) => Some(&group.children),
        _ => None,
    }
}

fn node_at<'a>(layers: &'a Layers, path: &[usize]) -> Option<&'a DrawingLayerNode> {
    let (first, rest) = path.split_first()?;
    rest.iter().try_fold(layers.get(*first)?, |node, index| children(node)?.get(*index))
}

fn node_at_mut<'a>(layers: &'a mut Layers, path: &[usize]) -> Option<&'a mut DrawingLayerNode> {
    let (first, rest) = path.split_first()?;
    rest.iter().try_fold(layers.get_mut(*first)?, |node, index| match node {
        DrawingLayerNode::Group(group) => group.children.get_mut(*index),
        _ => None,
    })
}

impl DrawingRepaint {
    pub fn new(groups: DrawingSwatchGroups) -> Self {
        Self { groups, path: Vec::new(), started: false, changes: Vec::new(), visited: 0 }
    }

    /// 👣️ Visits up to [`DRAWING_REPAINT_LAYERS_PER_TURN`] layers; `true` once the walk is done.
    pub fn advance(&mut self, layers: &Layers) -> Result<bool, &'static str> {
        if !self.started {
            self.started = true;
            if layers.len() > 0 {
                self.path.push(0);
            }
        }
        for _ in 0..DRAWING_REPAINT_LAYERS_PER_TURN {
            if self.path.is_empty() {
                break;
            }
            let node = node_at(layers, &self.path).ok_or("drawing-store.repaint-target-lost")?;
            let attributes = &layer_base(node).attributes;
            let fill = attributes.fill.as_ref().map(|fill| (fill, settle_fill(&self.groups, fill))).and_then(|(old, new)| (*old != new).then_some(new));
            let stroke = attributes.stroke.as_ref().map(|stroke| (stroke, settle_stroke(&self.groups, stroke))).and_then(|(old, new)| (*old != new).then_some(new));
            if fill.is_some() || stroke.is_some() {
                self.changes.push((self.path.clone(), fill, stroke));
            }
            self.visited += 1;
            if children(node).is_some_and(|inner| inner.len() > 0) {
                self.path.push(0);
                continue;
            }
            while let Some(last) = self.path.pop() {
                let siblings = if self.path.is_empty() { layers.len() } else { node_at(layers, &self.path).and_then(children).map_or(0, |inner| inner.len()) };
                if last + 1 < siblings {
                    self.path.push(last + 1);
                    break;
                }
            }
        }
        Ok(self.path.is_empty())
    }

    /// ✍️ Moves the library and every found paint into the candidate in one step.
    pub fn write(self, source: &mut DrawingSnapshot) -> Result<DrawingRepainted, &'static str> {
        let mut spent = DrawingRepainted { groups: std::mem::replace(&mut source.swatch_groups, self.groups), ..Default::default() };
        for (path, fill, stroke) in self.changes {
            let attributes = &mut layer_base_mut(node_at_mut(&mut source.layers, &path).ok_or("drawing-store.repaint-target-lost")?).attributes;
            if let Some(fill) = fill {
                if let Some(old) = attributes.fill.replace(fill) {
                    spent.fills.push(old);
                }
            }
            if let Some(stroke) = stroke {
                if let Some(old) = attributes.stroke.replace(stroke) {
                    spent.strokes.push(old);
                }
            }
        }
        Ok(spent)
    }
}
````
**[after batch 1/2]**: if artboards or symbol definitions own layer lists outside `source.layers`, `advance` and `write` must walk them too (prefix the path with the list).

Candidate: field `pub repaint: Option<DrawingRepaint>,` in `DrawingMutationCandidateAuthority`, `repaint: None,` beside `fill_clone: std::mem::ManuallyDrop::new(None),` in `from_arena`. In `step`, `RecolorSwatch`, `DeleteSwatches`, `DeleteSwatchGroup` leave the one-turn list of §B3.6 and, with `SetSwatchGlobal`, take:

````rust
        if matches!(mutation, DrawingMutation::RecolorSwatch(_) | DrawingMutation::DeleteSwatches(_) | DrawingMutation::DeleteSwatchGroup(_) | DrawingMutation::SetSwatchGlobal(_)) && self.phase == DrawingMutationCandidatePhase::PreflightSource {
            let Some(repaint) = self.repaint.as_mut() else {
                let source = access.read();
                let event = drawing_swatch_event(mutation)?;
                let next = apply_swatch_event(&swatch_library(&source.swatch_groups), &event).map_err(|_| "drawing-store.swatch-event-rejected")?;
                match next {
                    Some(groups) => self.repaint = Some(DrawingRepaint::new(swatch_record(&groups))),
                    None => self.phase = DrawingMutationCandidatePhase::Complete,
                }
                cx.consume_fuel(1);
                return Ok(false);
            };
            if !repaint.advance(&access.read().layers)? {
                cx.consume_fuel(DRAWING_REPAINT_LAYERS_PER_TURN as u64);
                return Ok(false);
            }
            let repaint = self.repaint.take().ok_or("drawing-store.repaint-missing")?;
            let source = access.write()?;
            let spent = repaint.write(source)?;
            *self.retire_pending = Some(DrawingRetirementOwner::Repainted(spent));
            let mut overlay = DrawingMutationOverlayPatch::bind(source);
            overlay.commit(source)?;
            self.overlay = Some(overlay);
            self.phase = DrawingMutationCandidatePhase::Complete;
            return Ok(false);
        }
````
`drawing_swatch_event(mutation)` is a `match` returning each leaf's `event()`. A `None` (no change) still has to commit an empty overlay like the no-op leaves; check which the store expects. Cancel is the existing check at the top of `step`: nothing was written. `visited` is the progress; a total would need a counting walk, so show it as a running count. The collected paints are not charged to the retained grant (not verified whether that is admissible).

**Undo links.** `create-swatches` and `set-swatch-global` carry `links: PagedList<DrawingSwatchLink>` (`layer_id`, `stroke: bool`, `stop: Option<u32>`, `swatch_id`), read from the base by their inverse. When non-empty they take the same walk: at each layer, after settling, set the link where the slot exists, is unlinked and has the swatch's colour. The cold diff does the same in `repaint` (§B4.6).

## B4.8 Shared concurrency fixture

`S/🧪️tests/🧫️fixtures/🧬️paint-links-under-concurrency/🔣️.json`; Rust and TS apply each pair in both orders and compare the fill of layer `l`:

````json
{ "swatch": { "id": "brand", "name": "Brand", "color": [1, 0, 0, 1], "global": true },
  "paint": { "kind": "solid", "color": [1, 0, 0, 1], "swatch": "brand" },
  "rows": [
    { "name": "recolour and replace fill", "events": [{ "mutation": "recolorSwatch", "swatchId": "brand", "color": [0, 0, 1, 1] }, { "mutation": "replaceLayerFill", "layerId": "l" }], "fill": { "kind": "solid", "color": [0, 0, 1, 1], "swatch": "brand" } },
    { "name": "delete and replace fill", "events": [{ "mutation": "deleteSwatches", "swatchIds": ["brand"] }, { "mutation": "replaceLayerFill", "layerId": "l" }], "fill": { "kind": "solid", "color": [1, 0, 0, 1] } },
    { "name": "un-global and replace fill", "events": [{ "mutation": "setSwatchGlobal", "swatchId": "brand", "global": false }, { "mutation": "replaceLayerFill", "layerId": "l" }], "fill": { "kind": "solid", "color": [1, 0, 0, 1] } },
    { "name": "recolour, undo and replace fill", "events": [{ "mutation": "recolorSwatch", "swatchId": "brand", "color": [0, 0, 1, 1] }, { "mutation": "recolorSwatch", "swatchId": "brand", "color": [1, 0, 0, 1] }, { "mutation": "replaceLayerFill", "layerId": "l" }], "fill": { "kind": "solid", "color": [1, 0, 0, 1], "swatch": "brand" } }
  ] }
````
`replaceLayerFill` carries `paint`. The paint event runs first in one order and last in the other.

## Prose anchors, each counted once in the tree of 2026-12-23

| Plan place | File | Exact text | Matches |
| --- | --- | --- | --- |
| B3.1 mount events (before) | `S/🧬️schema/🎨️fill/📚️swatch-groups/🦀️.rs` | `` #[cfg(test)] `` | 1 |
| B3.1 model (after) | `S/🧬️schema/🦀️.rs` | `` pub struct GradientStop {⏎    pub offset: f64,⏎    pub color: [f64; 4],⏎} `` | 1 |
| B3.5 mutation list (after) | `S/🧬️schema/🧬️mutations/🦀️.rs` | ``     ReplaceTextPath(ReplaceTextPath), `` | 1 |
| B3.6 early host path (before) | `H/🪜️candidate-step/🦀️.rs` | `` if let DrawingMutation::SetArtboard(value)=mutation{ `` | 1 |
| B3.6 retirement enum | `H/♻️retirement/🦀️.rs` | `` pub enum DrawingRetirementOwner { `` | 1 |
| B3.6 candidate field (beside) | `H/🧩️mutation-candidate/🦀️.rs` | `` fill_clone: std::mem::ManuallyDrop::new(None), `` | 1 |
| B3.6 SQLite table count | `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` | `` ("draw_asset_sample",7), `` | 1 |
| B4.2 strokeColor patch | `S/🧬️schema/🧬️mutations/🦀️.rs` | `` stroke.paint = None; `` | 1 |
| B4.3 proto solid | `S/🧬️schema/🛰️.proto` | `` message DrawingSolidFill { repeated double color=1; } `` | 1 |
| B4.3 proto stop | `S/🧬️schema/🛰️.proto` | `` message DrawingGradientStop { double offset=1;repeated double color=2; } `` | 1 |
| B4.3 graphql solid | `S/🧬️schema/🔗️.graphql` | `` type DrawingSolidFill { color: [Float!]! } `` | 1 |
| B4.3 graphql stop | `S/🧬️schema/🔗️.graphql` | `` type DrawingGradientStop { offset: Float! color: [Float!]! } `` | 1 |
| B4.4 digest fill variant | `H/🔏️digest/🧮️semantic-digest/🦀️.rs` | `` credit.observe(digest, 201, &[variant], cx)?; `` | 1 |
| B4.4 clone totals | `H/🏟️arena/🧬️snapshot-clone/🦀️.rs` | `` FillStyle::Solid { .. } => (0, 0), `` | 1 |
| B4.4 SQL solid | `S/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` | `` CREATE TABLE draw_fill_solid( `` | 1 |
| B4.4 SQL stop | `S/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` | `` CREATE TABLE draw_gradient_stop( `` | 1 |
| B4.4 SQL stroke | `S/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` | `` CREATE TABLE draw_stroke( `` | 1 |
| B4.4 clipboard stop | `S/✏️editor/📋️clipboard/🛫️encode/🦀️.rs` | `` Stop(value)=>fields!["offset"=>Number(value.offset),"color"=>Vector(&value.color)], `` | 1 |
| B4.2 TS stops parser | `S/🧬️schema/🟦️.ts` | `` color:ownedColor(p.color,at+'.color')};});} `` | 1 |
| B4.2 TS solid parser | `S/🧬️schema/🟦️.ts` | `` case'solid':return{kind,color:ownedColor(f.color,at+'.color')}; `` | 1 |

Anchors that do **not** exist yet, because batch 2 adds them: every `guides` field, delta, table row, mutation variant and validation line this plan refers to (`📏️guides-plan.md` gives their text). Other prose places ("beside the guides rule", "after `draw_guide`") can only be checked after batch 2.
