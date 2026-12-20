//! 🧿️ Commands and instance operation owner: the command result bridge and the instance operation owner with its scratch session. See [`super`].

use super::*;

pub fn generation_command_result_for(command: &Generation3dCommand, projection: &Generation3dSnapshot, config: &Generation3dConfig) -> Option<Generation3dGenerationCommandResult> {
    match command {
        Generation3dCommand::AddGeneration(_) => generation_command_result("addGeneration", None, projection, config),
        Generation3dCommand::RemoveGeneration(payload) => {
            let args = semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(payload.id.clone()))]);
            generation_command_result("removeGeneration", Some(&args), projection, config)
        }
        Generation3dCommand::RenameGeneration(payload) => {
            let args = semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(payload.id.clone())), ("name".to_string(), semio_framework_value::DslValue::String(payload.name.clone()))]);
            generation_command_result("renameGeneration", Some(&args), projection, config)
        }
        Generation3dCommand::UpdateGenerationValues(payload) => generation_command_result("updateGenerationValues", Some(&payload.arguments()), projection, config),
        Generation3dCommand::SelectGeneration(payload) => {
            let args = semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(payload.id.clone()))]);
            generation_command_result("selectGeneration", Some(&args), projection, config)
        }
        _ => None,
    }
}

//#region 🔖️InstanceOperationOwner
/// 🧠️ The ONE `FlowEvalSession` this app instance retains across turns — its neural cache, its
/// `eval_json`, its live preview meshes and, critically, its `pending_tessellate_by_hash` table.
/// Every entry point used to build a throwaway `FlowEvalSession::new()`, so an in-flight tessellate
/// handle noted while emitting the request was gone before its answer could arrive and
/// `FlowPreviewCompletedReceiver::resolve` always returned `false` — the 3d preview could never paint. (The
/// throwaway also violated `FlowEvalSession`'s own `Drop` contract, which rejects a live drop.)
/// Mirrors `FlowInstanceOperationOwner` in the flow artifact — the framework's reference owner.
pub struct Generation3dInstanceOperationOwner {
    pub(super) operator_catalogue:semio_os_flow::registry::FlowOperatorCatalogueOwner,
    pub(super) eval_session: Option<FlowEvalSession>,
    pub(super) preview_hover: semio_s_artifact_procedural_3d_preview_eval::PreviewHoverPublications,
    /// ⏯️ The `previewEval` run's surface-owned half: attached preview roster and the live job's port.
    run_link: semio_s_artifact_procedural_3d_preview_eval::PreviewEvalRunLink,
    /// 🛠️ Every window's open gumball gesture — ephemeral local tool state, never history; the previews fold it in.
    pub(super) gumball: semio_s_artifact_procedural_3d_transforms::GumballGestures,
    /// 📐️ The instance's geometry engine: the typed inference cache, the retained base and the stepped run of the `s.procedural.generation3d.inference` geometry service.
    pub(super) geometry: semio_s_artifact_procedural_3d_geometry_service::GeometryHost,
    /// 🔐️ The export proof: which committed revision's preview evaluation settled cleanly, so an export reads the session only once it authorizes that exact revision.
    pub(super) export_proof: semio_s_artifact_procedural_retained_source::export_input::ExportEvaluationProof,
    pub(super) closing: bool,
}

impl Generation3dInstanceOperationOwner {
    pub fn new() -> Self {
        let(registry,generation)=semio_os_flow::registry::bootstrap_flow_operator_registry_source();
        Self { operator_catalogue:semio_os_flow::registry::FlowOperatorCatalogueOwner::new(registry,generation),eval_session: Some(FlowEvalSession::new()), preview_hover: Default::default(), run_link: semio_s_artifact_procedural_3d_preview_eval::PreviewEvalRunLink::default(), gumball: semio_s_artifact_procedural_3d_transforms::GumballGestures::default(), geometry: Default::default(), export_proof: Default::default(), closing: false }
    }

    /// 📐️ The geometry host a run of the contextual `s.procedural.generation3d.inference` geometry service executes against.
    pub fn geometry(&self) -> &semio_s_artifact_procedural_3d_geometry_service::GeometryHost {
        &self.geometry
    }

    pub(super) fn with_session<R>(&mut self, body: impl FnOnce(&mut FlowEvalSession) -> R) -> Result<R, Fault> {
        if self.closing {
            return Err(Fault::from("generation3d-eval-session-closing"));
        }
        self.eval_session.as_mut().map(body).ok_or_else(|| Fault::from("generation3d-eval-session-owner-missing"))
    }

    /// 🛠️ The retained session together with the open gumball gestures — what a gesture command folds into.
    pub(super) fn with_session_and_gumball<R>(&mut self, body: impl FnOnce(&mut FlowEvalSession, &mut semio_s_artifact_procedural_3d_transforms::GumballGestures) -> R) -> Result<R, Fault> {
        let Self { eval_session, gumball, closing, .. } = self;
        let session = eval_session.as_mut().filter(|_| !*closing).ok_or_else(|| Fault::from("generation3d-eval-session-closing"))?;
        Ok(body(session, gumball))
    }

    /// ⏰️ A fold that changed the session wakes the live `previewEval` run job afterwards.
    pub fn with_session_waking<R>(&mut self, body: impl FnOnce(&mut FlowEvalSession) -> R) -> Result<R, Fault> {
        self.with_session_waking_when(body, |_| true)
    }

    /// ⏰️ [`Self::with_session_waking`] for a multi-phase fold: only a phase that `changed` the session wakes the run job, so the phases that merely advance retained work wake nothing and a parked job is stepped once per landed fold, never once per phase.
    pub fn with_session_waking_when<R>(&mut self, body: impl FnOnce(&mut FlowEvalSession) -> R, changed: impl FnOnce(&R) -> bool) -> Result<R, Fault> {
        let result = self.with_session(body);
        if match &result { Ok(value) => changed(value), Err(_) => true } {
            self.run_link.wake();
        }
        result
    }

    /// 🩹️ Owes the attached previews exactly what this gesture's own emit says it owes them — a
    /// landed artifact mutation moved the document the evaluation reads, nothing else did — and puts
    /// the run start the debt needs on that same emit when no run is live to be woken instead.
    pub(super) fn owe_attached_previews_for_mutations(&mut self, windows: &[(&str, &'static str)], unserved: &[String], emit: &mut Emit<Generation3dMutation, Generation3dConfigMutation>, grant: semio_framework_value::RetainedCloneGrant) -> Result<bool, Fault> {
        let Self { eval_session, run_link, closing, .. } = self;
        let session = eval_session.as_mut().filter(|_| !*closing).ok_or_else(|| Fault::from("generation3d-eval-session-closing"))?;
        semio_s_artifact_procedural_3d_preview_eval::owe_attached_previews_for_mutations(session, run_link, windows, unserved, emit, grant).map_err(|error| Fault::from(error.to_string()))
    }

    /// 🚦️ Owes the attached previews an evaluation and puts the run start that debt needs on the
    /// gesture's own emit — what a route that owes unconditionally (a generation command, an example
    /// switch, a contributions install, a closing import chunk) hands back.
    pub(super) fn owe_attached_previews_carrying(&mut self, windows: &[(&str, &'static str)], unserved: &[String], emit: &mut Emit<Generation3dMutation, Generation3dConfigMutation>, grant: semio_framework_value::RetainedCloneGrant) -> Result<(), Fault> {
        let Self { eval_session, run_link, closing, .. } = self;
        let session = eval_session.as_mut().filter(|_| !*closing).ok_or_else(|| Fault::from("generation3d-eval-session-closing"))?;
        semio_s_artifact_procedural_3d_preview_eval::owe_attached_previews_carrying(session, run_link, windows, unserved, emit, grant).map_err(|error| Fault::from(error.to_string()))
    }
}

impl semio_s_artifact_procedural_3d_preview_eval::PreviewEvalRunOwner for Generation3dInstanceOperationOwner {
    fn preview_eval_parts(&mut self) -> Option<(&mut FlowEvalSession, &mut semio_s_artifact_procedural_3d_preview_eval::PreviewEvalRunLink)> {
        let Self { eval_session, run_link, closing, .. } = self;
        eval_session.as_mut().filter(|_| !*closing).map(|session| (session, run_link))
    }

    fn preview_eval_proof_bytes() -> usize { std::mem::size_of::<semio_s_artifact_procedural_retained_source::export_input::ExportEvaluationProof>() + std::mem::size_of::<bool>() }

    fn preview_eval_started(&mut self) { self.export_proof.invalidate(); }

    fn preview_eval_awaiting(&self, revision: [u8; 32], run: (u64, u32)) -> bool { self.export_proof.awaiting(revision, run) }

    fn preview_eval_settled(&mut self, revision: [u8; 32], run: (u64, u32), successful: bool) { self.export_proof.complete_run(revision, run, 0, !successful); }
}

impl semio_plugin::ArtifactInstanceOperationOwner for Generation3dInstanceOperationOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn interaction_hover_group(&self, domain: &str, window: &str, reference: &str) -> Option<(&'static str, Vec<String>)> {
        if self.closing || domain != edit_preview::GENERATION_3D_INTERACTION_DOMAIN { return None; }
        self.preview_hover.targets(window, reference).map(|targets| (edit_preview::GENERATION_3D_INTERACTION_GRANULARITY, targets.to_vec()))
    }

    fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.closing{return self.operator_catalogue.step_demands(body)}
        if !self.operator_catalogue.terminal_is_empty(){return self.operator_catalogue.close_demands(body)}
        if !self.gumball.terminal_is_empty(){return self.gumball.retirement_demands(body)}
        let Some(session) = self.eval_session.as_ref() else { return self.geometry.retirement_demands(body) };
        if session.terminal_is_empty() {
            return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() });
        }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: session.next_close_copy_byte_demand()?, capacity_bytes: session.next_close_capacity_byte_demand(body)?, release_bytes: session.next_close_release_byte_demand()?, depth: session.next_close_depth_demand()? })
    }

    /// 🧹️ A LIVE session owns nothing retirable — `FlowEvalSession::close_step` answers `Blocked`
    /// until `begin_close`, and reporting that from the live maintenance ladder spent the runtime's
    /// zero-progress credit every idle turn (26/09/09/PROCEDURAL-3D-END-TO-END, close-ladder lane).
    fn maintenance_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        use semio_plugin::PluginLifecycleStep;
        use semio_framework_value::retained_clone::RetainedCloneProgress;
        if !self.closing{return retained_catalogue_lifecycle::step(&mut self.operator_catalogue,false,cx,grant)}
        if !self.operator_catalogue.terminal_is_empty(){return retained_catalogue_lifecycle::step(&mut self.operator_catalogue,true,cx,grant).map(|step|match step{PluginLifecycleStep::Complete(progress)=>PluginLifecycleStep::Progress(progress),step=>step})}
        if !self.gumball.terminal_is_empty(){
            let d=self.gumball.retirement_demands(grant.maximum_copy_bytes)?;
            let loan=semio_plugin::app::original_lifecycle_grant(cx,grant);
            let step=cx.with_retained_loan(loan,|cx|cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,d,|effect|self.gumball.close_original(grant.maximum_copy_bytes,effect)))).map_err(semio_plugin::PluginLifecycleFailure::from)?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(PluginLifecycleStep::Progress(Default::default()));
        }
        let Some(session) = self.eval_session.as_mut() else {
            if self.geometry.terminal_is_empty() {
                return Ok(PluginLifecycleStep::Complete(Default::default()));
            }
            let loan = semio_plugin::app::original_lifecycle_grant(cx, grant);
            return cx.with_retained_loan(loan, |cx| cx.with_original_retirement(|cx| self.geometry.close_original_step(cx).map_err(Into::into))).map_err(Into::into);
        };
        let (progress, finished) = if session.terminal_is_empty() {
            (RetainedCloneProgress { copied_items: 1, ..Default::default() }, true)
        } else {
            let copy = session.next_close_copy_byte_demand()?;
            let demand = semio_framework_value::RetirementDemand { copy_bytes: copy, capacity_bytes: session.next_close_capacity_byte_demand(copy)?, release_bytes: session.next_close_release_byte_demand()?, depth: session.next_close_depth_demand()? };
            let loan = semio_plugin::app::original_lifecycle_grant(cx, grant);
            let mut closed = None;
            let step = cx.with_retained_loan(loan, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| {
                let step = session.close_step(effect)?;
                let progress = step.progress();
                closed = Some(step);
                Ok::<_, semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(progress))
            }))).map_err(semio_plugin::PluginLifecycleFailure::from)?;
            match closed {
                Some(semio_framework_job::InteractiveJobCloseStep::Complete { progress }) => (progress, true),
                Some(semio_framework_job::InteractiveJobCloseStep::Blocked) => return Ok(PluginLifecycleStep::Blocked { reason: "Generation3d evaluation session awaits its exact close grant" }),
                _ => (step.progress(), false),
            }
        };
        if finished && session.terminal_is_empty() {
            self.eval_session = None;
        }
        Ok(if self.terminal_is_empty() { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) })
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        self.closing = true;
        self.operator_catalogue.begin_close();
        if let Some(session) = self.eval_session.as_mut() {
            session.begin_close();
        }
        self.maintenance_step(cx,grant)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.eval_session.is_none() && self.geometry.terminal_is_empty() && self.gumball.terminal_is_empty() && self.operator_catalogue.terminal_is_empty()
    }
}

/// 🧹️ The ownerless fallback: a scratch session retired through the explicit `begin_close` +
/// granted `close_step` loop `FlowEvalSession`'s `Drop` contract demands. Reachable only from the
/// marks-free `render` and the non-retained `handle`, neither of which is handed the app-instance
/// operation owner by the framework — every live path uses the RETAINED session instead, so nothing
/// that must survive a turn is ever computed here.
pub(super) fn with_scratch_session<R>(body: impl FnOnce(&mut FlowEvalSession) -> R) -> R {
    let mut session = FlowEvalSession::new();
    let result = body(&mut session);
    session.retire_cold();
    result
}
//#endregion 🔖️InstanceOperationOwner
