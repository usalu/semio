//! 👪️ The commands on element groups: group the selection, ungroup, take elements out of their group, and enter or leave a group to edit its members one by one.

use semio_s_artifact_bim_model_entities::editor::bim::entities::{id_taken, kind_holding};
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect, IdMint};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::{create_group::CreateGroup, delete_group::DeleteGroup, set_group::SetGroup};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Group, ModelSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use semio_ui_locale::LabelText;
use value_derive::{FromValue, ToValue};

/// 🚫️ Nothing is selected.
pub const NONE_SELECTED: &str = "bim.group.none-selected";
/// 🚫️ Nothing selected can be a member of a group.
pub const NOT_GROUPABLE: &str = "bim.group.not-groupable";
/// 🚫️ A group needs two elements.
pub const TOO_FEW: &str = "bim.group.too-few";
/// 🚫️ No selected element belongs to a group.
pub const MISSING: &str = "bim.group.missing";

/// 👪️ What one group command does.
pub trait GroupAction {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault>;
}

pub fn handle<P: GroupAction>(payload: &P, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    payload.run(doc, ctx)
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "group-selection")]
pub struct GroupSelection {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "ungroup-selection")]
pub struct UngroupSelection {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "remove-from-group")]
pub struct RemoveFromGroup {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "enter-group")]
pub struct EnterGroup {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "leave-group")]
pub struct LeaveGroup {}

fn refusal(code: &'static str) -> Fault {
    fault(code, "the group command does not apply to the selection")
}

fn holding<'a>(snapshot: &'a ModelSnapshot, selected: &'a [String]) -> impl Iterator<Item = (&'a String, &'a Group)> {
    snapshot.groups.iter().filter(move |(_, group)| group.members.iter().any(|member| selected.contains(member)))
}

fn select_members(emit: &mut Emit<ModelMutation, BimConfigMutation>, snapshot: &ModelSnapshot, members: &[String]) {
    let targets: Vec<(String, String)> = members.iter().filter_map(|id| kind_holding(snapshot, id).map(|row| (row.kind.to_string(), id.clone()))).collect();
    emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &targets, "replace"));
}

fn enter(ctx: &mut BimDispatchCtx, group: &str) {
    if ctx.view.as_ref().is_none_or(|view| view.window_id.is_none()) {
        return;
    }
    let mut transient = ctx.transient_out.take().unwrap_or_else(|| ctx.window_transient.clone());
    transient.entered_group = group.to_string();
    if transient != ctx.window_transient {
        ctx.transient_out = Some(transient);
    }
}

impl GroupAction for GroupSelection {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        if ctx.selected.is_empty() {
            return Err(refusal(NONE_SELECTED));
        }
        let members: Vec<String> = cascade::members(doc.snapshot, &ctx.selected).into_iter().collect();
        match members.len() {
            0 => return Err(refusal(NOT_GROUPABLE)),
            1 => return Err(refusal(TOO_FEW)),
            _ => {}
        }
        if doc.snapshot.groups.values().any(|group| group.members.len() == members.len() && group.members.iter().all(|member| members.contains(member))) {
            return Ok(Emit::default());
        }
        let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
        let id = IdMint::seeded(seed).mint("group", |id| id_taken(doc.snapshot, id));
        let name = ctx.labels().map_or_else(|| id.clone(), |labels| format!("{} {}", labels.kind_group.as_str(), doc.snapshot.groups.len() + 1));
        Ok(Emit::mutations(vec![ModelMutation::CreateGroup(CreateGroup { id, group: Group { name, members } })]))
    }
}

impl GroupAction for UngroupSelection {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let found: Vec<ModelMutation> = holding(doc.snapshot, &ctx.selected).map(|(id, _)| ModelMutation::DeleteGroup(DeleteGroup { id: id.clone() })).collect();
        if found.is_empty() {
            return Err(refusal(MISSING));
        }
        Ok(Emit::mutations(found))
    }
}

impl GroupAction for RemoveFromGroup {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let found: Vec<ModelMutation> = holding(doc.snapshot, &ctx.selected)
            .map(|(id, group)| ModelMutation::SetGroup(SetGroup { id: id.clone(), name: None, add: Vec::new(), remove: group.members.iter().filter(|member| ctx.selected.contains(member)).cloned().collect() }))
            .collect();
        if found.is_empty() {
            return Err(refusal(MISSING));
        }
        Ok(Emit::mutations(found))
    }
}

impl GroupAction for EnterGroup {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let group = holding(doc.snapshot, &ctx.selected).next().map(|(id, _)| id.clone()).ok_or_else(|| refusal(MISSING))?;
        enter(ctx, &group);
        Ok(Emit::default())
    }
}

impl GroupAction for LeaveGroup {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let group = doc.snapshot.groups.get(&ctx.window_transient.entered_group).ok_or_else(|| refusal(MISSING))?;
        let mut emit = Emit::default();
        select_members(&mut emit, doc.snapshot, &group.members);
        enter(ctx, "");
        Ok(emit)
    }
}
