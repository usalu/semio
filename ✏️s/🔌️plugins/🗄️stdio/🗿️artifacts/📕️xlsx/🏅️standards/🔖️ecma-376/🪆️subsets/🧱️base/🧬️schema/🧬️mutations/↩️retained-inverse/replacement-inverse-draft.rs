//! ↩️ Paid preparation of an exact whole-cell replacement inverse.
use super::{ReplacementCellRevision, ReplacementCellSources, ReplacementInverseFrame, ReplacementInverseParts, ReplacementInverseRow, ReplacementSelectionSources, StoreOriginalCellCapture, StoreReplacementSelection};
use super::drive::{reserve, stage_text, text_demand};
use semio_framework_replication_retained::{retained::{conclude, Done, Flight, Reply}, retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneClose, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_insert::{ScalarInverseBacking, ScalarInverseParts, close_scalar_inverse_parts, scalar_inverse_parts_close_demand};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::{ManuallyDrop, size_of, take};

type Source = (u64, usize, usize, usize);
/// 🪢 Original selected worksheet sources and the already-authenticated authored replacement.
#[derive(Clone, Copy)]
pub struct ReplacementInverseSources<'a> {
    pub snapshot: RetainedCloneRef<'a, XlsxSnapshot>, pub selection: ReplacementSelectionSources<'a>,
    pub address: RetainedCloneRef<'a, XlsxCellAddress>, pub worksheet: RetainedCloneRef<'a, XmlNode>,
    pub before: RetainedCloneRef<'a, XmlNode>, pub after: RetainedCloneRef<'a, XmlNode>, pub path: [usize; 3],
}
impl<'a> ReplacementInverseSources<'a> {
    fn identities(self) -> [Source; 5] { [self.snapshot.reference_identity(), self.address.reference_identity(), self.worksheet.reference_identity(), self.before.reference_identity(), self.after.reference_identity()] }
    fn cells(self) -> ReplacementCellSources<'a, 'a, 'a> { ReplacementCellSources { worksheet: self.worksheet, before: self.before, after: self.after, path: self.path } }
}

#[derive(Clone, Copy)] enum Stage { CaptureBirth, Capture, CaptureTransfer, Path, Namespace, LocalName, Token, Coordinates, Backing, BackingTransfer, FrameBirth, Frame, FrameHandback, Ready }

/// 🧳 Retains all original fields and their staged inverse until paid transfer or cancellation.
pub struct StoreReplacementInverseDraft<M: ReplacementInverseRow<XlsxCellValue> + semio_framework_value::retirement::RetireOwned> {
    sources: [Source; 5], path: [usize; 3], issuer: OriginalSourceTurnIssuerIdentity, hash: u64, expected_path_length: usize, expected_namespace_length: usize,
    capture: Option<StoreOriginalCellCapture>, parts: ManuallyDrop<Option<ReplacementInverseParts<M, XlsxCellValue>>>,
    backing: ScalarInverseBacking<M>, frame: Option<ReplacementInverseFrame<M, XlsxCellValue>>,
    result: ManuallyDrop<Option<Vec<M>>>, retirement: RetainedCloneClose, flight: Flight, closing: bool, capture_closing: bool, delivered: bool, closed: bool,
}

impl<M: ReplacementInverseRow<XlsxCellValue> + semio_framework_value::retirement::RetireOwned> StoreReplacementInverseDraft<M> {
    /// 📏 Quotes fixed owner birth and the original revision-token observation.
    pub fn receive_quote() -> (RetirementDemand, u64) { (fixed(size_of::<Option<Self>>() + size_of::<u64>()), 10) }
    /// 📥 Binds the exact Store selection, worksheet sources and proven post-replacement revision.
    pub fn receive(selection: &StoreReplacementSelection, sources: ReplacementInverseSources<'_>, proof: &ReplacementCellRevision, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(fault()); }
            let (demand, work) = Self::receive_quote();
            if !funded(effect, demand, work)? { return Ok(None); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
            let target = selection.accepted(sources.snapshot, sources.selection)?;
            if target.position_in(sources.snapshot, sources.address).is_none_or(|position| position.path != sources.path) { return Err(fault()); }
            let token = proof.token(sources.snapshot, sources.cells(), effect);
            let (hash, mark) = token.result?.ok_or_else(fault)?;
            if token.work != 4 || !effect.performed(6)? { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { sources: sources.identities(), path: sources.path, issuer, hash, expected_path_length: sources.address.get().part_path.len(), expected_namespace_length: sources.address.get().namespace_uri.len(), capture: None,
                parts: ManuallyDrop::new(Some(ReplacementInverseParts { address: ScalarInverseParts { part_path: None, node_path: Vec::new(), namespace: None, local_name: None, revision: None, rows: Vec::new() }, original: None, value: None })),
                backing: Default::default(), frame: None, result: ManuallyDrop::new(None), retirement: RetainedCloneClose::vacant(), flight: Default::default(), closing: false, capture_closing: false, delivered: false, closed: false });
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
    fn check(&self, selection: &StoreReplacementSelection, sources: ReplacementInverseSources<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.sources != sources.identities() || self.path != sources.path || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if selection.accepted(sources.snapshot, sources.selection)?.position_in(sources.snapshot, sources.address).is_none_or(|position| position.path != self.path) { return Err(fault()); }
        Ok(())
    }
    fn stage(&self) -> Result<Stage, ValueError> {
        if self.closing { return Err(fault()); }
        if self.frame.is_some() { return Ok(if self.result.is_some() { Stage::FrameHandback } else { Stage::Frame }); }
        if self.result.is_some() || self.delivered { return Ok(Stage::Ready); }
        let parts = self.parts.as_ref().ok_or_else(fault)?;
        if parts.original.is_none() {
            return Ok(match self.capture.as_ref() { None => Stage::CaptureBirth, Some(capture) if capture.ready() => Stage::CaptureTransfer, Some(_) => Stage::Capture });
        }
        if parts.address.part_path.as_ref().is_none_or(|s| s.len() != self.path_length()) { return Ok(Stage::Path); }
        if parts.address.namespace.as_ref().is_none_or(|s| s.len() != self.namespace_length()) { return Ok(Stage::Namespace); }
        if parts.address.local_name.as_deref() != Some("c") { return Ok(Stage::LocalName); }
        if parts.address.revision.as_ref().is_none_or(|s| s.len() != 16) { return Ok(Stage::Token); }
        if parts.address.node_path.len() != 3 { return Ok(Stage::Coordinates); }
        if parts.address.rows.capacity() == 0 { return Ok(if self.backing.next_demand().is_some() { Stage::Backing } else { Stage::BackingTransfer }); }
        Ok(Stage::FrameBirth)
    }
    fn path_length(&self) -> usize { self.expected_path_length }
    fn namespace_length(&self) -> usize { self.expected_namespace_length }

    /// 📏 Quotes the current original capture, address staging, native frame or handback.
    pub fn advance_quote(&self, selection: &StoreReplacementSelection, sources: ReplacementInverseSources<'_>, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.flight.idle() || self.closing { return Err(fault()); }
        if self.sources != sources.identities() || self.path != sources.path { return Err(fault()); }
        selection.accepted(sources.snapshot, sources.selection)?.position_in(sources.snapshot, sources.address).ok_or_else(fault)?;
        let parts = self.parts.as_ref();
        Ok(match self.stage()? {
            Stage::CaptureBirth => StoreOriginalCellCapture::receive_quote()?,
            Stage::Capture => self.capture.as_ref().ok_or_else(fault)?.advance_quote(selection, sources.snapshot, sources.selection, sources.before, body, maximum)?,
            Stage::CaptureTransfer => (StoreOriginalCellCapture::transfer_quote(), 1),
            Stage::Path | Stage::Namespace | Stage::LocalName | Stage::Token => {
                let parts = parts.ok_or_else(fault)?;
                let digits = digits(self.hash);
                let (source, target) = match self.stage()? {
                    Stage::Path => (sources.address.get().part_path.as_str(), &parts.address.part_path),
                    Stage::Namespace => (sources.address.get().namespace_uri.as_str(), &parts.address.namespace),
                    Stage::LocalName => ("c", &parts.address.local_name),
                    Stage::Token => (std::str::from_utf8(&digits).map_err(|_| fault())?, &parts.address.revision),
                    _ => return Err(fault()),
                };
                (text_demand(source, target)?, 1)
            }
            Stage::Coordinates => (RetirementDemand { capacity_bytes: 3 * size_of::<usize>(), ..fixed(size_of::<Vec<usize>>() + 3 * size_of::<usize>()) }, 4),
            Stage::Backing => (self.backing.next_demand().ok_or_else(fault)?, 1),
            Stage::BackingTransfer => (ScalarInverseBacking::<M>::transfer_demand(), 1),
            Stage::FrameBirth => ReplacementInverseFrame::<M, XlsxCellValue>::receive_quote(),
            Stage::Frame => self.frame.as_ref().ok_or_else(fault)?.advance_quote(usize::try_from(maximum.saturating_sub(4)).unwrap_or(usize::MAX))?,
            Stage::FrameHandback => (ReplacementInverseFrame::<M, XlsxCellValue>::handback_quote(), 1),
            Stage::Ready => (RetirementDemand::default(), 0),
        })
    }

    /// ⏭ Advances the selected original capture or exact post-replacement inverse frame.
    pub fn advance_into<'reply>(&mut self, selection: &StoreReplacementSelection, sources: ReplacementInverseSources<'_>, proof: &ReplacementCellRevision, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>, recover: bool) -> Result<Done<'reply>, ValueError> {
        self.check(selection, sources, effect)?;
        let stage = self.stage()?;
        if !recover {
            let (demand, work) = self.advance_quote(selection, sources, body, maximum)?;
            if work == 0 || work > maximum || !funded(effect, demand, work)? { return Ok(reply.complete(Ok(pending()))); }
        }
        let before = effect.performed_work(); let mut recorded = 0;
        if matches!(stage, Stage::Capture) {
            let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
                let capture = self.capture.as_mut().ok_or_else(fault)?;
                let step = retained_routed!(self.flight, effect, recover, 1, body, maximum, None, recorded, |child| capture.advance_into(selection, sources.snapshot, sources.selection, sources.before, body, maximum, effect, child, false), capture.advance_into(selection, sources.snapshot, sources.selection, sources.before, body, maximum, effect, child, true))?;
                Ok(RetainedCloneStep::Progress(step.progress()))
            })();
            return conclude(effect, before, result, recorded, |step| step.progress(), reply);
        }
        if recover || !self.flight.idle() { return Err(fault()); }
        let result: Result<RetainedCloneStep, ValueError> = (|| {
            match stage {
                Stage::CaptureBirth => { let turn = StoreOriginalCellCapture::receive(selection, sources.snapshot, sources.selection, sources.before, &mut self.capture, effect); Ok(step(turn.result?)) }
                Stage::CaptureTransfer => self.capture.as_mut().ok_or_else(fault)?.transfer(self.parts.as_mut().ok_or_else(fault)?, effect),
                Stage::Path | Stage::Namespace | Stage::LocalName | Stage::Token => {
                    let parts = self.parts.as_mut().ok_or_else(fault)?; let digits = digits(self.hash);
                    let (source, target) = match stage {
                        Stage::Path => (sources.address.get().part_path.as_str(), &mut parts.address.part_path),
                        Stage::Namespace => (sources.address.get().namespace_uri.as_str(), &mut parts.address.namespace),
                        Stage::LocalName => ("c", &mut parts.address.local_name),
                        Stage::Token => (std::str::from_utf8(&digits).map_err(|_| fault())?, &mut parts.address.revision),
                        _ => return Err(fault()),
                    };
                    stage_text(source, target, effect)
                }
                Stage::Coordinates => {
                    let parts = self.parts.as_mut().ok_or_else(fault)?;
                    if parts.address.node_path.capacity() != 0 { return Err(fault()); }
                    let bytes = 3 * size_of::<usize>();
                    let mut mark = reserve(bytes, size_of::<Vec<usize>>(), effect, |units| { let ok = parts.address.node_path.try_reserve_exact(units / size_of::<usize>()).is_ok(); (ok, parts.address.node_path.capacity() * size_of::<usize>()) })?;
                    if !effect.performed(3)? { return Err(fault().with_retained_progress(mark)); }
                    parts.address.node_path.extend_from_slice(&self.path); mark.copied_bytes = mark.copied_bytes.checked_add(bytes).ok_or_else(fault)?;
                    Ok(RetainedCloneStep::Complete(mark))
                }
                Stage::Backing => self.backing.advance(effect),
                Stage::BackingTransfer => self.backing.transfer(&mut self.parts.as_mut().ok_or_else(fault)?.address, effect),
                Stage::FrameBirth => { let turn = ReplacementInverseFrame::receive(proof, sources.snapshot, sources.cells(), sources.address, &mut self.parts, &mut self.frame, effect); Ok(step(turn.result?)) }
                Stage::Frame => { let turn = self.frame.as_mut().ok_or_else(fault)?.advance(sources.cells(), sources.address, &mut self.result, usize::try_from(maximum.saturating_sub(4)).unwrap_or(usize::MAX), effect); Ok(step(turn.result?)) }
                Stage::FrameHandback => { let turn = ReplacementInverseFrame::handback(&mut self.frame, &mut self.parts, effect); Ok(step(turn.result?)) }
                Stage::Ready | Stage::Capture => Err(fault()),
            }
        })();
        Ok(reply.complete(result.map(|turn| if self.ready() { RetainedCloneStep::Complete(turn.progress()) } else { RetainedCloneStep::Progress(turn.progress()) }).map_err(Into::into)))
    }

    /// ✅ Reports one fully framed inverse whose inner handback has settled.
    pub fn ready(&self) -> bool { !self.closing && self.frame.is_none() && self.result.is_some() && self.flight.idle() }
    /// 📏 Quotes moving the funded inverse vector to its caller.
    pub fn take_quote() -> RetirementDemand { fixed(2 * size_of::<Option<Vec<M>>>() + size_of::<bool>()) }
    /// 📤 Transfers the exact single-row inverse without allocating or cloning.
    pub fn take(&mut self, output: &mut Option<Vec<M>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.ready() || output.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        let demand = Self::take_quote(); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = self.result.take(); self.delivered = true; Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 🛑 Begins ordered source-free closure after the selected child has settled.
    pub fn begin_close_paid(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        if !self.flight.idle() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return RetainedWorkOutcome { result: Err(fault()), work: 0 }; }
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing, effect)
    }
    /// 📏 Quotes one frame handback, original field, backing or native-child close.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing || !self.flight.idle() { return Err(fault()); }
        if self.closed { return Ok((RetirementDemand::default(), 0)); }
        if self.frame.is_some() { return Ok((ReplacementInverseFrame::<M, XlsxCellValue>::handback_quote(), 1)); }
        if !self.retirement.is_empty() || self.result.is_some() { return owner_quote(&self.retirement, &self.result, body); }
        if let Some(parts) = self.parts.as_ref() {
            if parts.original.is_some() { return owner_quote(&self.retirement, &parts.original, body); }
            if parts.value.is_some() { return owner_quote(&self.retirement, &parts.value, body); }
            for field in [&parts.address.part_path, &parts.address.namespace, &parts.address.local_name, &parts.address.revision] {
                if let Some(value) = field { return Ok((release(size_of::<Option<String>>(), value.capacity()), 1)); }
            }
            if parts.address.node_path.capacity() != 0 { return Ok((release(size_of::<Vec<usize>>(), parts.address.node_path.capacity() * size_of::<usize>()), 1)); }
            let rows = scalar_inverse_parts_close_demand(&parts.address)?;
            if rows.release_bytes != 0 { return Ok((rows, 1)); }
        }
        let backing = self.backing.close_demand(); if backing.depth != 0 { return Ok((backing, 1)); }
        if let Some(capture) = self.capture.as_ref() {
            if !self.capture_closing { return Ok((fixed(2 * size_of::<bool>()), 2)); }
            if !capture.terminal_is_empty() { return capture.close_quote(body); }
            return Ok((StoreOriginalCellCapture::custody_demand(), 1));
        }
        Ok((fixed(size_of::<Option<ReplacementInverseParts<M, XlsxCellValue>>>() + size_of::<bool>()), 1))
    }
    /// 👶 Reports the selected native birth before its original close action.
    pub fn requires_original_birth(&self) -> bool {
        if !self.retirement.is_empty() { return self.retirement.requires_original_birth(); }
        self.capture_closing && self.capture.as_ref().is_some_and(StoreOriginalCellCapture::requires_original_birth)
    }
    /// 🪢 Reports whether the selected native child needs the original close loan.
    pub fn requires_original_control(&self) -> bool {
        if !self.retirement.is_empty() { return self.retirement.requires_original_control(); }
        self.capture_closing && self.capture.as_ref().is_some_and(StoreOriginalCellCapture::requires_original_control)
    }
    /// 👶 Advances the exact selected native birth.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.requires_original_birth() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        if !self.retirement.is_empty() { self.retirement.step_original_birth(original, grant) } else { self.capture.as_mut().expect("selected capture").close_original_birth_step(original, grant) }
    }
    /// ♻ Closes and recovers one selected child while retaining every other owned field.
    pub fn close_into<'reply>(&mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>, recover: bool) -> Result<Done<'reply>, ValueError> {
        if !self.closing || !self.flight.idle() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if !self.retirement.is_empty() { return match (original, recover) {
            (Some(loan), false) => self.retirement.step_original_into(loan, body, effect, reply.progress()),
            (Some(loan), true) => self.retirement.recover_step_original_into(loan, body, effect, reply.progress()),
            (None, false) => self.retirement.step_into(body, effect, reply.progress()),
            (None, true) => self.retirement.recover_step_into(body, effect, reply.progress()),
        }; }
        if self.frame.is_none() && self.result.is_none() && self.parts_empty() && self.backing.close_demand().depth == 0 && self.capture_closing {
            if let Some(capture) = self.capture.as_mut() {
                if !capture.terminal_is_empty() { return capture.close_into(original, body, effect, reply.progress(), recover); }
            }
        }
        if original.is_some() || recover { return Err(fault()); }
        let (demand, work) = self.close_quote(body)?;
        if work == 0 || !funded(effect, demand, work)? { return Ok(reply.complete(Ok(pending()))); }
        let result = if self.frame.is_some() { let turn = ReplacementInverseFrame::handback(&mut self.frame, &mut self.parts, effect); step(turn.result?) }
        else if self.result.is_some() { self.retirement.begin_granted(&mut self.result, effect).result?.unwrap_or_else(pending) }
        else if self.parts.as_ref().is_some_and(|parts| parts.original.is_some()) { self.retirement.begin_granted(&mut self.parts.as_mut().ok_or_else(fault)?.original, effect).result?.unwrap_or_else(pending) }
        else if self.parts.as_ref().is_some_and(|parts| parts.value.is_some()) { self.retirement.begin_granted(&mut self.parts.as_mut().ok_or_else(fault)?.value, effect).result?.unwrap_or_else(pending) }
        else if !self.parts_empty() { self.close_parts(effect)? }
        else if self.backing.close_demand().depth != 0 { self.backing.close(effect)? }
        else if !self.capture_closing && self.capture.is_some() {
            let mut mark = self.capture.as_mut().ok_or_else(fault)?.begin_close_paid(effect).result?;
            if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); }
            self.capture_closing = true; mark.copied_bytes = mark.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(fault)?;
            RetainedCloneStep::Progress(mark)
        } else if self.capture.is_some() { StoreOriginalCellCapture::retire(&mut self.capture, effect)? }
        else { if !effect.performed(1)? { return Err(fault()); } *self.parts = None; self.closed = true; RetainedCloneStep::Complete(progress(demand)) };
        Ok(reply.complete(Ok(if self.closed { RetainedCloneStep::Complete(result.progress()) } else { RetainedCloneStep::Progress(result.progress()) })))
    }
    fn parts_empty(&self) -> bool {
        self.parts.as_ref().is_none_or(|parts| parts.original.is_none() && parts.value.is_none() && parts.address.part_path.is_none() && parts.address.namespace.is_none() && parts.address.local_name.is_none() && parts.address.revision.is_none() && parts.address.node_path.capacity() == 0 && parts.address.rows.capacity() == 0)
    }
    fn close_parts(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let parts = self.parts.as_mut().ok_or_else(fault)?;
        for field in [&mut parts.address.part_path, &mut parts.address.namespace, &mut parts.address.local_name, &mut parts.address.revision] {
            if let Some(value) = field.as_ref() { let demand = release(size_of::<Option<String>>(), value.capacity()); if !effect.performed(1)? { return Err(fault()); } drop(field.take()); let mut mark = progress(demand); mark.released_bytes = demand.release_bytes; return Ok(RetainedCloneStep::Progress(mark)); }
        }
        if parts.address.node_path.capacity() != 0 { let demand = release(size_of::<Vec<usize>>(), parts.address.node_path.capacity() * size_of::<usize>()); if !effect.performed(1)? { return Err(fault()); } drop(take(&mut parts.address.node_path)); let mut mark = progress(demand); mark.released_bytes = demand.release_bytes; return Ok(RetainedCloneStep::Progress(mark)); }
        close_scalar_inverse_parts(&mut parts.address, effect)
    }
    /// 🏁 Reports complete ordered closure of all original and inverse custody.
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.flight.idle() && self.frame.is_none() && self.result.is_none() && self.parts.is_none() && self.capture.is_none() && self.retirement.is_empty() }
}
impl<M: ReplacementInverseRow<XlsxCellValue> + semio_framework_value::retirement::RetireOwned> Drop for StoreReplacementInverseDraft<M> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "replacement inverse draft requires paid retirement");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.parts); ManuallyDrop::drop(&mut self.result); } }
    }
}
fn owner_quote<T: semio_framework_value::retirement::RetireOwned>(owner: &RetainedCloneClose, value: &Option<T>, body: usize) -> Result<(RetirementDemand, u64), ValueError> { Ok((owner.next_owner_demands::<T>(value.is_some(), &None, body)?, owner.next_owner_work::<T>(value.is_some(), &None, body)?)) }
fn digits(hash: u64) -> [u8; 16] { let alphabet = b"0123456789abcdef"; std::array::from_fn(|index| alphabet[((hash >> (60 - 4 * index)) & 15) as usize]) }
fn step(value: Option<RetainedCloneProgress>) -> RetainedCloneStep { value.map_or_else(pending, RetainedCloneStep::Complete) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn release(copy_bytes: usize, release_bytes: usize) -> RetirementDemand { RetirementDemand { release_bytes, ..fixed(copy_bytes) } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fault() -> ValueError { ValueError::invariant("replacement inverse draft changed its original sources, action, or paid custody") }
