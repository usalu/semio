//! 📋️ The keyboard and menu actions of the element clipboard: paste in place, duplicate, select all placed elements, select all of a type and copy to storeys. Each writes at most one
//! history row and leaves its result selected.

use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::{self, placed_elements, visible, Clipping, Placed, Refused, EMPTY, STOREY_MISSING};
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
use semio_s_artifact_bim_model_entities::editor::bim::entities::{fields_of, id_taken, kind_holding};
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{select_effect, IdMint};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, world};
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::storey_of;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

/// 📏️ How far a duplicate stands from its original, in plan metres.
const DUPLICATE_OFFSET: [f64; 2] = [0.5, -0.5];

/// 📋️ What one element clipboard command does.
pub trait ClipboardAction {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault>;
}

pub fn handle<P: ClipboardAction>(payload: &P, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    payload.run(doc, ctx)
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "paste-in-place")]
pub struct PasteInPlace {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "duplicate-selection")]
pub struct DuplicateSelection {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "select-placed")]
pub struct SelectPlaced {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "select-similar")]
pub struct SelectSimilar {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "copy-to-storeys")]
pub struct CopyToStoreys {
    pub ids: Vec<String>,
    pub storeys: Vec<String>,
    pub range: String,
}

/// 🪜️ The storey the addressed window works on: the plan's view, the 3D window's isolated or lowest one, else the author's own.
pub fn working_storey(snapshot: &ModelSnapshot, ctx: &BimDispatchCtx) -> Option<String> {
    let named = match ctx.window_kind.as_str() {
        plan::WINDOW_KIND_ID => plan::active_storey(snapshot, &ctx.plan),
        world::WINDOW_KIND_ID => Some(world::world_storey(snapshot, &ctx.world.isolated_storey)),
        _ => Some(ctx.presence.storey.clone()),
    };
    named.filter(|storey| snapshot.storeys.contains_key(storey)).or_else(|| snapshot.storeys.iter().min_by_key(|(_, row)| row.level).map(|(id, _)| id.clone()))
}

fn prefix(doc: &ArtifactView<'_, ModelSnapshot>) -> String {
    let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
    IdMint::seeded(seed).mint("copy", |id| id_taken(doc.snapshot, id))
}

fn placed(result: Result<Placed, Refused>) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    result.map(Placed::emit).map_err(clipboard::refused)
}

fn selecting(snapshot: &ModelSnapshot, ids: impl IntoIterator<Item = String>) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let targets: Vec<(String, String)> = ids.into_iter().filter_map(|id| kind_holding(snapshot, &id).map(|row| (row.kind.to_string(), id.clone()))).collect();
    if targets.is_empty() {
        return Err(clipboard::refusal(EMPTY));
    }
    let mut emit = Emit::default();
    emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &targets, "replace"));
    Ok(emit)
}

impl ClipboardAction for PasteInPlace {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let clipping = clipboard::held().ok_or_else(|| clipboard::refusal(EMPTY))?;
        let storey = working_storey(doc.snapshot, ctx).ok_or_else(|| clipboard::refusal(STOREY_MISSING))?;
        placed(clipboard::place(doc.snapshot, &clipping, [0.0, 0.0], &[Some(storey)], &prefix(doc)))
    }
}

impl ClipboardAction for DuplicateSelection {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let clipping = Clipping::of(doc.snapshot, &visible(doc.snapshot, ctx, &ctx.selected)).map_err(clipboard::refusal)?;
        placed(clipboard::place(doc.snapshot, &clipping, DUPLICATE_OFFSET, &[None], &prefix(doc)))
    }
}

impl ClipboardAction for SelectPlaced {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        selecting(doc.snapshot, visible(doc.snapshot, ctx, &placed_elements(doc.snapshot, working_storey(doc.snapshot, ctx).as_deref())))
    }
}

/// 🏷️ The kind of an element and the type it is built from, for the kinds that name one.
fn type_of(snapshot: &ModelSnapshot, id: &str) -> Option<(&'static str, Option<String>)> {
    let row = kind_holding(snapshot, id)?;
    let field = fields_of(row).find(|field| field.key.ends_with("_type")).or_else(|| fields_of(row).find(|field| matches!(field.key, "family" | "kind")));
    Some((row.kind, field.and_then(|field| (field.read)(snapshot, id))))
}

impl ClipboardAction for SelectSimilar {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let wanted: Vec<_> = ctx.selected.iter().filter_map(|id| type_of(doc.snapshot, id)).collect();
        selecting(doc.snapshot, visible(doc.snapshot, ctx, &placed_elements(doc.snapshot, None)).into_iter().filter(|id| type_of(doc.snapshot, id).is_some_and(|found| wanted.contains(&found))))
    }
}

/// 🪜️ The storeys a copy goes to: the listed ones, else every one above the clipping (`above`), every other one (`all`) or the next one up.
pub fn targets_of(snapshot: &ModelSnapshot, clipping: &Clipping, storeys: &[String], range: &str) -> Vec<String> {
    let Some(base) = clipping.storey() else { return Vec::new() };
    if !storeys.is_empty() {
        return storeys.iter().filter(|storey| **storey != base && snapshot.storeys.contains_key(*storey)).cloned().collect();
    }
    let Some(row) = snapshot.storeys.get(&base) else { return Vec::new() };
    let order = ordered_storeys(snapshot, &row.building);
    let top = clipping.ids.iter().filter_map(|id| storey_of(snapshot, id)).filter_map(|storey| order.iter().position(|candidate| *candidate == storey)).max();
    let above = top.map_or(order.len(), |at| at + 1);
    match range {
        "all" => order.iter().filter(|storey| **storey != base).cloned().collect(),
        "above" => order.iter().skip(above).cloned().collect(),
        "" | "one" => order.get(above).cloned().into_iter().collect(),
        _ => Vec::new(),
    }
}

impl ClipboardAction for CopyToStoreys {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let listed = ctx.named(&self.ids)?;
        let ids = if listed.is_empty() { visible(doc.snapshot, ctx, &ctx.selected) } else { listed };
        let clipping = Clipping::of(doc.snapshot, &ids).map_err(clipboard::refusal)?;
        let targets: Vec<Option<String>> = targets_of(doc.snapshot, &clipping, &self.storeys, &self.range).into_iter().map(Some).collect();
        if targets.is_empty() {
            return Err(clipboard::refusal(STOREY_MISSING));
        }
        placed(clipboard::place(doc.snapshot, &clipping, [0.0, 0.0], &targets, &prefix(doc)))
    }
}
