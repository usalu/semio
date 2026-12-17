mod worksheet_selection {
    use super::*;
    pub(super) struct SelectedPasteWorksheet;
    pub(super) fn select_packet_worksheet<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        output: &mut Option<SelectedPasteWorksheet>, _: &success::AdvanceHandoff, _: &mut advance_producer::AdvanceContext<'_, A>,
        _: &mut ArtifactReservedSnapshotGuard, _: &mut StepContext<'_>,
    ) -> Result<Option<Result<bool, action_packet::ActionPacketFailure>>, ValueError> {
        *output = Some(SelectedPasteWorksheet);
        Ok(Some(Ok(true)))
    }
}
mod reserved_worksheet_cursor {
    use super::*;
    use lookup::discovery::{Authority, WorksheetDiscoveryStep, WorksheetDiscoveryWork};
    pub(super) struct ReservedWorksheetCursor { closed: bool }
    impl ReservedWorksheetCursor {
        pub(super) fn ready_for_discovery(&self) -> bool { !self.closed }
        pub(super) fn advance_discovery<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
            &mut self, discovery: &mut WorksheetDiscoveryWork, _: &ArtifactReservedToolJobRequest<A>,
            _: &mut ArtifactReservedSnapshotGuard, _: &mut StepContext<'_>,
        ) -> Result<Option<WorksheetDiscoveryStep>, ValueError> {
            discovery.authority = Some(Authority);
            Ok(Some(WorksheetDiscoveryStep::Complete))
        }
        pub(super) fn seal_discovery(&mut self, discovery: &mut WorksheetDiscoveryWork, _: WorksheetReadView<'_>, _: &mut StepContext<'_>) -> Result<bool, ValueError> {
            discovery.sealed = true;
            Ok(true)
        }
        pub(super) fn terminal_is_empty(&self) -> bool { self.closed }
        pub(super) fn close_original<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
            &mut self, discovery: &mut WorksheetDiscoveryWork, _: &ArtifactReservedToolJobRequest<A>,
            _: &ArtifactReservedSnapshotGuard, _: &mut StepContext<'_>,
        ) -> Result<InteractiveJobCloseStep, ValueError> {
            discovery.authority.take();
            self.closed = true;
            Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
        }
    }
    pub(super) fn advance_reserved_worksheet_cursor<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        output: &mut Option<ReservedWorksheetCursor>, _: &worksheet_selection::SelectedPasteWorksheet,
        _: &success::AdvanceHandoff, _: &mut advance_producer::AdvanceContext<'_, A>,
        _: &mut ArtifactReservedSnapshotGuard, _: &mut StepContext<'_>,
    ) -> Result<Option<Result<bool, action_packet::ActionPacketFailure>>, ValueError> {
        *output = Some(ReservedWorksheetCursor { closed: false });
        Ok(Some(Ok(true)))
    }
}
mod worksheet_index_child {
    use super::*;
    #[derive(Default)]
    pub(super) struct ActionWorksheetIndex { pub ready: bool, closed: bool }
    impl ActionWorksheetIndex {
        pub(super) fn is_ready(&self) -> bool { self.ready }
        pub(super) fn terminal_is_empty(&self) -> bool { self.closed }
        pub(super) fn close(
            &mut self, _: &mut action_packet::Packet, _: &StepContext<'_>, effect: &mut RetainedAllocationEffect<'_>,
        ) -> RetainedWorkOutcome<RetainedCloneStep, action_packet::ActionPacketFailure> {
            if effect.performed(1).unwrap() { self.closed = true; }
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: u128::from(self.closed) }
        }
    }
}
mod worksheet_preparation {
    use super::*;
    use worksheet_index_child::ActionWorksheetIndex;
    pub(super) enum WorksheetPreparationStep { Pending, ArrayBlocked, Indexed }
    pub(super) fn advance_worksheet_preparation<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        index: &mut ActionWorksheetIndex, _: &success::AdvanceHandoff, context: &mut advance_producer::AdvanceContext<'_, A>,
        _: &lookup::discovery::Authority, _: &mut ArtifactReservedSnapshotGuard, _: &mut StepContext<'_>,
    ) -> Result<Option<Result<WorksheetPreparationStep, action_packet::ActionPacketFailure>>, ValueError> {
        if context.packet.as_ref().unwrap().array { return Ok(Some(Ok(WorksheetPreparationStep::ArrayBlocked))); }
        index.ready = true;
        Ok(Some(Ok(WorksheetPreparationStep::Indexed)))
    }
}
#[path = "worksheet-work.rs"]
mod worksheet_work;
#[path = "ingress-transition.rs"]
mod ingress_transition;
