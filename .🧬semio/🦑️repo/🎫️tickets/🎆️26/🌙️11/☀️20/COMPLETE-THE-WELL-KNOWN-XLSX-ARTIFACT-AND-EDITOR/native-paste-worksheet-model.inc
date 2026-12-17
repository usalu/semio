extern crate self as semio_s_artifact_stdio_xlsx_base_commands;
extern crate self as semio_s_artifact_stdio_xlsx_base_native_ingress;
extern crate self as semio_s_artifact_stdio_xlsx_base_native_packet;
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_read;

pub trait ArtifactApp { type Snapshot; }
pub struct App;
impl ArtifactApp for App { type Snapshot = XlsxSnapshot; }
pub struct ArtifactReservedToolJobRequest<A: ArtifactApp> { pub snapshot: Arc<A::Snapshot> }
pub struct ArtifactReservedSnapshotGuard;
pub struct OriginalReservedSnapshot<'a>(WorksheetReadView<'a>);
impl<'a> WorksheetReadView<'a> {
    fn reserved(original: &OriginalReservedSnapshot<'a>) -> Result<Self, ValueError> { Ok(original.0) }
}
impl ArtifactReservedSnapshotGuard {
    fn with_original_preparation<A: ArtifactApp<Snapshot = XlsxSnapshot>, R>(
        &mut self, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>,
        f: impl for<'a> FnOnce(OriginalReservedSnapshot<'a>, &mut StepContext<'_>) -> Result<R, ValueError>,
    ) -> Result<Option<R>, ValueError> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        self.lend(request, cx, f).map(Some)
    }
    fn with_original_retirement_snapshot<A: ArtifactApp<Snapshot = XlsxSnapshot>, R>(
        &self, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>,
        f: impl for<'a> FnOnce(OriginalReservedSnapshot<'a>, &mut StepContext<'_>) -> Result<R, ValueError>,
    ) -> Result<R, ValueError> {
        if !cx.original_retirement_active() { return Err(ValueError); }
        self.lend(request, cx, f)
    }
    fn lend<A: ArtifactApp<Snapshot = XlsxSnapshot>, R>(
        &self, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>,
        f: impl for<'a> FnOnce(OriginalReservedSnapshot<'a>, &mut StepContext<'_>) -> Result<R, ValueError>,
    ) -> Result<R, ValueError> {
        let read = SnapshotRead(request.snapshot.as_ref());
        f(OriginalReservedSnapshot(WorksheetReadView { read: &read, lease: Some((17,29,61)),
            generation: 3, revision: [4;32], owner: Arc::as_ptr(&request.snapshot) as usize,
            binding: OriginalSourceBinding(cx.binding), private_preparation: true }), cx)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InteractiveJobCloseStep { Pending { progress: RetainedCloneProgress }, Complete { progress: RetainedCloneProgress } }
impl InteractiveJobCloseStep {
    fn progress(self) -> RetainedCloneProgress { match self { Self::Pending { progress } | Self::Complete { progress } => progress } }
}
pub mod retained_clone {
    use super::*;
    pub fn retained_clone_grant_admits(grant: Grant, demand: RetirementDemand) -> bool { grant.maximum_copy_bytes >= demand.copy_bytes }
}
pub mod action_packet {
    use super::*;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ActionPacketStatus { Pending, Text, NativeReady }
    #[derive(Debug)] pub enum ActionPacketFailure { Value(ValueError), Packet(PacketFailure) }
    #[derive(Debug)] pub struct PacketFailure { pub progress: RetainedCloneProgress }
    pub struct Packet { pub array: bool }
}
pub mod advance_producer {
    use super::*;
    pub struct AdvanceContext<'a, A: ArtifactApp> {
        pub request: &'a mut ArtifactReservedToolJobRequest<A>, pub packet: &'a mut Option<action_packet::Packet>,
        pub source: &'a mut Option<()>,
    }
}
pub mod success {
    use super::*;
    pub struct AdvanceHandoff { pub status: Option<action_packet::ActionPacketStatus>, pub binding: u8, pub slot: usize }
    impl AdvanceHandoff {
        pub fn status(&self) -> Option<action_packet::ActionPacketStatus> { self.status }
        pub fn matches_context<A: ArtifactApp>(&self, cx: &StepContext<'_>, context: &advance_producer::AdvanceContext<'_, A>) -> bool {
            self.binding == cx.binding && self.slot == std::ptr::from_ref(&*context.packet) as usize
        }
    }
}
pub mod lookup {
    pub mod discovery {
        use super::super::*;
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum WorksheetDiscoveryStep { Waiting, Complete, Refused(&'static str) }
        pub struct Authority;
        #[derive(Default)]
        pub struct WorksheetDiscoveryWork { pub authority: Option<Authority>, pub sealed: bool }
        impl WorksheetDiscoveryWork {
            pub fn is_sealed(&self) -> bool { self.sealed }
            pub fn terminal_is_empty(&self) -> bool { self.authority.is_none() }
            pub fn preview_input_borrowed(&mut self, _: WorksheetReadView<'_>, _: &mut StepContext<'_>) -> Result<&mut Option<Authority>, ValueError> {
                Ok(&mut self.authority)
            }
        }
    }
}
