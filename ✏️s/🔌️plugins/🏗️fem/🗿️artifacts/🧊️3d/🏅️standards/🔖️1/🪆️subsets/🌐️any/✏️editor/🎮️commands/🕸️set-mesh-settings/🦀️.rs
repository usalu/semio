//! 🕸️ Fem3d play app command — `set-mesh-settings`: patches any subset of the document's meshing controls (order, sizes, grading, quality, budget, singularities, adaptivity) and keeps the rest; only linear order is admitted.
//!
//! The typed fields serve scripts and the DSL; the `{field, value}` pair serves a persistent panel control, because the host merges a control's own scalar under the single key `value`. `field` names a setting as the schema does, with a dot for the nested records (`singularities.mode`).

use semio_s_artifact_fem_3d_analysis::standards::v1::subsets::any::schema::mutations::update_analysis_settings::UpdateAnalysisSettings;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemElementOrder, FemMeshSettings, FemSingularityMode};
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️SetMeshSettings
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-mesh-settings")]
pub struct SetMeshSettings {
    pub order: Option<String>,
    pub size: Option<f64>,
    pub clear_size: Option<bool>,
    pub min_size: Option<f64>,
    pub max_size: Option<f64>,
    pub growth_rate: Option<f64>,
    pub min_angle: Option<f64>,
    pub max_elements: Option<u32>,
    pub smoothing_iterations: Option<u32>,
    pub singularity_mode: Option<String>,
    pub corner_angle: Option<f64>,
    pub size_ratio: Option<f64>,
    pub singularity_radius: Option<f64>,
    pub clear_singularity_radius: Option<bool>,
    pub point_loads: Option<bool>,
    pub point_supports: Option<bool>,
    pub adaptive_enabled: Option<bool>,
    pub target_error: Option<f64>,
    pub adaptive_iterations: Option<u32>,
    pub field: Option<String>,
    pub value: Option<String>,
    /// 🪟️ The window whose panel authored this gesture. Mesh settings are DOCUMENT state, so nothing here is window-scoped; the tag only keeps the `{field, value}` convention spelled identically on every panel command.
    pub window_id: Option<String>,
}

/// 🚫️ A refusal carrying its localized notice code and the parameters the notice names.
pub fn refuse(code: &'static str, message: String, params: &[(&str, &str)]) -> Fault {
    params.iter().fold(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message), |fault, (name, value)| fault.with_param(*name, *value))
}

/// 🕸️ One whole-settings replacement: the analysis settings stay as they are, the meshing controls become `mesh`.
pub fn replace_mesh(doc: &ArtifactView<'_, Fem3dSnapshot>, mesh: FemMeshSettings) -> Emit<Fem3dMutation, NoConfigMutation> {
    Emit::mutations(vec![Fem3dMutation::UpdateAnalysisSettings(UpdateAnalysisSettings { settings: doc.snapshot.analysis.clone(), mesh: Some(mesh) })])
}

/// 🛡️ The settings, or the refusal that names the range they leave.
pub fn admitted(mesh: FemMeshSettings) -> Result<FemMeshSettings, Fault> {
    match mesh.violation() {
        Some(message) => Err(refuse("fem3d.mesh.invalid", message.clone(), &[("reason", message.as_str())])),
        None => Ok(mesh),
    }
}

fn number(field: &str, value: &str) -> Result<f64, Fault> {
    value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| refuse("fem3d.mesh.value", format!("'{value}' is not a number"), &[("field", field), ("value", value)]))
}

fn count(field: &str, value: &str) -> Result<u32, Fault> {
    value.trim().parse::<u32>().map_err(|_| refuse("fem3d.mesh.value", format!("'{value}' is not a whole number"), &[("field", field), ("value", value)]))
}

fn flag(field: &str, value: &str) -> Result<bool, Fault> {
    match value.trim() {
        "true" | "1" | "on" => Ok(true),
        "false" | "0" | "off" => Ok(false),
        _ => Err(refuse("fem3d.mesh.value", format!("'{value}' is not true or false"), &[("field", field), ("value", value)])),
    }
}

fn optional_number(field: &str, value: &str) -> Result<Option<f64>, Fault> {
    if matches!(value.trim(), "" | "none") { Ok(None) } else { number(field, value).map(Some) }
}

fn key<T>(field: &str, value: &str, parse: impl Fn(&str) -> Option<T>) -> Result<T, Fault> {
    parse(value.trim()).ok_or_else(|| refuse("fem3d.mesh.value", format!("'{value}' is not a valid {field}"), &[("field", field), ("value", value)]))
}

/// 🧮️ Applies ONE named mesh field, leaving the rest of the settings alone.
fn apply_field(settings: &mut FemMeshSettings, field: &str, value: &str) -> Result<(), Fault> {
    match field {
        "order" => settings.order = key(field, value, FemElementOrder::from_key)?,
        "size" => settings.size = optional_number(field, value)?,
        "minSize" => settings.min_size = number(field, value)?,
        "maxSize" => settings.max_size = number(field, value)?,
        "growthRate" => settings.growth_rate = number(field, value)?,
        "minAngle" => settings.min_angle = number(field, value)?,
        "maxElements" => settings.max_elements = count(field, value)? as usize,
        "smoothingIterations" => settings.smoothing_iterations = count(field, value)?,
        "singularities.mode" => settings.singularities.mode = key(field, value, FemSingularityMode::from_key)?,
        "singularities.cornerAngle" => settings.singularities.corner_angle = number(field, value)?,
        "singularities.sizeRatio" => settings.singularities.size_ratio = number(field, value)?,
        "singularities.radius" => settings.singularities.radius = optional_number(field, value)?,
        "singularities.pointLoads" => settings.singularities.point_loads = flag(field, value)?,
        "singularities.pointSupports" => settings.singularities.point_supports = flag(field, value)?,
        "adaptive.enabled" => settings.adaptive.enabled = flag(field, value)?,
        "adaptive.targetError" => settings.adaptive.target_error = number(field, value)?,
        "adaptive.maxIterations" => settings.adaptive.max_iterations = count(field, value)?,
        other => return Err(refuse("fem3d.mesh.field", format!("'{other}' is not a mesh setting"), &[("field", other)])),
    }
    Ok(())
}

/// 🕸️ Merges the payload onto the current meshing controls; an unchanged result emits nothing.
pub fn handle(payload: &SetMeshSettings, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let named = payload.field.as_deref().filter(|field| !field.is_empty());
    if named.is_none() && *payload == (SetMeshSettings { window_id: payload.window_id.clone(), ..SetMeshSettings::default() }) {
        return Err(Fault::from("fem3d.mesh.nothing"));
    }
    let current = doc.snapshot.mesh.clone().unwrap_or_default();
    let mut next = current.clone();
    if let Some(order) = &payload.order { next.order = key("order", order, FemElementOrder::from_key)?; }
    if let Some(mode) = &payload.singularity_mode { next.singularities.mode = key("singularities.mode", mode, FemSingularityMode::from_key)?; }
    if let Some(size) = payload.size { next.size = Some(size); }
    if payload.clear_size == Some(true) { next.size = None; }
    if let Some(radius) = payload.singularity_radius { next.singularities.radius = Some(radius); }
    if payload.clear_singularity_radius == Some(true) { next.singularities.radius = None; }
    next.min_size = payload.min_size.unwrap_or(next.min_size);
    next.max_size = payload.max_size.unwrap_or(next.max_size);
    next.growth_rate = payload.growth_rate.unwrap_or(next.growth_rate);
    next.min_angle = payload.min_angle.unwrap_or(next.min_angle);
    next.max_elements = payload.max_elements.map_or(next.max_elements, |count| count as usize);
    next.smoothing_iterations = payload.smoothing_iterations.unwrap_or(next.smoothing_iterations);
    next.singularities.corner_angle = payload.corner_angle.unwrap_or(next.singularities.corner_angle);
    next.singularities.size_ratio = payload.size_ratio.unwrap_or(next.singularities.size_ratio);
    next.singularities.point_loads = payload.point_loads.unwrap_or(next.singularities.point_loads);
    next.singularities.point_supports = payload.point_supports.unwrap_or(next.singularities.point_supports);
    next.adaptive.enabled = payload.adaptive_enabled.unwrap_or(next.adaptive.enabled);
    next.adaptive.target_error = payload.target_error.unwrap_or(next.adaptive.target_error);
    next.adaptive.max_iterations = payload.adaptive_iterations.unwrap_or(next.adaptive.max_iterations);
    if let Some(field) = named {
        apply_field(&mut next, field, payload.value.as_deref().unwrap_or_default())?;
    }
    let next = admitted(next)?;
    Ok(if next == current { Emit::default() } else { replace_mesh(doc, next) })
}
//#endregion 🔖️SetMeshSettings

//#region 🧪️Tests
//#endregion 🧪️Tests
