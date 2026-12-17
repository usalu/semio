//! 🧭️ Owns the worksheet and text frontiers alongside the stable clipboard packet.
use super::{text_work::{NativePasteTextWork, TextWorkStep}, worksheet_work::{NativePasteWorksheetWork, NativeWorksheetStep}};
use semio_framework_value::ValueError;
use semio_plugin::{ArtifactApp, ArtifactReservedSnapshotGuard, ArtifactReservedToolJobRequest, retained_command::__job::{
    InteractiveJobCloseStep, OriginalTurnFailure, StepContext,
}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_native_ingress::{
    advance_producer::AdvanceContext, fault_close::{NativePasteCloseFaults, NativePasteCloseStep},
    ingress_owner::{NativeIngressStep, NativePasteIngress}, success::AdvanceHandoff,
};
use semio_s_artifact_stdio_xlsx_base_native_packet::{
    action_packet::{ActionPacketFailure, PastePlacement},
    text::{FundedClipboardRows, action::TextFailure},
};
use std::pin::Pin;

/// 🚦 Reports the live paste frontier without moving the packet or the prepared worksheet.
pub(super) enum PastePreparationStep {
    Pending,
    ArrayReady,
    NativeReady,
    TextReady,
    TextFault,
    WorksheetFault(ActionPacketFailure),
    WorksheetRefused(&'static str),
    IngressFault(NativeIngressStep),
}

/// 📦 Preserves the packet until all text, worksheet and error custody has returned.
pub(super) struct NativePastePreparation<A: ArtifactApp<Snapshot = XlsxSnapshot>> {
    ingress: NativePasteIngress<A>,
    worksheet: NativePasteWorksheetWork,
    text: NativePasteTextWork,
    close_faults: NativePasteCloseFaults,
}

impl<A: ArtifactApp<Snapshot = XlsxSnapshot>> Default for NativePastePreparation<A> {
    fn default() -> Self {
        Self { ingress: Default::default(), worksheet: Default::default(), text: Default::default(), close_faults: Default::default() }
    }
}

impl<A: ArtifactApp<Snapshot = XlsxSnapshot>> NativePastePreparation<A> {
    /// ⏭️ Drives the document-qualified preparation or the original text grammar for this packet.
    pub(super) fn advance(
        self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, guard: &mut ArtifactReservedSnapshotGuard,
        depth: usize, cx: &mut StepContext<'_>,
    ) -> Result<PastePreparationStep, OriginalTurnFailure> {
        let this = unsafe { self.get_unchecked_mut() };
        let mut ingress = unsafe { Pin::new_unchecked(&mut this.ingress) };
        let step = ingress.as_mut().advance(request, depth, cx)?;
        match step {
            NativeIngressStep::Pending => Ok(PastePreparationStep::Pending),
            NativeIngressStep::NativeReady => ingress.with_ready_packet(request, depth, cx, |handoff, context, cx| {
                Ok(match this.worksheet.advance(handoff, context, guard, cx)? {
                    None | Some(Ok(NativeWorksheetStep::Pending)) => PastePreparationStep::Pending,
                    Some(Ok(NativeWorksheetStep::ArrayReady)) => PastePreparationStep::ArrayReady,
                    Some(Ok(NativeWorksheetStep::Indexed)) => PastePreparationStep::NativeReady,
                    Some(Ok(NativeWorksheetStep::Refused(reason))) => PastePreparationStep::WorksheetRefused(reason),
                    Some(Err(error)) => PastePreparationStep::WorksheetFault(error),
                })
            }),
            NativeIngressStep::TextReady => ingress.with_ready_packet(request, depth, cx, |handoff, context, cx| {
                Ok(match this.text.advance(handoff, context, cx)? {
                    TextWorkStep::Pending => PastePreparationStep::Pending,
                    TextWorkStep::Ready => PastePreparationStep::TextReady,
                    TextWorkStep::Fault => PastePreparationStep::TextFault,
                })
            }),
            fault => Ok(PastePreparationStep::IngressFault(fault)),
        }
    }

    /// 🪢 Lends the live packet together with its bound worksheet worker for array or scalar authoring.
    pub(super) fn with_native<R>(
        self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, depth: usize, cx: &mut StepContext<'_>,
        run: impl FnOnce(&AdvanceHandoff, &mut AdvanceContext<'_, A>, &mut NativePasteWorksheetWork, &mut StepContext<'_>)
            -> Result<R, OriginalTurnFailure>,
    ) -> Result<R, OriginalTurnFailure> {
        let this = unsafe { self.get_unchecked_mut() };
        if this.worksheet.terminal_is_empty() { return Err(invalid().into()); }
        let ingress = unsafe { Pin::new_unchecked(&mut this.ingress) };
        ingress.with_ready_packet(request, depth, cx, |handoff, context, cx| {
            if handoff.status() != Some(semio_s_artifact_stdio_xlsx_base_native_packet::action_packet::ActionPacketStatus::NativeReady) {
                return Err(invalid().into());
            }
            run(handoff, context, &mut this.worksheet, cx)
        })
    }

    /// 📚 Returns the ready tab-separated rows with the original placement.
    pub(super) fn text(self: Pin<&Self>) -> Option<(&FundedClipboardRows, &PastePlacement)> {
        self.get_ref().text.ready()
    }

    /// 🚨 Returns the exact original parser refusal before closure begins.
    pub(super) fn text_fault(self: Pin<&Self>) -> Option<&TextFailure> { self.get_ref().text.fault() }

    /// ♻️ Returns child text and worksheet state before retiring the original packet and arguments.
    pub(super) fn close(
        self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, guard: &ArtifactReservedSnapshotGuard,
        depth: usize, cx: &mut StepContext<'_>,
    ) -> Result<NativePasteCloseStep, OriginalTurnFailure> {
        if !cx.original_retirement_active() { return Err(invalid().into()); }
        let this = unsafe { self.get_unchecked_mut() };
        let ingress = unsafe { Pin::new_unchecked(&mut this.ingress) };
        if !this.worksheet.terminal_is_empty() {
            ingress.with_ready_packet(request, depth, cx, |handoff, context, cx| {
                this.worksheet.close(handoff, context, guard, cx)
            })?;
            return Ok(NativePasteCloseStep::Pending);
        }
        if !this.text.terminal_is_empty() {
            let _: InteractiveJobCloseStep = this.text.close(cx)?;
            return Ok(NativePasteCloseStep::Pending);
        }
        ingress.close(request, depth, &mut this.close_faults, cx)
    }

    /// 🧾 Lends the owned close faults to the reserved job that reports and returns them.
    pub(super) fn close_faults(self: Pin<&mut Self>) -> &mut NativePasteCloseFaults {
        &mut unsafe { self.get_unchecked_mut() }.close_faults
    }
}

fn invalid() -> ValueError { ValueError::invariant("native paste preparation changed its packet custody") }
