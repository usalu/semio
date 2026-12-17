#[derive(Default)]
struct ReservedWorksheetRevision {
    source: Option<ReservedWorksheetRevisionSource>,
    session: Option<ReservedWorksheetRevisionSession>,
    result: Option<Result<(), &'static str>>,
}

impl ReservedWorksheetRevision {
    fn empty(&self) -> bool {
        self.source.is_none() && self.session.is_none() && self.result.is_none()
    }

    fn result_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Result<(), &'static str>>>(), depth: 1, ..Default::default() }
    }

    fn advance(
        &mut self, cursor: &mut Option<Box<WorksheetAddressCursor>>, birth: &WorksheetCursorBirth,
        discovery: &mut WorksheetDiscoveryWork, read: WorksheetReadView<'_>, owner: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetDiscoveryStep, OriginalTurnFailure> {
        use WorksheetDiscoveryStep as Step;
        let before = cx.retained_progress();
        if let Some(session) = self.session.as_mut() {
            if session.phase(cursor, &self.source) == WorksheetRevisionSessionPhase::Complete {
                if self.result.is_none() { return Err(invalid().into()); }
                cx.with_original_retirement(|cx| {
                    ReservedWorksheetRevisionSession::retire_borrowed(&mut self.session, cursor, &self.source, read, cx)
                })?;
            } else if session.demand(cursor, &self.source)?.1 {
                cx.with_original_retirement(|cx| {
                    session.advance_borrowed(cursor, &mut self.source, &mut self.result, read, owner, cx)
                })?;
            } else {
                session.advance_borrowed(cursor, &mut self.source, &mut self.result, read, owner, cx)?;
            }
        } else if let Some(result) = self.result {
            if self.source.is_some() {
                ReservedWorksheetRevisionSource::release(read, &mut self.source, cx)?;
            } else {
                if let Err(reason) = result { return Ok(Step::Refused(reason)); }
                let cursor = cursor.as_deref().filter(|cursor| birth.published_cursor_matches(cursor)).ok_or_else(invalid)?;
                let selection = WorksheetDiscoveryContext::ordinal(birth)?;
                discovery.acknowledge_revision_result_borrowed(&selection, cursor, read, owner, &mut self.result, cx)?;
            }
        } else if let Some(source) = self.source.as_ref() {
            ReservedWorksheetRevisionSession::receive_borrowed(source, read, &mut self.session, cx)?;
        } else {
            if !cursor.as_deref().is_some_and(|cursor| birth.published_cursor_matches(cursor)) {
                return Err(invalid().into());
            }
            ReservedWorksheetRevisionSource::receive(read, owner, &mut self.source, cx)?;
        }
        Ok(if cx.retained_progress() == before { Step::Waiting } else { Step::Progress })
    }

    fn close_demand(&self, cursor: &Option<Box<WorksheetAddressCursor>>) -> Result<RetirementDemand, ValueError> {
        if let Some(session) = self.session.as_ref() {
            if session.phase(cursor, &self.source) == WorksheetRevisionSessionPhase::Complete {
                return Ok(ReservedWorksheetRevisionSession::retirement_demand());
            }
            return session.close_demand(cursor, &self.source);
        }
        Ok(if self.source.is_some() { ReservedWorksheetRevisionSource::demand() } else { Self::result_demand() })
    }

    fn close(
        &mut self, cursor: &mut Option<Box<WorksheetAddressCursor>>, read: WorksheetReadView<'_>, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        if let Some(session) = self.session.as_mut() {
            if session.phase(cursor, &self.source) == WorksheetRevisionSessionPhase::Complete {
                ReservedWorksheetRevisionSession::retire_borrowed(&mut self.session, cursor, &self.source, read, cx)?;
            } else {
                session.close_step_borrowed(cursor, &mut self.source, &mut self.result, read, cx)?;
            }
        } else if self.source.is_some() {
            ReservedWorksheetRevisionSource::release(read, &mut self.source, cx)?;
        } else if self.result.is_some() {
            let demand = Self::result_demand();
            if !cx.retirement_should_yield() && cx.admit_work_step(demand)? {
                let grant = cx.retained_grant();
                if let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.result = None;
                    Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                    }))
                })? {
                    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
                }
            }
        }
        let after = cx.retained_progress();
        Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress {
            copied_items: after.copied_items.saturating_sub(before.copied_items),
            copied_bytes: after.copied_bytes.saturating_sub(before.copied_bytes),
            retained_capacity_bytes: after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),
            released_bytes: after.released_bytes.saturating_sub(before.released_bytes),
        } })
    }
}
