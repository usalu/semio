//! 🪟️ View actions of the addressed model window: hide, isolate and show elements, and step the viewed storey up or down. They write the window's own config, never the document; hidden
//! elements stay in every export and schedule.

use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, world};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
use semio_s_artifact_bim_model_tests::editor::bim::presence::BimPresenceMutation;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

/// 👁️ What one view command does.
pub trait ViewAction {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault>;
}

pub fn handle<P: ViewAction>(payload: &P, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    payload.run(doc, ctx)
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "isolate-elements")]
pub struct IsolateElements {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "hide-elements")]
pub struct HideElements {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "show-all-elements")]
pub struct ShowAllElements {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "view-storey-up")]
pub struct ViewStoreyUp {}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "view-storey-down")]
pub struct ViewStoreyDown {}

fn unsupported(window: &str) -> Fault {
    fault("bim.view.window-unsupported", format!("the window '{window}' has no view parameters"))
}

/// 🙈️ Rewrites the hidden and isolated elements of the addressed window; `whole` also lifts the 3D section box.
fn visibility(ctx: &mut BimDispatchCtx, whole: bool, change: impl FnOnce(&mut Vec<String>, &mut Vec<String>)) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let view = ctx.view.ok_or_else(|| fault("bim.view.window-required", "a view parameter belongs to one open window"))?;
    let now;
    let mutation = match ctx.window_kind.as_str() {
        plan::WINDOW_KIND_ID => {
            let mut config = ctx.plan.clone();
            change(&mut config.hidden_elements, &mut config.isolated_elements);
            now = (config.hidden_elements.clone(), config.isolated_elements.clone());
            plan::config::addressed(view, config)?
        }
        section::WINDOW_KIND_ID => {
            let mut config = ctx.section.clone();
            change(&mut config.hidden_elements, &mut config.isolated_elements);
            now = (config.hidden_elements.clone(), config.isolated_elements.clone());
            section::config::addressed(view, config)?
        }
        world::WINDOW_KIND_ID => {
            let mut config = ctx.world.clone();
            change(&mut config.hidden_elements, &mut config.isolated_elements);
            now = (config.hidden_elements.clone(), config.isolated_elements.clone());
            if whole {
                config.section_box.clear();
            }
            world::config::addressed(view, config)?
        }
        other => return Err(unsupported(other)),
    };
    ctx.visibility_out = Some((view.window_id.as_deref().unwrap_or_default().to_string(), now.0, now.1));
    let mut emit = Emit::default();
    emit.window_config_mutations.push(mutation);
    Ok(emit)
}

fn chosen(ctx: &BimDispatchCtx) -> Result<Vec<String>, Fault> {
    if ctx.selected.is_empty() {
        return Err(fault("bim.view.nothing-selected", "no element is selected"));
    }
    Ok(ctx.selected.clone())
}

/// 🪜️ Steps the viewed storey: the plan window opens the plan of the storey `steps` away, the 3D window isolates it.
fn step(snapshot: &ModelSnapshot, ctx: &mut BimDispatchCtx, steps: i32) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let view = ctx.view.ok_or_else(|| fault("bim.view.window-required", "a view parameter belongs to one open window"))?;
    let beyond = || fault("bim.view.storey-missing", "there is no storey beyond this one");
    let mut emit = Emit::default();
    let mutation = match ctx.window_kind.as_str() {
        plan::WINDOW_KIND_ID => {
            let from = plan::active_storey(snapshot, &ctx.plan).ok_or_else(beyond)?;
            let to = semio_s_artifact_bim_model_move_storey::editor::bim::commands::move_storey::neighbour(snapshot, &from, steps).ok_or_else(beyond)?;
            let target = plan::plan_views(snapshot).into_iter().find(|id| snapshot.views.get(id).is_some_and(|view| view.kind != ViewKind::CeilingPlan && view.storey.as_ref() == Some(&to))).ok_or_else(|| fault("bim.view.view-missing", format!("no plan view of storey '{to}'")))?;
            let config = ctx.plan.showing(plan::active_view(snapshot, &ctx.plan).as_deref(), &target);
            ctx.presence_out.push(BimPresenceMutation::MovedToStorey { storey: to.to_string() });
            plan::config::addressed(view, config)?
        }
        world::WINDOW_KIND_ID => {
            let from = world::world_storey(snapshot, &ctx.world.isolated_storey);
            let mut config = ctx.world.clone();
            config.isolated_storey = semio_s_artifact_bim_model_move_storey::editor::bim::commands::move_storey::neighbour(snapshot, &from, steps).ok_or_else(beyond)?;
            ctx.presence_out.push(BimPresenceMutation::MovedToStorey { storey: config.isolated_storey.clone() });
            world::config::addressed(view, config)?
        }
        other => return Err(unsupported(other)),
    };
    emit.window_config_mutations.push(mutation);
    Ok(emit)
}

impl ViewAction for IsolateElements {
    fn run(&self, _: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let ids = chosen(ctx)?;
        visibility(ctx, false, |_, isolated| *isolated = ids)
    }
}

impl ViewAction for HideElements {
    fn run(&self, _: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        let ids = chosen(ctx)?;
        let mut emit = visibility(ctx, false, |hidden, _| {
            for id in ids {
                if !hidden.contains(&id) {
                    hidden.push(id);
                }
            }
        })?;
        emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &[], "replace"));
        Ok(emit)
    }
}

impl ViewAction for ShowAllElements {
    fn run(&self, _: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        visibility(ctx, true, |hidden, isolated| {
            hidden.clear();
            isolated.clear();
        })
    }
}

impl ViewAction for ViewStoreyUp {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        step(doc.snapshot, ctx, 1)
    }
}

impl ViewAction for ViewStoreyDown {
    fn run(&self, doc: &ArtifactView<'_, ModelSnapshot>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
        step(doc.snapshot, ctx, -1)
    }
}
