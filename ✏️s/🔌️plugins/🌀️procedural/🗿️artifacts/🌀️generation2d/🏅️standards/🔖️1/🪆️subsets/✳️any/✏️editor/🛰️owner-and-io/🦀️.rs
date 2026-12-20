//! 🛰️ Instance operation owner and media I/O of the generation2d editor: the flow session close, the command categorisation, the owner with its retirement and maintenance steps and the typed media ports. See [`super`].

use super::*;

#[path = "📝️text-preview/🦀️.rs"]
pub mod text_preview;

pub fn close_flow_session(session: &mut FlowEvalSession) {
    session.begin_close();
    while !session.terminal_is_empty() {
        let copy = session.next_close_copy_byte_demand().expect("cold session copy demand");
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: session.next_close_capacity_byte_demand(copy).expect("cold session capacity demand"),
            maximum_release_bytes: session.next_close_release_byte_demand().expect("cold session release demand"),
            maximum_depth: session.next_close_depth_demand().expect("cold session depth demand").max(1),
        };
        if let Err(error) = session.close_step_cold(grant) {
            panic!("cold session close refused: {:?}", error.kind);
        }
    }
}

pub(super) fn categorized_action(id: &str, label: LocalizedLabel, kind: ActionKind, category: &str) -> ActionDefinition {
    ActionDefinition::bounded_catalog(id, label, kind).with_category(category)
}

/// 🧵️ Classifies the internal flow continuation as backed by its bounded first-step factory.
pub(super) fn migrated_command(mut definition: CommandDefinition) -> CommandDefinition {
    definition.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    definition
}

/// 🧠️ The retained evaluation state of one app instance, each session boxed so the owner stays far below the final-backings release grant: the document session the flow and edit
/// preview windows render, the generation session the generate preview evaluates the selected
/// generation into, and the `previewEval` run's surface-owned link. Two sessions, because a generation
/// is a patched fixture of its own and one session holds one evaluation. Mirrors
/// `Generation3dInstanceOperationOwner` and the framework's reference `FlowInstanceOperationOwner`.
pub struct Generation2dInstanceOperationOwner {
    pub(super) operator_catalogue:semio_os_flow::registry::FlowOperatorCatalogueOwner,
    pub(super) eval_session: Option<Box<FlowEvalSession>>,
    pub(super) generation_session: Option<Box<FlowEvalSession>>,
    pub(super) run_link: PreviewEvalRunLink,
    pub(super) export_proof: export_input::ExportEvaluationProof,
    pub(super) text_replies: text_preview::TextPreviewReads,
    pub(super) closing: bool,
}

impl Generation2dInstanceOperationOwner {
    pub(super) fn new() -> Self {
        let(registry,generation)=semio_os_flow::registry::bootstrap_flow_operator_registry_source();
        Self { operator_catalogue:semio_os_flow::registry::FlowOperatorCatalogueOwner::new(registry,generation),eval_session: Some(Box::new(FlowEvalSession::new())), generation_session: Some(Box::new(FlowEvalSession::new())), run_link: PreviewEvalRunLink::default(), export_proof: Default::default(), text_replies: Default::default(), closing: false }
    }

    pub(super) fn with_session<R>(&mut self, body: impl FnOnce(&mut FlowEvalSession) -> R) -> Result<R, Fault> {
        if self.closing {
            return Err(Fault::from("generation2d-eval-session-closing"));
        }
        self.eval_session.as_deref_mut().map(body).ok_or_else(|| Fault::from("generation2d-eval-session-owner-missing"))
    }

    /// 🧳️ Both sessions and the run link, while the instance is live.
    pub fn parts(&mut self) -> Result<(PreviewEvalSessions<'_>, &mut PreviewEvalRunLink), Fault> {
        let Self { eval_session, generation_session, run_link, closing, .. } = self;
        match (eval_session.as_deref_mut(), generation_session.as_deref_mut()) {
            (Some(document), Some(generation)) if !*closing => Ok((PreviewEvalSessions { document, generation }, run_link)),
            _ => Err(Fault::from("generation2d-eval-session-closing")),
        }
    }

    /// 🩹️ Owes the attached previews exactly what this gesture's own emit says it owes them, and puts
    /// the run start that debt needs on that same emit when no run is live to be woken instead.
    pub(super) fn owe_attached_previews_for_mutations(&mut self, windows: &[PreviewEvalWindow<'_>], unserved: &[String], emit: &mut Emit<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation>, grant: semio_framework_value::RetainedCloneGrant) -> Result<bool, Fault> {
        let (sessions, link) = self.parts()?;
        semio_s_artifact_procedural_2d_preview_eval::owe_attached_previews_for_mutations(sessions, link, windows, unserved, emit, grant).map_err(|error| Fault::from(error.to_string()))
    }

    /// 🚦️ Owes the attached previews an evaluation unconditionally and carries the run start the debt needs.
    pub(super) fn owe_attached_previews_carrying(&mut self, windows: &[PreviewEvalWindow<'_>], unserved: &[String], emit: &mut Emit<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation>, grant: semio_framework_value::RetainedCloneGrant) -> Result<(), Fault> {
        let (sessions, link) = self.parts()?;
        semio_s_artifact_procedural_2d_preview_eval::owe_attached_previews_carrying(sessions, link, windows, unserved, emit, grant).map_err(|error| Fault::from(error.to_string()))
    }
}

impl Generation2dInstanceOperationOwner {
    /// 🪟️ Borrows the accepted body only for this render's exact live preview mount and document.
    pub(super) fn rendered_text<'a>(&'a self, doc: &ArtifactView<'_, Generation2dSnapshot>, view: &semio_plugin::ViewModel, kind: &str, handle: &str) -> Option<&'a semio_framework_value::DslValue> {
        if self.closing { return None; }
        let window_id = view.window_id.as_deref()?;
        if !view.window_instances.iter().any(|window| window.id == window_id && window.window_kind_id == kind) { return None; }
        let operation = doc.operation().ok()?;
        let current = text_preview::TextPreviewRevision {
            store: operation.generation, revision: operation.canonical_base_revision, provisional: doc.provisional_generation(),
        };
        self.text_replies.body(current, window_id, kind, handle)
    }
}

impl PreviewEvalRunOwner for Generation2dInstanceOperationOwner {
    fn preview_eval_parts(&mut self) -> Option<(PreviewEvalSessions<'_>, &mut PreviewEvalRunLink)> {
        self.parts().ok()
    }

    fn preview_eval_proof_bytes() -> usize { std::mem::size_of::<export_input::ExportEvaluationProof>() + std::mem::size_of::<bool>() }

    fn preview_eval_started(&mut self) { self.export_proof.invalidate(); self.text_replies.invalidate(); }

    fn preview_eval_awaiting(&self, identity: semio_framework_tool_run::ToolRunIdentity) -> bool {
        self.export_proof.awaiting(identity.base_revision, (identity.id.run, identity.generation))
    }

    fn preview_eval_settled(&mut self, identity: semio_framework_tool_run::ToolRunIdentity, successful: bool) {
        self.export_proof.complete_run(identity.base_revision, (identity.id.run, identity.generation), 0, !successful);
    }


}

impl semio_plugin::ArtifactInstanceOperationOwner for Generation2dInstanceOperationOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.closing && self.text_replies.invalidated() { return self.text_replies.close_demand(body); }
        if !self.closing{return self.operator_catalogue.step_demands(body)}
        if !self.operator_catalogue.terminal_is_empty(){return self.operator_catalogue.close_demands(body)}
        if !self.text_replies.terminal_is_empty() { return self.text_replies.close_demand(body); }
        let Some(session) = [self.eval_session.as_ref(), self.generation_session.as_ref()].into_iter().flatten().next() else { return Ok(Default::default()) };
        if session.terminal_is_empty() {
            return Ok(semio_framework_value::RetirementDemand { release_bytes: std::mem::size_of::<FlowEvalSession>(), depth: 1, ..Default::default() });
        }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: session.next_close_copy_byte_demand()?, capacity_bytes: session.next_close_capacity_byte_demand(body)?, release_bytes: session.next_close_release_byte_demand()?, depth: session.next_close_depth_demand()? })
    }

    /// 🧹️ A LIVE session owns nothing retirable — `FlowEvalSession::close_step` answers `Blocked`
    /// until `begin_close`, and reporting that from the live maintenance ladder spent the runtime's
    /// zero-progress credit every idle turn (26/09/09/PROCEDURAL-3D-END-TO-END, close-ladder lane).
    fn maintenance_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        use semio_plugin::PluginLifecycleStep;
        use semio_framework_value::{retained_clone::RetainedCloneProgress, RetirementDemand};
        if !self.closing && !self.text_replies.invalidated() { return retained_catalogue_lifecycle::step(&mut self.operator_catalogue,false,cx,grant); }
        if self.closing && !self.operator_catalogue.terminal_is_empty() { return retained_catalogue_lifecycle::step(&mut self.operator_catalogue,true,cx,grant); }
        if !self.text_replies.terminal_is_empty() {
            return Ok(match self.text_replies.close_step(cx)? {
                semio_framework_job::InteractiveJobCloseStep::Blocked => PluginLifecycleStep::Blocked { reason: "Generation2d Text replies await their close grant" },
                step => PluginLifecycleStep::Progress(step.progress()),
            });
        }

        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(PluginLifecycleStep::Progress(Default::default()));
        }
        let Some(slot) = [&mut self.eval_session, &mut self.generation_session].into_iter().find(|slot| slot.is_some()) else { return Ok(PluginLifecycleStep::Complete(Default::default())) };
        let Some(session) = slot.as_mut() else { return Ok(PluginLifecycleStep::Complete(Default::default())) };
        if session.terminal_is_empty() {
            let bytes = std::mem::size_of::<FlowEvalSession>();
            if grant.maximum_release_bytes < bytes { return Ok(PluginLifecycleStep::Progress(Default::default())); }
            *slot = None;
            let progress = RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() };
            return Ok(if self.terminal_is_empty() { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) });
        }
        let progress = {
            use semio_framework_job::InteractiveJobCloseStep;
            use semio_framework_value::retained_clone::RetainedCloneStep;
            let demand = RetirementDemand { copy_bytes: session.next_close_copy_byte_demand()?, capacity_bytes: session.next_close_capacity_byte_demand(grant.maximum_copy_bytes)?, release_bytes: session.next_close_release_byte_demand()?, depth: session.next_close_depth_demand()? };
            let mut blocked = false;
            let step = semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| {
                Ok::<_, semio_framework_value::ValueError>(match session.close_step(effect)? {
                    InteractiveJobCloseStep::Pending { progress } => RetainedCloneStep::Progress(progress),
                    InteractiveJobCloseStep::Complete { progress } => {
                        RetainedCloneStep::Progress(progress)
                    }
                    InteractiveJobCloseStep::Blocked => {
                        blocked = true;
                        RetainedCloneStep::Progress(Default::default())
                    }
                })
            })?;
            if blocked {
                return Ok(PluginLifecycleStep::Blocked { reason: "Generation2d evaluation session awaits its exact close grant" });
            }
            step.progress()
        };
        Ok(PluginLifecycleStep::Progress(progress))
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        self.closing = true;
        self.operator_catalogue.begin_close();
        self.run_link.wake();
        for session in [self.eval_session.as_mut(), self.generation_session.as_mut()].into_iter().flatten() {
            session.begin_close();
        }
        self.maintenance_step(cx,grant)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.eval_session.is_none() && self.generation_session.is_none() && self.operator_catalogue.terminal_is_empty() && self.text_replies.terminal_is_empty()
    }
}

//#region 🔖️ArtifactIo
/// 🔌️ This app's typed media I/O surface (`AppDefinition.io`) — mirrors `create_generation2d_app`'s
/// `.artifact_kind(...)` document schema and media type. Workflow ports accept parameters
/// and publish the structured drawing or its SVG file.
pub async fn generation2d_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo::from_artifact(
        "generation.2d",
        MediaType { class: MediaClass::TwoD, form: MediaForm::Flow },
        semio_plugin::ArtifactPresentation { id: "2d.generation".into(), name: "2D Generation".into(), dimension: "2d".into(), component_kind: "generation2d".into() },
    )
    .await
    .with_ports(vec![
        semio_plugin::MediaPortSpec {
            id: "params:in".into(),
            label: LocalizedLabel::native("Parameters", "Parameter"),
            direction: semio_plugin::MediaPortDirection::In,
            media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
            kind_id: None,
            required: false,
            multiplicity: semio_framework::PortMultiplicity::One,
        },
        semio_plugin::MediaPortSpec {
            id: "drawing:out".into(),
            label: LocalizedLabel::native("Drawing", "Zeichnung"),
            direction: semio_plugin::MediaPortDirection::Out,
            media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
            kind_id: Some("2d.drawing".into()),
            required: false,
            multiplicity: semio_framework::PortMultiplicity::Many,
        },
    ])
    .await
}
//#endregion 🔖️ArtifactIo
