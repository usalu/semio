//! 🧮️ Fem2d play app command — `set-analysis-settings`: a partial update of the analysis settings; the staged form sends typed optional fields, a results-panel control sends `{field, value}`.

use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_analysis::standards::v1::subsets::any::schema::mutations::change_analysis_settings::ChangeAnalysisSettings;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dAnalysisPatch;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemFormulation, FemPreconditioner, FemSolver};
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-analysis-settings")]
pub struct SetAnalysisSettings {
    pub modal_count: Option<u32>,
    pub buckling_count: Option<u32>,
    pub deformation_scale: Option<f64>,
    pub solver: Option<String>,
    pub preconditioner: Option<String>,
    pub tolerance: Option<f64>,
    pub max_iterations: Option<u32>,
    pub residual_limit: Option<f64>,
    pub eigen_tolerance: Option<f64>,
    pub eigen_max_iterations: Option<u32>,
    pub formulation: Option<String>,
    pub field: Option<String>,
    pub value: Option<String>,
    /// 🪟️ The results window whose Analysis section authored this gesture. Analysis settings are
    /// DOCUMENT state, so nothing here is window-scoped — the tag is carried only so the one
    /// `{field, value}` convention is spelled identically on all three panel commands.
    pub window_id: Option<String>,
}

fn invalid(field: &str, value: &str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem2d.analysis.value"), format!("'{value}' is not a valid {field}")).with_param("field", field).with_param("value", value)
}

fn number(field: &str, value: &str) -> Result<f64, Fault> {
    value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| invalid(field, value))
}

fn count(field: &str, value: &str) -> Result<usize, Fault> {
    number(field, value).map(|number| number.max(0.0) as usize)
}

fn solver(value: &str) -> Result<FemSolver, Fault> {
    FemSolver::from_key(value.trim()).ok_or_else(|| invalid("solver", value))
}

fn preconditioner(value: &str) -> Result<FemPreconditioner, Fault> {
    FemPreconditioner::from_key(value.trim()).ok_or_else(|| invalid("preconditioner", value))
}

fn formulation(value: &str) -> Result<FemFormulation, Fault> {
    FemFormulation::from_key(value.trim()).ok_or_else(|| invalid("formulation", value))
}

/// 🧮️ Applies ONE named analysis field, leaving the rest of the settings alone.
fn apply_field(patch: &mut Fem2dAnalysisPatch, field: &str, value: &str) -> Result<(), Fault> {
    match field {
        "modalCount" => patch.modal_count = Some(count(field, value)?),
        "bucklingCount" => patch.buckling_count = Some(count(field, value)?),
        "deformationScale" => patch.deformation_scale = Some(number(field, value)?),
        "solver" => patch.solver = Some(solver(value)?),
        "preconditioner" => patch.preconditioner = Some(preconditioner(value)?),
        "tolerance" => patch.tolerance = Some(number(field, value)?),
        "maxIterations" => patch.max_iterations = Some(count(field, value)?),
        "residualLimit" => patch.residual_limit = Some(number(field, value)?),
        "eigenTolerance" => patch.eigen_tolerance = Some(number(field, value)?),
        "eigenMaxIterations" => patch.eigen_max_iterations = Some(count(field, value)?),
        "formulation" => patch.formulation = Some(formulation(value)?),
        other => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem2d.analysis.field"), format!("'{other}' is not an analysis field")).with_param("field", other)),
    }
    Ok(())
}

/// ⚙️ Emits one sparse change of the supplied analysis settings.
pub fn handle(payload: &SetAnalysisSettings, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let named = payload.field.as_deref().filter(|field| !field.is_empty());
    if named.is_none() && *payload == (SetAnalysisSettings { field: payload.field.clone(), value: payload.value.clone(), window_id: payload.window_id.clone(), ..Default::default() }) {
        return Err(Fault::from("fem2d.analysis.nothing"));
    }
    let mut patch = Fem2dAnalysisPatch {
        modal_count: payload.modal_count.map(|value| value as usize),
        buckling_count: payload.buckling_count.map(|value| value as usize),
        deformation_scale: payload.deformation_scale,
        solver: payload.solver.as_deref().map(solver).transpose()?,
        preconditioner: payload.preconditioner.as_deref().map(preconditioner).transpose()?,
        tolerance: payload.tolerance,
        max_iterations: payload.max_iterations.map(|value| value as usize),
        residual_limit: payload.residual_limit,
        eigen_tolerance: payload.eigen_tolerance,
        eigen_max_iterations: payload.eigen_max_iterations.map(|value| value as usize),
        formulation: payload.formulation.as_deref().map(formulation).transpose()?,
    };
    if let Some(field) = named {
        apply_field(&mut patch, field, payload.value.as_deref().unwrap_or_default())?;
    }
    let current = &doc.snapshot.analysis;
    Ok(if patch.applied(current) == *current { Emit::default() } else { Emit::mutations(vec![Fem2dMutation::ChangeAnalysisSettings(ChangeAnalysisSettings { patch })]) })
}
