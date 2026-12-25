//! 🕸️ Fem3d play app command — `set-mesh-settings`: patches any subset of the document's meshing controls (order, sizes, grading, quality, budget, singularities, adaptivity) and keeps the rest; both element orders (linear Tet4, quadratic Tet10) are admitted.
//!
//! The typed fields serve scripts and the DSL; the `{field, value}` pair serves a persistent panel control, because the host merges a control's own scalar under the single key `value`. `field` names a setting as the schema does, with a dot for the nested records (`singularities.mode`).

use semio_s_artifact_fem_3d_analysis::standards::v1::subsets::any::schema::mutations::change_mesh_settings::{ChangeMeshSettings, Fem3dMeshSettingsPatch, Fem3dMeshSingularityPatch, Fem3dMeshAdaptivePatch};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemElementOrder, FemMeshSettings, FemMeshSize, FemSingularityMode};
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
    pub singular_reach: Option<f64>,
    pub pass_growth: Option<f64>,
    pub field: Option<String>,
    pub value: Option<String>,
    /// 🪟️ The window whose panel authored this gesture. Mesh settings are DOCUMENT state, so nothing here is window-scoped; the tag only keeps the `{field, value}` convention spelled identically on every panel command.
    pub window_id: Option<String>,
}

/// 🚫️ A refusal carrying its localized notice code and the parameters the notice names.
pub fn refuse(code: &'static str, message: String, params: &[(&str, &str)]) -> Fault {
    params.iter().fold(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message), |fault, (name, value)| fault.with_param(*name, *value))
}

/// 🛡️ The mesh size row, or the refusal that names why it is inadmissible.
pub fn admitted_size(size: FemMeshSize) -> Result<FemMeshSize, Fault> {
    match size.violation() {
        Some(message) => Err(refuse("fem3d.mesh.invalid", message.clone(), &[("reason", message.as_str())])),
        None => Ok(size),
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
fn apply_field(patch: &mut Fem3dMeshSettingsPatch, singularities: &mut Fem3dMeshSingularityPatch, adaptive: &mut Fem3dMeshAdaptivePatch, field: &str, value: &str) -> Result<(), Fault> {
    match field {
        "order" => patch.order = Some(key(field, value, FemElementOrder::from_key)?),
        "size" => {
            patch.size = optional_number(field, value)?;
            patch.clear_size = patch.size.is_none();
        }
        "minSize" => patch.min_size = Some(number(field, value)?),
        "maxSize" => patch.max_size = Some(number(field, value)?),
        "growthRate" => patch.growth_rate = Some(number(field, value)?),
        "minAngle" => patch.min_angle = Some(number(field, value)?),
        "maxElements" => patch.max_elements = Some(count(field, value)? as usize),
        "smoothingIterations" => patch.smoothing_iterations = Some(count(field, value)?),
        "singularities.mode" => singularities.mode = Some(key(field, value, FemSingularityMode::from_key)?),
        "singularities.cornerAngle" => singularities.corner_angle = Some(number(field, value)?),
        "singularities.sizeRatio" => singularities.size_ratio = Some(number(field, value)?),
        "singularities.radius" => {
            singularities.radius = optional_number(field, value)?;
            singularities.clear_radius = singularities.radius.is_none();
        }
        "singularities.pointLoads" => singularities.point_loads = Some(flag(field, value)?),
        "singularities.pointSupports" => singularities.point_supports = Some(flag(field, value)?),
        "adaptive.enabled" => adaptive.enabled = Some(flag(field, value)?),
        "adaptive.targetError" => adaptive.target_error = Some(number(field, value)?),
        "adaptive.maxIterations" => adaptive.max_iterations = Some(count(field, value)?),
        "adaptive.singularReach" => adaptive.singular_reach = Some(number(field, value)?),
        "adaptive.passGrowth" => adaptive.pass_growth = Some(number(field, value)?),
        other => return Err(refuse("fem3d.mesh.field", format!("'{other}' is not a mesh setting"), &[("field", other)])),
    }
    Ok(())
}

/// 🕸️ Emits the authored meshing controls after validating them against the current document.
pub fn handle(payload: &SetMeshSettings, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let named = payload.field.as_deref().filter(|field| !field.is_empty());
    if named.is_none() && *payload == (SetMeshSettings { window_id: payload.window_id.clone(), ..SetMeshSettings::default() }) {
        return Err(refuse("fem3d.mesh.nothing", "no mesh setting was given".to_string(), &[]));
    }
    let clear_size = payload.clear_size == Some(true);
    let clear_radius = payload.clear_singularity_radius == Some(true);
    let mut patch = Fem3dMeshSettingsPatch {
        order: payload.order.as_deref().map(|value| key("order", value, FemElementOrder::from_key)).transpose()?,
        size: payload.size.filter(|_| !clear_size),
        clear_size,
        min_size: payload.min_size,
        max_size: payload.max_size,
        growth_rate: payload.growth_rate,
        min_angle: payload.min_angle,
        max_elements: payload.max_elements.map(|count| count as usize),
        smoothing_iterations: payload.smoothing_iterations,
        singularities: None,
        adaptive: None,
    };
    let mut singularities = Fem3dMeshSingularityPatch {
        mode: payload.singularity_mode.as_deref().map(|value| key("singularities.mode", value, FemSingularityMode::from_key)).transpose()?,
        corner_angle: payload.corner_angle,
        size_ratio: payload.size_ratio,
        radius: payload.singularity_radius.filter(|_| !clear_radius),
        clear_radius,
        point_loads: payload.point_loads,
        point_supports: payload.point_supports,
    };
    let mut adaptive = Fem3dMeshAdaptivePatch {
        enabled: payload.adaptive_enabled,
        target_error: payload.target_error,
        max_iterations: payload.adaptive_iterations,
        singular_reach: payload.singular_reach,
        pass_growth: payload.pass_growth,
    };
    if let Some(field) = named {
        let value = payload.value.as_deref().unwrap_or_default();
        if let Some(range) = value.trim().parse::<f64>().ok().and_then(|number| semio_s_fem_app_surface::mesh_panel_spec::mesh_range_violation(field, number)) {
            return Err(refuse("fem3d.mesh.range", format!("'{value}' is outside {range} for '{field}'"), &[("field", field), ("value", value), ("range", range.as_str())]));
        }
        apply_field(&mut patch, &mut singularities, &mut adaptive, field, value)?;
    }
    patch.singularities = (singularities != Fem3dMeshSingularityPatch::default()).then_some(singularities);
    patch.adaptive = (adaptive != Fem3dMeshAdaptivePatch::default()).then_some(adaptive);

    let defaults = FemMeshSettings::default();
    let current = doc.snapshot.mesh.as_ref().unwrap_or(&defaults);
    let next = patch.candidate(current).map_err(|message| refuse("fem3d.mesh.invalid", message.clone(), &[("reason", &message)]))?;
    Ok(if next == *current { Emit::default() } else { Emit::mutations(vec![Fem3dMutation::ChangeMeshSettings(ChangeMeshSettings { patch })]) })
}
//#endregion 🔖️SetMeshSettings

//#region 🧪️Tests
//#endregion 🧪️Tests
