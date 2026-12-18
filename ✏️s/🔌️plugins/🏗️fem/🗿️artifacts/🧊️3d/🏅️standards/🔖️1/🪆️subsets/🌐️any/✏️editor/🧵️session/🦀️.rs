//! 🧵️ Mounted FEM3D visual publication on the shared bounded-job reactor.

use semio_s_fem_analyses_assembly::AssemblyCsrBuild;
use semio_s_fem_analyses_assembly::AssemblyJob;
use semio_s_fem_analyses_assembly::AssemblyJobConstruction;
use semio_s_fem_analyses_model::MountedAnalysisModel;
use semio_s_fem_analyses_model::MountedAnalysisSupport;
use semio_s_fem_analyses_model::MOUNTED_ANALYSIS_BACKING_BYTES;
use semio_s_fem_mesh::MeshBuild;
use semio_s_fem_mesh::MeshBuildStage;
use semio_s_fem_mesh::TriMesh2;
use semio_s_fem_mesh::MountedPlanarDomain;
use semio_s_fem_model::Dof;
use semio_s_fem_model::Element;
use semio_s_fem_static::Elements;
use semio_s_fem_model::Node;
use semio_s_fem_sparse::MountedScalarSlots;
use semio_s_fem_sparse_pcg::PcgJob;
use semio_s_fem_sparse_pcg::PcgJobConstruction;
use semio_s_fem_sparse_subspace::BlockEigenJob;
use semio_s_fem_sparse_subspace::BlockRight;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::load_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::rebinds_generation;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_framework::kernel::Effect;
use semio_framework::kernel::JobPlacement;
use semio_framework_job::Generation;
use semio_framework_job::OperationId;
use semio_framework_job::RevisionId;
use semio_framework_job::StepContext;
use semio_plugin::reactor::jobs::BoundedJob;
use semio_plugin::reactor::jobs::BoundedJobFactory;
use semio_plugin::reactor::jobs::IoRunControl;
use semio_plugin::reactor::jobs::JobStep;
use semio_plugin::reactor::jobs::SqliteSnapshotControl;
use semio_plugin::AppRenderOperationContext;
use semio_plugin::ArtifactView;
use semio_plugin::{PluginLifecycleStep, PluginLifecycleFailure};
use semio_framework_value::RetainedCloneGrant;
use semio_framework_value::RetainedCloneProgress;
use semio_framework_value::RetirementDemand;
use semio_framework_value::ValueError;
use semio_framework_value::ValueRefusalKind;
#[cfg(test)]
use semio_ui_scene::world3d_snapshot_with_page;
use semio_ui_scene::world3d_snapshot_recovery_close_step;
use semio_ui_scene::World3dSnapshotStore;
use semio_ui_scene::world3d_snapshot_recovery_pending;
use semio_ui_scene::WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY;
use semio_ui_scene::WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_MOUNTED_VISUAL_JOB_KIND;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::ACTIVE_CAPACITY;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::SHELL_CAPACITY;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::MAXIMUM_REGIONS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::MAXIMUM_NODES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::MAXIMUM_ELEMENTS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::MAXIMUM_SUPPORTS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::MAXIMUM_LOADS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::MAXIMUM_FIELDS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::STEP_CEILING_MS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::UNITS_PER_STEP;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::PREFLIGHT_UNITS_PER_OPPORTUNITY;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dResultRequest;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FAULT_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::JOB_TAG;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::JOB_COUNTER_MAXIMUM;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::INPUT_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_SOLVER_SCALAR_PAGE_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_SOLVER_INITIALIZED_PAGE_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_REGION_ORDER_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_ELEMENT_ORDER_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_PROCESS_BACKING_ITEMS;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_PROCESS_BACKING_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dBackingCredit;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dVisualState;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dVisualFreshness;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dVisualJobStage;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_VISUAL_PAGES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_VISUAL_LABEL_EN;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FEM3D_VISUAL_LABEL_DE;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSolverScalar;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSolverView;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dNumericalStage;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::PagedSlots;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::ChildEnd;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::session_pending;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::SESSION_CLOSE_COPY_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::SESSION_CLOSE_DEPTH;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::SESSION_CLOSE_RELEASE_BYTES;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::{Fem3dNumericalChild, Fem3dSolidMeshReport};
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dNumericalFailure;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dAdaptivePasses;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::FixedOrder;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::close_recovered_fem3d_backing;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::recovered_fem3d_backing_pending;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageCredit;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualLease;
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualJob;

#[path = "🧷️identity-and-recovery-slot/🦀️.rs"]
mod identity_and_recovery_slot;
use identity_and_recovery_slot::*;

#[path = "📌️surface-pin/🦀️.rs"]
mod surface_pin;
pub use surface_pin::Fem3dSurfaceStorePin;
use surface_pin::*;

#[path = "💼️mounted-state/🦀️.rs"]
mod mounted_state;
use mounted_state::*;

#[path = "📸️snapshot-preflight/🦀️.rs"]
mod snapshot_preflight;
use snapshot_preflight::*;

#[path = "🗃️registry/🦀️.rs"]
mod registry;
use registry::*;

#[path = "⚙️mounted-job/🦀️.rs"]
mod mounted_job;
use mounted_job::*;

#[path = "🚀️session-api/🦀️.rs"]
mod session_api;
pub use session_api::*;
use session_api::{identity_live, source_version, record_terminal, request_ui_refresh, RequestKey, PhysicalRequestSpec};
#[cfg(test)]
use session_api::{identity_version, request_key, resolve_request, prepare_result_demand, prepare_snapshot_admission, same_result_source, select_result_shell, physical_parts};

#[path = "🧹️recovery-and-close/🦀️.rs"]
mod recovery_and_close;
pub use recovery_and_close::*;
use recovery_and_close::merge_close_demand;

//#region 🧪️Laws
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Laws

impl semio_s_fem_app_surface::FemMountedWorker for Identity {
    fn shared_work_identity(self, revision: [u8; 32]) -> semio_framework_tool_run::shared_work::SharedWorkIdentity {
        semio_framework_tool_run::shared_work::SharedWorkIdentity { app_instance_id: self.app_instance_id, base_revision: revision, generation: self.generation.0, worker_id: self.job }
    }
}
type MountedToolSubscription = semio_s_fem_app_surface::MountedToolSubscription<Identity>;
pub use semio_s_fem_app_surface::FemAnalysisToolJob;

/// 🏷️ Identity of the mounted FEM analysis ToolRun observer.
pub const FEM3D_ANALYSIS_TOOL_ID: &str = "fem3d.analysis";

/// 🧭️ Declares the read-only observer of the selected Results analysis.
pub fn fem3d_analysis_tool_definition(results_kind: &str) -> semio_plugin::ToolDefinition {
    use semio_framework_tool_run::{JobKindId, ToolRunDefinition, ToolRunReceivingLimits, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunTraceKind};
    let stages = [("preparing", "Preparing", "Vorbereiten"), ("meshing", "Meshing", "Vernetzen"), ("assembling", "Assembling", "Assemblieren"), ("stiffness", "Building stiffness", "Steifigkeit aufbauen"), ("statics", "Solving", "Lösen"), ("modes", "Eigenvalues", "Eigenwerte"), ("validation", "Validating", "Prüfen"), ("adaptation", "Refining", "Verfeinern"), ("visual", "Publishing results", "Ergebnisse veröffentlichen"), ("complete", "Complete", "Abgeschlossen")];
    let run = ToolRunDefinition {
        receiving: ToolRunReceivingLimits::REPORTS,
        mutating: false,
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: semio_plugin::LocalizedLabel::native("steps", "Schritte"),
        stages: stages.into_iter().map(|(id, en, de)| ToolRunStageDefinition { id: id.into(), label: semio_plugin::LocalizedLabel::native(en, de) }).collect(),
        counters: Vec::new(), reasons: Vec::new(), trace: ToolRunTraceKind::None,
        run_job: JobKindId::new("semio.fem3d.analysis-observer"), revalidate_job: None,
        settings: ToolRunSettingsReads { config: Vec::new(), window_config: [(results_kind.to_owned(), vec!["/resultSourceId".into(), "/resultMode".into(), "/resultModeIndex".into()])].into_iter().collect() },
        windows: vec![results_kind.into()], member: None,
    };
    semio_plugin::ToolDefinition { id: FEM3D_ANALYSIS_TOOL_ID.into(), label: semio_plugin::LocalizedLabel::native("Analysis", "Analyse"), icon_id: "activity".into(), keys: None, run: Some(run) }
}

/// 🤝️ Admits one ToolRun observer onto the selected original Results worker.
pub fn admit_tool_run_subscription(run: semio_framework_tool_run::ToolRunIdentity, window: semio_plugin::WindowConfigAuthorityIdentity, port: &semio_plugin::ToolRunJobPort, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    MOUNTED.with(|registry| registry.borrow_mut().admit_tool_subscription(run, window, port, cx))
}

/// 📏️ Quotes the next retained frontier for the same ToolRun observer.
pub fn tool_run_subscription_close_demand(run: semio_framework_tool_run::ToolRunIdentity, body: usize) -> Result<RetirementDemand, ValueError> {
    MOUNTED.with(|registry| registry.borrow().tool_subscription_close_demand(run, body))
}

/// ♻️ Returns a ToolRun observer and its exact worker claim under the original close turn.
pub fn release_tool_run_subscription(run: semio_framework_tool_run::ToolRunIdentity, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    cx.with_original_retirement(|cx| MOUNTED.with(|registry| registry.borrow_mut().release_tool_subscription(run, cx)))
}
