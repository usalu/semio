//! 📜️ (`📋️tool-run-contract.md` §2.4, §3.7). The manifest carries its [`ToolRunDefinition`]; the framework
//! 🪣️ Edit-mode tool — Fill: a whole-document generator declared as a framework tool run
//! injects start/pause/resume/step/abort/finalize/dismiss, owns the provisional placements in its ledger and
//! publishes them as one edit on finalize. This module declares the definition, the count measure (shared
//! configuration the driver watches) and builds the run and revalidate jobs.

use semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_FILL_TOOL_ID;
use semio_s_artifact_puzzle_3d_editor_config::Puzzle3dConfig;
use semio_s_artifact_puzzle_3d_editor_config::Puzzle3dRuntime;
use semio_s_artifact_puzzle_3d_precompute_fill::fill_run_placements;
use semio_s_artifact_puzzle_3d_precompute_fill::FillPreparationRoots;
use semio_s_artifact_puzzle_3d_precompute_fill::FillRevalidateJob;
use semio_s_artifact_puzzle_3d_precompute_fill::FillRunJob;
use semio_s_artifact_puzzle_3d_precompute_fill::FillRunPlacement;
use semio_s_artifact_puzzle_3d_precompute_fill::FILL_RUN_OPS_PER_PLACEMENT;
use semio_s_artifact_puzzle_3d_precompute_geometry::collision_body_from_buffers;
use semio_s_artifact_puzzle_3d_precompute_geometry::CollisionBody;
use semio_s_artifact_puzzle_3d_precompute::brush_mesh_digest;
use semio_s_artifact_puzzle_3d_precompute::shared_brush_mesh;
use semio_s_artifact_puzzle_3d_editor_terminology::puzzle3d_fill_run_counters;
use semio_s_artifact_puzzle_3d_editor_terminology::puzzle3d_fill_run_reasons;
use semio_s_artifact_puzzle_3d_editor_terminology::puzzle3d_fill_run_stages;
use semio_s_artifact_puzzle_3d_editor_terminology::puzzle3d_fill_run_unit;
use semio_s_artifact_puzzle_3d_editor_terminology::Puzzle3dLabels;
use {semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_action, semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_distribution_group, semio_s_artifact_puzzle_3d_editor_session::puzzle3d_fallback_mesh_buffers, semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_scene_snapshot_from_document, semio_s_artifact_puzzle_3d_editor_session::scene_config, semio_s_artifact_puzzle_3d_editor_session::Puzzle3dEditor, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dScene, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_FALLBACK_MESH_KIND};
use semio_s_artifact_puzzle_3d_model::FillRunCheckpoint;
use semio_s_artifact_puzzle_3d_model::SceneConfig;
use semio_framework_job::allocate_operation_id;
use semio_framework_job::Generation;
use semio_framework_job::InteractiveJob;
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_job::Operation;
use semio_framework_job::RevisionId;
use semio_framework_job::StepContext;
use semio_plugin::ActionDescriptor;
use semio_plugin::EditorApp;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJobPurpose;
use semio_plugin::ToolRunJobRequest;
use semio_plugin::ToolRunRetargetableJob;
use semio_plugin::ToolRunPollView;
use semio_plugin::WindowMeasure;
use semio_framework_tool_run::JobKindId;
use semio_framework_tool_run::ToolRunDefinition;
use semio_framework_tool_run::ToolRunIdentity;
use semio_framework_tool_run::ToolRunRebasePolicy;
use semio_framework_tool_run::ToolRunReconfigurePolicy;
use semio_framework_tool_run::ToolRunSettingsReads;
use semio_framework_tool_run::ToolRunTraceKind;
use semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID;
use semio_framework_tool_run::TOOL_RUN_ARG_GENERATION;
use semio_framework_tool_run::TOOL_RUN_ARG_RUN_ID;
use std::collections::HashMap;
use std::sync::Arc;

//#region 🔖️Constants

/// 🧵️ `ToolRunDefinition.runJob` of the fill tool.
pub const RUN_JOB_KIND: &str = "s.puzzle.puzzle3d.fill.run";
/// 🔍️ `ToolRunDefinition.revalidateJob` of the fill tool.
pub const REVALIDATE_JOB_KIND: &str = "s.puzzle.puzzle3d.fill.revalidate";
/// 🎚️ `ToolRunDefinition.settings.config`: the `Puzzle3dConfig` fields a fill job reads — the count it plans
/// toward and the contact tolerance and kind weights its inputs digest. A camera move or any other publication
/// leaves them unchanged and never reconfigures a run.
pub const RUN_SETTINGS_CONFIG: [&str; 4] = ["/fillCount", "/contactTolerance", "/objectKindWeights", "/vortexKindWeights"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::puzzle3d::create_puzzle3d_app`.
pub fn definition(label: LocalizedLabel) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition()), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(PUZZLE3D_FILL_TOOL_ID, label, "paint-bucket")) }
}

/// ⏯️ A mutating `instance3d` run: provisional placements rebase by revalidation at finalize, and a count
/// change retargets the resident run in place (a raise continues its sequence, a lower retracts its tail).
pub fn run_definition() -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: true,
        finalization: Default::default(),
        surface: Default::default(),
        rebase: ToolRunRebasePolicy::Revalidate,
        reconfigure: ToolRunReconfigurePolicy::Resume,
        unit: puzzle3d_fill_run_unit(),
        stages: puzzle3d_fill_run_stages(),
        counters: puzzle3d_fill_run_counters(),
        reasons: puzzle3d_fill_run_reasons(),
        trace: ToolRunTraceKind::Instance3d,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: Some(JobKindId::new(REVALIDATE_JOB_KIND)),
        settings: ToolRunSettingsReads { config: RUN_SETTINGS_CONFIG.iter().map(|pointer| pointer.to_string()).collect(), ..ToolRunSettingsReads::default() },
        windows: Vec::new(),
        member: None,
    }
}

/// 🔢️ Fill-count entry — the fill tool's core parameter (`setFillCount` reads `count`-or-`value`, so a
/// numeric measure's `{value}` payload preserves the action semantics). `max: None` is the product
/// decision: the planner plans toward whatever the user types, and a document that cannot hold that many
/// says so as a visible stall step. Changing it during a run reconfigures the run.
pub fn count_measure(envelope: &Puzzle3dScene, labels: &Puzzle3dLabels, tool_run: Option<ToolRunPollView<'_>>) -> WindowMeasure {
    WindowMeasure::Number {
        id: "puzzle3d-fill-count".into(),
        label: Some(labels.count.into()),
        value: envelope.runtime.fill_count as f64,
        min: Some(0.0),
        max: None,
        step: Some(1.0),
        ready: None,
        loading: live_fill_run(tool_run).map(|_| true),
        waiting: None,
        disabled: None,
        on_change: puzzle3d_action("setFillCount", None),
    }
}

/// 🛠️ Fill tool measures — count entry and the nested distribution tree. Progress, status and every run
/// control are the framework ToolRun panel's.
pub fn measures(envelope: &Puzzle3dScene, labels: &Puzzle3dLabels, tool_run: Option<ToolRunPollView<'_>>) -> Vec<WindowMeasure> {
    vec![count_measure(envelope, labels, tool_run), puzzle3d_distribution_group(envelope, labels, Some(true))]
}

/// 🏃️ The fill run of this document instance while it is not terminal.
pub fn live_fill_run(tool_run: Option<ToolRunPollView<'_>>) -> Option<ToolRunPollView<'_>> {
    tool_run.filter(|run| run.tool_id == PUZZLE3D_FILL_TOOL_ID && !run.state.is_terminal())
}

/// 🛑️ `toolRunAbort` bound to the live fill run's current identity, or `None` without one.
pub fn abort_action(tool_run: Option<ToolRunPollView<'_>>) -> Option<ActionDescriptor> {
    let run = live_fill_run(tool_run)?;
    Some(puzzle3d_action(TOOL_RUN_ABORT_ACTION_ID, Some(semio_framework_pack_json::object([(TOOL_RUN_ARG_RUN_ID.to_string(), run.identity.id.run.to_string().into()), (TOOL_RUN_ARG_GENERATION.to_string(), u64::from(run.identity.generation).into())]))))
}
//#endregion 🔖️Definition

//#region 🔖️Jobs
/// 🧵️ Builds the fill run (`Run`) or finalize revalidation (`Revalidate`) job for the framework ledger as a
/// retargetable job; `None` for any other tool.
pub fn build_run_job<A: Puzzle3dEditor>(request: ToolRunJobRequest<'_, EditorApp<A>>) -> Result<Option<Box<dyn ToolRunRetargetableJob<Puzzle3dConfig, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot, semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation>>>, Fault> {
    Ok(fill_run_job(request)?.map(|job| Box::new(job) as Box<dyn ToolRunRetargetableJob<Puzzle3dConfig, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot, semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation>>))
}

/// 🪣️ The unboxed job behind [`build_run_job`]. Revalidated placements take their trace keys from the run's
/// allocator.
pub fn fill_run_job<A: Puzzle3dEditor>(request: ToolRunJobRequest<'_, EditorApp<A>>) -> Result<Option<Puzzle3dFillToolRunJob>, Fault> {
    if request.tool_id != PUZZLE3D_FILL_TOOL_ID {
        return Ok(None);
    }
    let config = request.config.as_ref();
    let runtime = Puzzle3dRuntime { fill_count: config.fill_count, contact_tolerance: config.contact_tolerance, object_kind_weights: config.object_kind_weights.clone(), vortex_kind_weights: config.vortex_kind_weights.clone(), ..Puzzle3dRuntime::default() };
    let envelope = Puzzle3dScene { scene_snapshot: puzzle3d_scene_snapshot_from_document(request.snapshot.typed()), runtime, active_utility: PUZZLE3D_FILL_TOOL_ID.into() };
    let scene = scene_config(&envelope).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("puzzle3d.fill.scene-unavailable"), "the fill run's document builds no engine scene"))?;
    let lane = semio_s_artifact_puzzle_3d_editor_session::mesh_lane(&envelope.scene_snapshot);
    let target = match request.purpose {
        ToolRunJobPurpose::Run => FillToolRunTarget::Run { requested: config.fill_count as usize, checkpoint: request.checkpoint.and_then(FillRunCheckpoint::decode), provisional: request.provisional.len() as u32 },
        ToolRunJobPurpose::Revalidate => {
            let keys = request.trace_keys.allocate(request.provisional.len() as u64 / u64::from(FILL_RUN_OPS_PER_PLACEMENT));
            FillToolRunTarget::Revalidate(fill_run_placements(request.provisional, &lane, keys.start).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("puzzle3d.fill.provisional-unreadable"), "the fill run's provisional ops do not decode to whole placements"))?)
        }
    };
    Ok(Some(Puzzle3dFillToolRunJob::new(request.identity, scene, lane, target, FillRunInputs::of(config))))
}

/// 🧮️ The config a fill run's `inputs` digest reads besides the count: a reconfigure that changes any of them
/// cannot continue the same sequence.
#[derive(Clone, Debug, PartialEq)]
struct FillRunInputs {
    contact_tolerance: u64,
    object_kind_weights: Vec<(String, u64)>,
    vortex_kind_weights: Vec<(String, u64)>,
}

impl FillRunInputs {
    fn of(config: &Puzzle3dConfig) -> Self {
        let weights = |weights: &HashMap<String, f64>| {
            let mut sorted: Vec<(String, u64)> = weights.iter().map(|(kind, weight)| (kind.clone(), weight.to_bits())).collect();
            sorted.sort_unstable();
            sorted
        };
        Self { contact_tolerance: config.contact_tolerance.to_bits(), object_kind_weights: weights(&config.object_kind_weights), vortex_kind_weights: weights(&config.vortex_kind_weights) }
    }
}

/// 🎯️ What a prepared fill tool run job becomes.
enum FillToolRunTarget {
    Run { requested: usize, checkpoint: Option<FillRunCheckpoint>, provisional: u32 },
    Revalidate(Vec<FillRunPlacement>),
}

/// 🥽️ The bounded collision mesh preparation of a fill tool run job: one mesh identity per unit, real
/// geometry from the process-wide derived mesh store or the built-in box's own geometry, digested together with the
/// base revision, contact tolerance, seed and weights into the run's `inputs`.
struct FillToolRunPreparation {
    identity: ToolRunIdentity,
    scene: SceneConfig,
    lane: Vec<String>,
    cursor: usize,
    meshes: semio_s_artifact_puzzle_3d_precompute_fill::FillMeshMap,
    fallback: Option<CollisionBody>,
    digest: Vec<u8>,
    target: FillToolRunTarget,
}

enum FillToolRunPhase {
    Preparing(Box<FillToolRunPreparation>),
    Run(Box<FillRunJob>),
    Revalidate(Box<FillRevalidateJob>),
    Closed,
}

/// ⏯️ The fill tool's run and revalidate job as the framework ledger steps it: bounded mesh preparation,
/// then the planner run (fresh, replaying to its checkpoint, or restarting over the ledger's provisional ops)
/// or the finalize revalidation.
pub struct Puzzle3dFillToolRunJob {
    phase: FillToolRunPhase,
    inputs: FillRunInputs,
}

impl Puzzle3dFillToolRunJob {
    fn new(identity: ToolRunIdentity, scene: SceneConfig, lane: Vec<String>, target: FillToolRunTarget, inputs: FillRunInputs) -> Self {
        let mut digest = Vec::with_capacity(128);
        digest.extend_from_slice(&identity.base_revision);
        digest.extend_from_slice(&scene.contact_tolerance.to_bits().to_le_bytes());
        digest.extend_from_slice(&scene.seed.to_le_bytes());
        for (kind, weight) in scene.weights.object_weights.iter().chain(scene.weights.vortex_weights.iter()) {
            digest.extend_from_slice(kind.as_bytes());
            digest.extend_from_slice(&weight.to_bits().to_le_bytes());
        }
        Self { phase: FillToolRunPhase::Preparing(Box::new(FillToolRunPreparation { identity, scene, lane, cursor: 0, meshes: semio_s_artifact_puzzle_3d_precompute_fill::FillMeshMap::new(), fallback: None, digest, target })), inputs }
    }

    /// 🥽️ One preparation unit; `true` once every mesh identity is installed.
    fn prepare_one(preparation: &mut FillToolRunPreparation) -> bool {
        let Some(url) = preparation.lane.get(preparation.cursor).cloned() else { return true };
        preparation.cursor += 1;
        if url != semio_s_artifact_puzzle_3d_editor_snapshot::VORTEX_MARKER_MESH_KIND {
            let (body, source) = match shared_brush_mesh(&url).and_then(|(positions, indices)| Some((collision_body_from_buffers(&positions, &indices)?, brush_mesh_digest(&positions, &indices)))) {
                Some(real) => real,
                None if url == PUZZLE3D_FALLBACK_MESH_KIND => {
                    let fallback = preparation.fallback.get_or_insert_with(|| {
                        let (positions, indices) = puzzle3d_fallback_mesh_buffers();
                        collision_body_from_buffers(&positions, &indices).expect("the scaled box fallback is a valid collision body")
                    });
                    (fallback.clone(), String::new())
                }
                None => return false,
            };
            preparation.digest.extend_from_slice(url.as_bytes());
            preparation.digest.extend_from_slice(source.as_bytes());
            preparation.meshes.cold_insert(url, body);
        }
        false
    }

    fn start(preparation: FillToolRunPreparation) -> FillToolRunPhase {
        let FillToolRunPreparation { identity, scene, lane, meshes, digest, target, .. } = preparation;
        let inputs: [u8; 32] = semio_framework_hash::hash(&digest).as_bytes()[..32].try_into().expect("thirty-two digest bytes");
        let seed = u64::from(scene.seed);
        let roots = FillPreparationRoots::new(Arc::new(scene), Arc::new(meshes));
        let operation = Operation::new(allocate_operation_id(), RevisionId(1), Generation(u64::from(identity.generation) + 1), seed);
        match target {
            FillToolRunTarget::Revalidate(placements) => FillToolRunPhase::Revalidate(Box::new(FillRevalidateJob::new(operation, identity, roots, placements, 0))),
            FillToolRunTarget::Run { requested, checkpoint, provisional } => FillToolRunPhase::Run(Box::new(FillRunJob::start(roots, operation, identity, lane, inputs, requested, checkpoint, provisional))),
        }
    }
}

impl Puzzle3dFillToolRunJob {
    /// 🪪️ Restamps whatever phase is live.
    pub fn rebind_identity(&mut self, identity: ToolRunIdentity) {
        match &mut self.phase {
            FillToolRunPhase::Preparing(preparation) => preparation.identity = identity,
            FillToolRunPhase::Run(job) => job.rebind(identity),
            FillToolRunPhase::Revalidate(job) => job.rebind(identity),
            FillToolRunPhase::Closed => {}
        }
    }
}

/// 🎯️ The fill job retargets in place: a rebind restamps it, its appended placements holding on any base, and a
/// reconfigure that only moves the count retargets the planner (or the preparation's target) without a rebuild or a
/// replay. A changed overlap budget or weight declines, so the framework rebuilds the run over its new inputs. An
/// open user interaction does not steer the planner.
impl ToolRunRetargetableJob<Puzzle3dConfig, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot, semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation> for Puzzle3dFillToolRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, _base: Arc<semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot>) {
        self.rebind_identity(identity);
    }

    fn hold(&mut self, _held: &[&semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation]) {}

    fn restating(&self) -> bool {
        false
    }

    fn reconfigure(&mut self, identity: ToolRunIdentity, config: Arc<Puzzle3dConfig>) -> bool {
        if FillRunInputs::of(&config) != self.inputs {
            return false;
        }
        let requested = config.fill_count as usize;
        match &mut self.phase {
            FillToolRunPhase::Preparing(preparation) => match &mut preparation.target {
                FillToolRunTarget::Run { requested: target, .. } => {
                    preparation.identity = identity;
                    *target = requested;
                    true
                }
                FillToolRunTarget::Revalidate(_) => false,
            },
            FillToolRunPhase::Run(job) => {
                job.retarget(identity, requested);
                true
            }
            FillToolRunPhase::Revalidate(_) | FillToolRunPhase::Closed => false,
        }
    }
}

impl InteractiveJob for Puzzle3dFillToolRunJob {
    fn checkpoint_follows_preview(&self) -> bool {
        matches!(&self.phase, FillToolRunPhase::Run(job) if job.checkpoint_follows_preview())
    }

    /// 🪜️ Prepares on the first turns, then hands the claimed turn to the running or revalidating child.
    fn step<'a>(&'a mut self, context: &mut StepContext<'_>, claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        use semio_framework_job::InteractiveJobStep;
        while let FillToolRunPhase::Preparing(preparation) = &mut self.phase {
            if context.is_cancelled() {
                return InteractiveJobStep::from_callback(semio_framework_job::JobOutcomeBorrow::admit_cancelled(context).map_err(semio_framework_job::OriginalTurnFailure::from));
            }
            if context.deadline_exceeded() {
                return InteractiveJobStep::from_callback(semio_framework_job::JobOutcomeBorrow::admit_yield(context).map_err(semio_framework_job::OriginalTurnFailure::from));
            }
            if !Self::prepare_one(preparation) {
                continue;
            }
            let FillToolRunPhase::Preparing(preparation) = std::mem::replace(&mut self.phase, FillToolRunPhase::Closed) else { unreachable!("preparing phase") };
            self.phase = Self::start(*preparation);
        }
        match &mut self.phase {
            FillToolRunPhase::Run(job) => job.step(context, claim),
            FillToolRunPhase::Revalidate(job) => job.step(context, claim),
            FillToolRunPhase::Preparing(_) | FillToolRunPhase::Closed => InteractiveJobStep::from_callback(semio_framework_job::JobOutcomeBorrow::admit_cancelled(context).map_err(semio_framework_job::OriginalTurnFailure::from)),
        }
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        match &self.phase {
            FillToolRunPhase::Run(job) => job.borrow_outcome(descriptor),
            FillToolRunPhase::Revalidate(job) => job.borrow_outcome(descriptor),
            FillToolRunPhase::Preparing(_) | FillToolRunPhase::Closed => match descriptor.kind() {
                semio_framework_job::JobOutcomeKind::Cancelled => descriptor.cancelled(),
                semio_framework_job::JobOutcomeKind::Yield => descriptor.yielded(),
                _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "fill tool outcome has no live producer")),
            },
        }
    }

    fn begin_close(&mut self) {
        match &mut self.phase {
            FillToolRunPhase::Run(job) => job.begin_close(),
            FillToolRunPhase::Revalidate(job) => job.begin_close(),
            FillToolRunPhase::Preparing(_) => self.phase = FillToolRunPhase::Closed,
            FillToolRunPhase::Closed => {}
        }
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        match &mut self.phase {
            FillToolRunPhase::Run(job) => job.close_step(cx),
            FillToolRunPhase::Revalidate(job) => job.close_step(cx),
            FillToolRunPhase::Preparing(_) => {
                self.phase = FillToolRunPhase::Closed;
                Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
            }
            FillToolRunPhase::Closed => Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }),
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        match &self.phase {
            FillToolRunPhase::Run(job) => job.next_close_copy_byte_demand(),
            FillToolRunPhase::Revalidate(job) => job.next_close_copy_byte_demand(),
            FillToolRunPhase::Preparing(_) | FillToolRunPhase::Closed => Ok(0),
        }
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        match &self.phase {
            FillToolRunPhase::Run(job) => job.next_close_capacity_byte_demand(maximum_copy_bytes),
            FillToolRunPhase::Revalidate(job) => job.next_close_capacity_byte_demand(maximum_copy_bytes),
            FillToolRunPhase::Preparing(_) | FillToolRunPhase::Closed => Ok(0),
        }
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        match &self.phase {
            FillToolRunPhase::Run(job) => job.next_close_release_byte_demand(),
            FillToolRunPhase::Revalidate(job) => job.next_close_release_byte_demand(),
            FillToolRunPhase::Preparing(_) | FillToolRunPhase::Closed => Ok(0),
        }
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        match &self.phase {
            FillToolRunPhase::Run(job) => job.next_close_depth_demand(),
            FillToolRunPhase::Revalidate(job) => job.next_close_depth_demand(),
            FillToolRunPhase::Preparing(_) => Ok(1),
            FillToolRunPhase::Closed => Ok(0),
        }
    }

    fn terminal_is_empty(&self) -> bool {
        match &self.phase {
            FillToolRunPhase::Run(job) => job.terminal_is_empty(),
            FillToolRunPhase::Revalidate(job) => job.terminal_is_empty(),
            FillToolRunPhase::Preparing(_) => false,
            FillToolRunPhase::Closed => true,
        }
    }
}

//#endregion 🔖️Jobs

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
