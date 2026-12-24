//! 🏗️ `createEntity`: brings one entity of a kind into the model. The entity table owns what a new entity of the kind looks like and which `create-*` mutation brings it; this
//! command resolves its container (the explicit parent, else the selection, else the first container), mints its id from the authoring seed, names it and selects it.

use semio_s_artifact_bim_model_entities::editor::bim::entities::sheets::working_plan_view;
use semio_s_artifact_bim_model_entities::editor::bim::entities::views::unique_name;
use semio_s_artifact_bim_model_entities::editor::bim::entities::{id_taken, kind_of, ENTITIES};
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::EntityKind;
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::{BIM_ELEMENT_DOMAIN, BIM_LIBRARY_DOMAIN};
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect, IdMint};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::starter::{starter, Need};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_mut_any_137::standards::v1::subsets::any::schema::mutations::create_view::CreateView;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, View};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "create-entity")]
pub struct CreateEntity {
    pub kind: String,
    pub parent: String,
    pub name: String,
}

/// 🌳️ The kind of container an entity of `kind` is created in.
fn container_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "building" => Some("site"),
        "storey" | "grid" => Some("building"),
        "opening" | "wall-sweep" => Some("wall"),
        "family-solid" => Some("family"),
        "curtain-panel-override" => Some("curtain-wall"),
        "viewport" | "sheet-revision" => Some("sheet"),
        "site" | "family" | "zone" | "area-scheme" | "schedule" | "sheet" | "material" | "wall-type" | "slab-type" | "ceiling-type" | "roof-type" | "column-type" | "beam-type" | "curtain-wall-type" | "window-type" | "door-type" | "clash-set" | "rule" | "issue" => None,
        "issue-comment" => Some("issue"),
        _ => Some("storey"),
    }
}

/// 🌳️ The container the new entity goes into: the explicit parent, else a selected container of the right kind, else the first one.
fn resolve_parent(snapshot: &ModelSnapshot, kind: &str, parent: &str, selected: &[String]) -> String {
    let Some(container) = container_kind(kind).and_then(kind_of) else { return String::new() };
    let holds = |id: &str| (container.name)(snapshot, id).is_some();
    if holds(parent) {
        return parent.to_string();
    }
    let selection = selected.iter().find(|id| holds(id)).cloned();
    let first = || if container.kind == "storey" { snapshot.buildings.keys().flat_map(|building| ordered_storeys(snapshot, building)).next() } else { (container.ids)(snapshot).into_iter().next() };
    selection.or_else(first).unwrap_or_default()
}

fn default_name(row: &EntityKind, labels: Option<&'static BimLabels>, count: usize) -> String {
    let kind = labels.map_or_else(|| row.kind.to_string(), |labels| (row.label)(labels).as_str().to_string());
    format!("{kind} {}", count + 1)
}

pub fn handle(payload: &CreateEntity, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    let row = kind_of(&payload.kind).ok_or_else(|| fault("bim.create.kind-unknown", format!("'{}' is not an entity kind of the model", payload.kind)))?;
    let create = row.create.ok_or_else(|| fault("bim.create.unsupported", format!("no create mutation exists for '{}' yet", payload.kind)))?;
    let need = match container_kind(row.kind) {
        Some("site") => Need::Site,
        Some("building") => Need::Building,
        Some("storey") => Need::Storey,
        _ => Need::Nothing,
    };
    let family = match need {
        Need::Storey => Some(format!("{}-type", row.kind)),
        _ if row.kind.ends_with("-type") => Some("material".to_string()),
        _ => None,
    };
    let started = starter(snapshot, need, family.as_deref(), ctx.labels()).map_err(|code| fault(code, format!("a {} needs its container first", row.kind)))?;
    let model = started.as_ref().map_or(snapshot, |started| &started.model);
    let parent = if row.kind == "schedule" { payload.parent.clone() } else { resolve_parent(model, row.kind, &payload.parent, &ctx.selected) };
    let id = IdMint::new(doc.operation_optional()).mint(row.kind, |id| id_taken(model, id));
    let shown = || if ctx.window_kind == plan::WINDOW_KIND_ID { plan::active_view(model, &ctx.plan) } else { working_plan_view(model, &ctx.presence.storey) };
    let name = match (payload.name.is_empty(), ctx.labels()) {
        (false, _) => payload.name.clone(),
        (true, labels) if row.kind == "viewport" => shown().unwrap_or_else(|| default_name(row, labels, (row.ids)(model).len())),
        (true, Some(labels)) if row.kind == "storey" && model.storeys.is_empty() => labels.name_ground_floor.as_str().to_string(),
        (true, labels) => default_name(row, labels, (row.ids)(model).len()),
    };
    let mutation = create(model, &id, &parent, &name).map_err(|code| fault(code, format!("a {} needs its container first", row.kind)))?;
    let domain = if row.library { BIM_LIBRARY_DOMAIN } else { BIM_ELEMENT_DOMAIN };
    let plan_view = match &mutation {
        ModelMutation::CreateStorey(created) => {
            let view_id = IdMint::new(doc.operation_optional()).mint("view", |view_id| view_id == id || id_taken(model, view_id));
            let title = ctx.labels().map_or_else(|| format!("Plan {}", created.storey.name), |labels| BimLabels::named(labels.view_plan_of, &created.storey.name));
            let view = View::of_storey(&created.storey.building, &unique_name(model, &created.storey.building, &title), ViewKind::Plan, &id);
            Some((view_id, view))
        }
        _ => None,
    };
    let mut mutations = started.map(|started| started.mutations).unwrap_or_default();
    mutations.push(mutation);
    let mut emit_view = None;
    if let Some((view_id, view)) = plan_view {
        emit_view = Some(view_id.clone());
        mutations.push(ModelMutation::CreateView(CreateView { id: view_id, view }));
    }
    let mut emit = Emit::mutations(mutations);
    if let (Some(view_id), Some(view)) = (emit_view, ctx.view.filter(|_| ctx.window_kind == plan::WINDOW_KIND_ID)) {
        emit.window_config_mutations.push(plan::config::addressed(view, ctx.plan.showing(plan::active_view(snapshot, &ctx.plan).as_deref(), &view_id))?);
    }
    emit.effects.push(select_effect(domain, &[(row.kind.to_string(), id)], "replace"));
    Ok(emit)
}

/// 🧱️ Every kind a `createEntity` can currently bring, for the panels' add rows.
pub fn creatable() -> Vec<&'static EntityKind> {
    ENTITIES.iter().filter(|row| row.create.is_some()).collect()
}


