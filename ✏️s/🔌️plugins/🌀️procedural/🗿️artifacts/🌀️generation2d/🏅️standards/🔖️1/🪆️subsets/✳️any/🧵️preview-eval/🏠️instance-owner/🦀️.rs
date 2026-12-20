//! 🏠️ Surface-neutral owner for the two retained preview sessions.

use super::*;

/// 🧳️ Owns preview sessions and their run link for one surface instance.
pub struct PreviewEvalInstanceOwner {
    document: Option<Box<FlowEvalSession>>,
    generation: Option<Box<FlowEvalSession>>,
    link: PreviewEvalRunLink,
    closing: bool,
}

impl PreviewEvalInstanceOwner {
    pub fn new() -> Self {
        Self { document: Some(Box::new(FlowEvalSession::new())), generation: Some(Box::new(FlowEvalSession::new())), link: PreviewEvalRunLink::default(), closing: false }
    }

    pub fn document_session(&self) -> Option<&FlowEvalSession> {
        if self.closing { None } else { self.document.as_deref() }
    }

    pub fn document_evaluation(&self) -> Option<&str> {
        if self.closing { None } else { self.document.as_deref().map(FlowEvalSession::painted_eval_json) }
    }

    pub fn parts(&mut self) -> Option<(PreviewEvalSessions<'_>, &mut PreviewEvalRunLink)> {
        if self.closing { return None; }
        Some((PreviewEvalSessions { document: self.document.as_deref_mut()?, generation: self.generation.as_deref_mut()? }, &mut self.link))
    }
}

impl Default for PreviewEvalInstanceOwner {
    fn default() -> Self { Self::new() }
}

impl PreviewEvalRunOwner for PreviewEvalInstanceOwner {
    fn preview_eval_parts(&mut self) -> Option<(PreviewEvalSessions<'_>, &mut PreviewEvalRunLink)> { self.parts() }
    fn preview_eval_proof_bytes() -> usize { 0 }
    fn preview_eval_started(&mut self) {}
    fn preview_eval_awaiting(&self, _: ToolRunIdentity) -> bool { false }
    fn preview_eval_settled(&mut self, _: ToolRunIdentity, _: bool) {}
}

impl semio_plugin::ArtifactInstanceOperationOwner for PreviewEvalInstanceOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.closing { return Ok(Default::default()); }
        let Some(session) = [self.document.as_ref(), self.generation.as_ref()].into_iter().flatten().next() else { return Ok(Default::default()) };
        if session.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { release_bytes: std::mem::size_of::<FlowEvalSession>(), depth: 1, ..Default::default() }); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: session.next_close_copy_byte_demand()?, capacity_bytes: session.next_close_capacity_byte_demand(body)?, release_bytes: session.next_close_release_byte_demand()?, depth: session.next_close_depth_demand()? })
    }

    fn maintenance_step(&mut self, cx: &mut StepContext<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        use semio_plugin::PluginLifecycleStep;
        if !self.closing { return Ok(PluginLifecycleStep::Complete(Default::default())); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        let Some(slot) = [&mut self.document, &mut self.generation].into_iter().find(|slot| slot.is_some()) else { return Ok(PluginLifecycleStep::Complete(Default::default())) };
        let session = slot.as_mut().expect("occupied session slot");
        if session.terminal_is_empty() {
            let bytes = std::mem::size_of::<FlowEvalSession>();
            if grant.maximum_release_bytes < bytes { return Ok(PluginLifecycleStep::Progress(Default::default())); }
            *slot = None;
            let progress = RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() };
            return Ok(if self.terminal_is_empty() { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) });
        }
        let progress = {
            let demand = semio_framework_value::RetirementDemand { copy_bytes: session.next_close_copy_byte_demand()?, capacity_bytes: session.next_close_capacity_byte_demand(grant.maximum_copy_bytes)?, release_bytes: session.next_close_release_byte_demand()?, depth: session.next_close_depth_demand()? };
            let mut blocked = false;
            let step = semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| {
                Ok::<_, semio_framework_value::ValueError>(match session.close_step(effect)? {
                    InteractiveJobCloseStep::Pending { progress } => RetainedCloneStep::Progress(progress),
                    InteractiveJobCloseStep::Complete { progress } => RetainedCloneStep::Progress(progress),
                    InteractiveJobCloseStep::Blocked => { blocked = true; RetainedCloneStep::Progress(Default::default()) },
                })
            })?;
            if blocked { return Ok(PluginLifecycleStep::Blocked { reason: "preview session awaits its close grant" }); }
            step.progress()
        };
        Ok(PluginLifecycleStep::Progress(progress))
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        self.closing = true;
        self.link.wake();
        for session in [self.document.as_mut(), self.generation.as_mut()].into_iter().flatten() { session.begin_close(); }
        self.maintenance_step(cx, grant)
    }

    fn terminal_is_empty(&self) -> bool { self.closing && self.document.is_none() && self.generation.is_none() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId, StepBudget, root_cancel_token};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_plugin::ArtifactInstanceOperationOwner;

    #[test]
    fn terminal_session_boxes_require_and_report_release() {
        let mut owner = PreviewEvalInstanceOwner::new();
        crate::cancellation_tests::close_flow_session(owner.document.as_deref_mut().unwrap());
        crate::cancellation_tests::close_flow_session(owner.generation.as_deref_mut().unwrap());
        owner.closing = true;
        let bytes = std::mem::size_of::<FlowEvalSession>();
        let demand = owner.retirement_demands(0).unwrap();
        assert_eq!(demand.release_bytes, bytes);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut sequence = 0;
        let mut receipt = Default::default();
        let mut cx = StepContext::new(OperationId(91), Generation(1), StepBudget::new(100, 100, grant), root_cancel_token(), || Some(1), &mut sequence, &mut receipt);
        assert_eq!(owner.maintenance_step(&mut cx, grant).unwrap().progress(), Some(Default::default()));
        assert!(owner.document.is_some());
        drop(cx);
        for _ in 0..2 {
            let funded = RetainedCloneGrant { maximum_release_bytes: bytes, ..grant };
            let mut receipt = Default::default();
            let mut cx = StepContext::new(OperationId(91), Generation(1), StepBudget::new(100, 100, funded), root_cancel_token(), || Some(1), &mut sequence, &mut receipt);
            let progress = owner.maintenance_step(&mut cx, funded).unwrap().progress().unwrap();
            assert_eq!(progress.released_bytes, bytes);
        }
        assert!(owner.terminal_is_empty());
    }
}
