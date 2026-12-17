//! 🕸️ Fem2d play app panel — `mesh`: every meshing control of the document as an editable, schema-ranged row, the local mesh size list and the mesh-quality readout of the live session.
//!
//! The rows are built by the shared builder of `semio_s_fem_app_surface`; this module maps the 2D snapshot and the session's mesh reports into its plain views and mints the 2D controller's actions.
//!
//! 🔗️ Rows bind `setMeshSettings`, `patchMeshSize`, `addMeshSize` and `removeMeshSize`; the solver rows live in the results panel next to the other analysis settings.

use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::fem2d_action;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemAnalysisSettings;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshSettings;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshTarget;
use semio_s_fem_app_surface::render_mesh_panel;
use semio_s_fem_app_surface::FemMeshLabels;
use semio_s_fem_app_surface::MeshPanelContext;
use semio_s_fem_app_surface::AdaptiveHistoryView;
use semio_s_fem_app_surface::MeshPanelModel;
use semio_s_fem_app_surface::MeshReportView;
use semio_s_fem_app_surface::MeshSettingsView;
use semio_s_fem_app_surface::MeshSizeView;
use semio_s_fem_app_surface::MeshTargetChoices;
use semio_s_fem_app_surface::MeshTargetKind;
use semio_s_fem_app_surface::SolverSettingsView;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::BuiltNode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const PANEL_TAB_ID: &str = "fem2d.panel.mesh";
pub const BODY_KEY: &str = "fem2d.play.mesh-panel";
pub const ROOT: &str = "fem2d-play-mesh";

/// 🕸️ The command every mesh setting row binds, 📏️ the three the local size list binds, 🧮️ the one every solver row binds.
pub const MESH_ACTION: &str = "setMeshSettings";
pub const PATCH_SIZE_ACTION: &str = "patchMeshSize";
pub const ADD_SIZE_ACTION: &str = "addMeshSize";
pub const REMOVE_SIZE_ACTION: &str = "removeMeshSize";
pub const ANALYSIS_ACTION: &str = "setAnalysisSettings";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(PANEL_TAB_ID.into()), label: LocalizedLabel::native("Mesh", "Netz"), group: PanelGroup::Settings, body_key: Some(BODY_KEY.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Model
fn settings_view(settings: &FemMeshSettings) -> MeshSettingsView {
    MeshSettingsView {
        order: settings.order.key().to_owned(),
        size: settings.size,
        min_size: settings.min_size,
        max_size: settings.max_size,
        growth_rate: settings.growth_rate,
        min_angle: settings.min_angle,
        max_elements: settings.max_elements,
        smoothing_iterations: settings.smoothing_iterations,
        singularity_mode: settings.singularities.mode.key().to_owned(),
        corner_angle: settings.singularities.corner_angle,
        size_ratio: settings.singularities.size_ratio,
        singularity_radius: settings.singularities.radius,
        point_loads: settings.singularities.point_loads,
        point_supports: settings.singularities.point_supports,
        adaptive_enabled: settings.adaptive.enabled,
        target_error: settings.adaptive.target_error,
        adaptive_iterations: settings.adaptive.max_iterations,
        singular_reach: settings.adaptive.singular_reach,
        pass_growth: settings.adaptive.pass_growth,
    }
}

fn size_views(settings: &FemMeshSettings) -> Vec<MeshSizeView> {
    settings
        .sizes
        .iter()
        .map(|size| {
            let (kind, target_id, at) = match size.target.as_ref() {
                FemMeshTarget::Node { id } => (MeshTargetKind::Node, id.clone(), Vec::new()),
                FemMeshTarget::Element { id } => (MeshTargetKind::Element, id.clone(), Vec::new()),
                FemMeshTarget::Region { id } => (MeshTargetKind::Region, id.clone(), Vec::new()),
                FemMeshTarget::Point { at } => (MeshTargetKind::Point, String::new(), at.to_vec()),
            };
            MeshSizeView { id: size.id.clone(), kind, target_id, at, size: size.size, radius: size.radius }
        })
        .collect()
}

fn targets(doc: &Fem2dSnapshot) -> Vec<MeshTargetChoices> {
    vec![
        MeshTargetChoices { kind: MeshTargetKind::Node, options: doc.nodes.iter().map(|node| (node.id.as_str().to_owned(), node.id.as_str().to_owned())).collect() },
        MeshTargetChoices { kind: MeshTargetKind::Element, options: doc.elements.iter().map(|element| (element_id(element).to_string(), element_id(element).to_string())).collect() },
        MeshTargetChoices { kind: MeshTargetKind::Region, options: doc.regions.iter().map(|region| (region.id.clone(), region.name.clone())).collect() },
        MeshTargetChoices { kind: MeshTargetKind::Point, options: Vec::new() },
    ]
}

/// 📊️ The plain data of the mesh panel for one document and the session's mesh reports.
pub fn model(doc: &Fem2dSnapshot, reports: Vec<MeshReportView>) -> MeshPanelModel {
    model_with_adaptive(doc, reports, None)
}

/// 🪜️ [`model`] with the error history of the adaptive loop, whose last pass also fills the ZZ row of every report.
pub fn model_with_adaptive(doc: &Fem2dSnapshot, mut reports: Vec<MeshReportView>, adaptive: Option<AdaptiveHistoryView>) -> MeshPanelModel {
    if let Some(error) = adaptive.as_ref().and_then(AdaptiveHistoryView::last_percent) {
        reports.iter_mut().for_each(|report| report.error_estimate = Some(error));
    }
    let settings = doc.mesh.clone().unwrap_or_default();
    MeshPanelModel { settings: settings_view(&settings), orders: vec!["linear", "quadratic"], violation: settings.violation(), sizes: size_views(&settings), targets: targets(doc), default_size: if settings.violation().is_none() { doc.inherited_mesh_size() } else { settings.size.unwrap_or(0.25) }, point_dimension: 2, reports, adaptive }
}

/// 🧮️ The solver settings of the document with every default resolved, plus the 2D plane formulation.
pub fn solver_view(analysis: &FemAnalysisSettings) -> SolverSettingsView {
    SolverSettingsView {
        solver: analysis.solver().key().to_owned(),
        tolerance: analysis.tolerance(),
        max_iterations: analysis.max_iterations(),
        preconditioner: analysis.preconditioner().key().to_owned(),
        residual_limit: analysis.residual_limit(),
        eigen_tolerance: analysis.eigen_tolerance(),
        eigen_max_iterations: analysis.eigen_max_iterations(),
        formulation: Some(analysis.formulation().key().to_owned()),
    }
}
//#endregion 🔖️Model

//#region 🔖️Render
/// 🎛️ Mints one fem2d-controller action for a control binding of the shared builder.
pub fn mint(action: &str, args: semio_plugin::UiValue) -> UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    fem2d_action(action, Some(args))
}

/// 🕸️ Renders the panel: settings, singularities, adaptive refinement, the local size list and the quality readout.
pub fn render(doc: &Fem2dSnapshot, reports: Vec<MeshReportView>, labels: &FemMeshLabels) -> UiAssemblyResult<BuiltNode> {
    render_with_adaptive(doc, reports, None, labels)
}

/// 🪜️ [`render`] with the error history of the adaptive loop.
pub fn render_with_adaptive(doc: &Fem2dSnapshot, reports: Vec<MeshReportView>, adaptive: Option<AdaptiveHistoryView>, labels: &FemMeshLabels) -> UiAssemblyResult<BuiltNode> {
    render_mesh_panel(&MeshPanelContext { prefix: ROOT, labels, mint: &mint, window_id: None }, &model_with_adaptive(doc, reports, adaptive))
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
