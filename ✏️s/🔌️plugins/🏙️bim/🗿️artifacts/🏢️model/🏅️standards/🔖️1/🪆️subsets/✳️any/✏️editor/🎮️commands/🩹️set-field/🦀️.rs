//! 🩹 `setField`: sets one authored parameter of one or more entities of one kind. The field row of the entity table turns the edited text into the `set-*` mutation that owns the
//! parameter; a parameter without a mutation yet is refused, never half-applied. The project record answers to the id `project` and has its own rows.

use semio_s_artifact_bim_model_entities::editor::bim::entities::{fields_of, kind_holding, kind_of, PROJECT_FIELDS, PROJECT_ID};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::FieldRow;
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "set-field")]
pub struct SetField {
    pub ids: Vec<String>,
    pub field: String,
    pub value: String,
}

/// 🧮️ The targets of an edit made in a schedule: an edited row that is selected edits every selected element of the same kinds with it.
pub fn widened(snapshot: &ModelSnapshot, ctx: &BimDispatchCtx, ids: &[String]) -> Vec<String> {
    let mut targets = ids.to_vec();
    if ctx.window_kind == semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::WINDOW_KIND_ID && !ids.is_empty() && ids.iter().all(|id| ctx.selected.contains(id)) {
        let kinds: Vec<&str> = ids.iter().filter_map(|id| kind_holding(snapshot, id).map(|row| row.kind)).collect();
        targets.extend(ctx.selected.iter().filter(|id| !ids.contains(id) && kind_holding(snapshot, id).is_some_and(|row| kinds.contains(&row.kind))).cloned());
    }
    targets
}

/// 📚️ A type field takes the id of a library entry or its name: the id a name stands for, else the value as typed.
fn named_type(snapshot: &ModelSnapshot, kind: &str, id: &str, field: &str, value: &str) -> String {
    let library = match (kind, snapshot.openings.get(id).map(|opening| &opening.kind)) {
        ("opening", Some(OpeningKind::Window { .. })) if field == "kind" => "window-type".to_string(),
        ("opening", Some(OpeningKind::Door { .. })) if field == "kind" => "door-type".to_string(),
        _ if field.ends_with("_type") => field.replace('_', "-"),
        _ => return value.to_string(),
    };
    let Some(row) = kind_of(&library) else { return value.to_string() };
    if (row.name)(snapshot, value).is_some() {
        return value.to_string();
    }
    (row.ids)(snapshot).into_iter().find(|entry| (row.name)(snapshot, entry).as_deref() == Some(value)).unwrap_or_else(|| value.to_string())
}

pub fn handle(payload: &SetField, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let listed = widened(doc.snapshot, ctx, &ctx.named(&payload.ids)?);
    let ids: Vec<&String> = if listed.is_empty() { ctx.selected.iter().chain(&ctx.library_selected).collect() } else { listed.iter().collect() };
    if ids.is_empty() {
        return Ok(Emit::default());
    }
    let mut mutations = Vec::new();
    for id in ids {
        let (kind, mut fields): (&str, Box<dyn Iterator<Item = &'static FieldRow>>) = if id.as_str() == PROJECT_ID {
            (PROJECT_ID, Box::new(PROJECT_FIELDS.iter()))
        } else {
            let row = kind_holding(doc.snapshot, id).ok_or_else(|| fault("bim.set.target-missing", format!("no entity '{id}'")))?;
            (row.kind, Box::new(fields_of(row)))
        };
        let field = fields.find(|field| field.key == payload.field).ok_or_else(|| fault("bim.set.field-unknown", format!("a {kind} has no parameter '{}'", payload.field)))?;
        let write = field.write.ok_or_else(|| fault("bim.set.read-only", format!("the parameter '{}' of a {kind} has no set mutation yet", payload.field)))?;
        mutations.push(write(doc.snapshot, id, &named_type(doc.snapshot, kind, id, field.key, &payload.value)).ok_or_else(|| fault("bim.set.value-invalid", format!("'{}' is not a valid value for '{}'", payload.value, payload.field)))?);
    }
    Ok(Emit::mutations(mutations))
}


