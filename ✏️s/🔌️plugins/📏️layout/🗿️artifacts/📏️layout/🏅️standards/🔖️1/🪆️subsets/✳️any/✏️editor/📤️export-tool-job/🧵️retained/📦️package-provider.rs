//! 📦️ A live original lease lends one immutable remote page at a time to the archive.

use std::{mem::size_of, sync::{RwLock, atomic::{AtomicU64, Ordering}}};
use semio_framework_job::{Generation, OperationId, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneRef, RetainedCloneSource, StagedSourceAdmission};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_plugin::RetainedOriginalHost;
use crate::asset_source::{
    PackageAssetBytes, PackageAssetPosition, PackageAssetProvider, PackageAssetRead, PackageAssetRequest,
    coordinator::{AssetSourceIdentity, PackageAssetPass, PackageAssetProviderWork, RetainedPackageAssetProvider},
};

use super::{invalid, package_stream::{OriginalAnswer, OriginalDescriptor, OriginalPage, OriginalRound, OriginalStep, page_length}};

struct StreamPage(RwLock<Option<OriginalPage>>);

#[derive(semio_framework_value::RetireOwned)]
pub struct StreamBytes {
    length: usize,
    page: StreamPage,
}

impl StreamBytes {
    fn new(length: usize) -> Self { Self { length, page: StreamPage(RwLock::new(None)) } }

    fn has_page(&self, pass: PackageAssetPass, offset: usize) -> bool {
        self.page.0.read().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().is_some_and(|page| {
            page.contains(pass, offset) || page.header.offset == 0 && page.header.length == self.length && offset < self.length
        })
    }

    fn page_release_bytes(&self) -> usize {
        self.page.0.read().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().map_or(0, OriginalPage::capacity)
    }
}

impl RetireOwned for StreamPage {
    type RetirementCursor = <Option<Vec<u8>> as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        self.0.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner).map(OriginalPage::into_frame).retirement_seed()
    }
    fn controlled_retirement_supported() -> bool { true }
}

impl ByteReadSource for StreamBytes {
    fn byte_len(&self) -> usize { self.length }
    fn contiguous_bytes(&self) -> Option<&[u8]> { (self.length == 0).then_some(&[]) }
    fn byte_at(&self, index: usize) -> Option<u8> {
        let mut byte = [0];
        (self.read_bytes(index, &mut byte) == 1).then_some(byte[0])
    }
    fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize {
        self.page.0.read().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().map_or(0, |page| page.read(offset, output))
    }
}

impl PackageAssetBytes for StreamBytes {
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], _: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> {
        let copied = self.read_bytes(offset, output);
        if copied == 0 { return Err(invalid("package original page must be prepared before its loan")); }
        Ok(Some(copied))
    }
}

type Source = RetainedCloneSource<StreamBytes>;
type Admission = StagedSourceAdmission<StreamBytes, StreamBytes>;

pub struct HostPackageProvider {
    identity: u64,
    operation: OperationId,
    generation: Generation,
    binding: OriginalSourceBinding,
    host: ControlledRetirement<RetainedOriginalHost>,
    link: Option<usize>,
    owner: Option<u64>,
    descriptor: Option<OriginalDescriptor>,
    progress: Option<(u64, u64)>,
    round: Option<OriginalRound>,
    polling: bool,
    page: Option<OriginalPage>,
    admission: ControlledRetirement<Option<Admission>>,
    source: ControlledRetirement<Option<Source>>,
}

pub struct HostPackageProviderTurn<'a> {
    pub provider: &'a mut HostPackageProvider,
    pub document: &'a str,
}

impl HostPackageProvider {
    pub fn new(host: &RetainedOriginalHost, cx: &StepContext<'_>) -> Result<Self, ValueError> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let identity = NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
            .map_err(|_| invalid("package original provider identities exhausted"))?;
        Ok(Self {
            identity, operation: cx.operation(), generation: cx.generation(), binding: OriginalSourceBinding::borrow(cx),
            host: ControlledRetirement::retain(host.alias()), link: None, owner: None, descriptor: None, progress: None,
            round: None, polling: false, page: None, admission: ControlledRetirement::retain(None), source: ControlledRetirement::retain(None),
        })
    }

    pub fn identity(&self) -> u64 { self.identity }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.operation != cx.operation() || self.generation != cx.generation() || !self.binding.matches(cx) {
            return Err(invalid("package original provider changed its original work"));
        }
        Ok(())
    }

    fn live_source(&self) -> Option<&Source> { self.source.original()?.as_ref() }

    fn page_ready(&self, pass: PackageAssetPass, offset: usize) -> bool {
        self.live_source().and_then(|source| source.try_borrow().ok()).is_some_and(|read| read.get().has_page(pass, offset))
    }

    pub fn quote(&self, request: &PackageAssetRequest<'_>, document: &str, work: PackageAssetProviderWork) -> Result<Option<RetirementDemand>, ValueError> {
        let body = 0;
        if let Some(round) = self.round.as_ref() { return round.demand(document, &request.link()?.id, self.owner, body).map(Some); }
        match work {
            PackageAssetProviderWork::Open => {
                if let Some(admission) = self.admission.original().and_then(Option::as_ref) {
                    if admission.terminal_is_empty() { return Ok(Some(fixed(size_of::<Option<Admission>>()))); }
                    return admission.next_owned_demand().map(Some);
                }
                if self.live_source().is_some() { return Ok(None); }
                Ok(Some(fixed(size_of::<Option<OriginalRound>>() + size_of::<Option<usize>>())))
            }
            PackageAssetProviderWork::Pull { pass, offset, .. } => {
                if self.page_ready(pass, offset) { return Ok(None); }
                if self.page.is_some() {
                    let source = self.live_source().ok_or_else(|| invalid("package original page source is absent"))?;
                    let release_bytes = source.try_borrow()?.get().page_release_bytes();
                    return Ok(Some(RetirementDemand { release_bytes, ..fixed(2 * size_of::<Option<OriginalPage>>()) }));
                }
                Ok(Some(fixed(size_of::<Option<OriginalRound>>())))
            }
            PackageAssetProviderWork::Close { .. } => {
                if self.link.is_none() { return Ok(None); }
                if self.owner.is_some() { return Ok(Some(fixed(size_of::<Option<OriginalRound>>()))); }
                if !self.source.terminal_is_empty() { return self.source.next_demand(body).map(Some); }
                Ok(Some(fixed(size_of::<Self>())))
            }
        }
    }

    fn one_round(&mut self, step: OriginalStep, document: &str, link_id: &str, hash: [u8; 32], cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let Some(round) = self.round.as_mut() else {
            self.round = Some(OriginalRound::new(step));
            return debit(cx, fixed(size_of::<Option<OriginalRound>>() + usize::from(step == OriginalStep::Open) * size_of::<Option<usize>>()));
        };
        if round.step() != step { return Err(invalid("package original producer changed its active effect").into()); }
        let host = self.host.original().ok_or_else(|| invalid("package original host lost its authority"))?;
        let Some(answer) = round.advance(host, document, link_id, hash, self.owner, self.polling, cx)? else { return Ok(()); };
        self.round = None;
        match answer {
            OriginalAnswer::Pending { owner, verified, total } => {
                if step == OriginalStep::Open && self.progress.is_some_and(|(previous, length)| length != 0 && total != length || verified < previous) {
                    return Err(invalid("package original host progress changed or moved backwards").into());
                }
                self.owner = Some(owner);
                if step == OriginalStep::Open { self.progress = Some((verified, total)); }
                self.polling = true;
            }
            OriginalAnswer::Opened(descriptor) => {
                if self.progress.is_some_and(|(_, total)| total != 0 && total != descriptor.length as u64) {
                    return Err(invalid("package original opened length differs from its progress").into());
                }
                self.owner = Some(descriptor.owner);
                self.descriptor = Some(descriptor);
                self.polling = false;
                *self.admission.original_mut().ok_or_else(|| invalid("package original admission is closing"))? =
                    Some(StagedSourceAdmission::borrowed(StreamBytes::new(descriptor.length)));
            }
            OriginalAnswer::Page(page) => {
                self.page = Some(page);
                self.polling = false;
            }
            OriginalAnswer::Closed => {
                self.owner = None;
                self.polling = false;
            }
        }
        Ok(())
    }

    fn prepare(&mut self, request: &PackageAssetRequest<'_>, document: &str, work: PackageAssetProviderWork, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate(cx)?;
        if self.link.is_some_and(|link| link != request.link_index) { return Err(invalid("package original provider changed its link").into()); }
        let link = request.link()?;
        let hash = original_hash(&link.hash)?;
        match work {
            PackageAssetProviderWork::Open => {
                if let Some(admission) = self.admission.original_mut().and_then(Option::as_mut) {
                    if admission.terminal_is_empty() {
                        *self.admission.original_mut().unwrap() = None;
                        return debit(cx, fixed(size_of::<Option<Admission>>()));
                    }
                    let source = self.source.original_mut().ok_or_else(|| invalid("package original source is closing"))?;
                    let grant = cx.retained_grant();
                    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| admission.advance_owned(source, effect))? else { return Ok(()); };
                    cx.consume_work(work);
                    super::paid(cx, result.result, |step| step.progress())?;
                    return Ok(());
                }
                self.link = Some(request.link_index);
                self.one_round(OriginalStep::Open, document, &link.id, hash, cx)
            }
            PackageAssetProviderWork::Pull { identity, pass, offset } => {
                let read = self.loan(request, identity)?;
                let length = read.get().byte_len();
                if self.page.is_some() {
                    let source = self.source.original().and_then(Option::as_ref).ok_or_else(|| invalid("package original source disappeared"))?;
                    let bytes = source.try_borrow()?.get();
                    let mut page = bytes.page.0.write().unwrap_or_else(std::sync::PoisonError::into_inner);
                    let released = page.as_ref().map_or(0, OriginalPage::capacity);
                    *page = self.page.take();
                    drop(page);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * size_of::<Option<OriginalPage>>(), released_bytes: released, ..Default::default() })?;
                    cx.consume_fuel(1);
                    return Ok(());
                }
                self.one_round(OriginalStep::Pull { pass, offset, length: page_length(length, offset)? }, document, &link.id, hash, cx)
            }
            PackageAssetProviderWork::Close { .. } => {
                if self.owner.is_some() { return self.one_round(OriginalStep::Close, document, &link.id, hash, cx); }
                if !self.source.terminal_is_empty() { return retire_owner(&mut self.source, cx); }
                self.source = ControlledRetirement::retain(None);
                self.link = None;
                self.descriptor = None;
                self.progress = None;
                debit(cx, fixed(size_of::<Self>()))
            }
        }
    }

    fn loan<'a>(&'a self, request: &PackageAssetRequest<'_>, identity: AssetSourceIdentity) -> Result<RetainedCloneRef<'a, StreamBytes>, ValueError> {
        if self.link != Some(request.link_index) { return Err(invalid("package original retained loan changed links")); }
        let read = self.live_source().ok_or_else(|| invalid("package original source is absent"))?.try_borrow()?;
        if read.reference_identity() != identity { return Err(invalid("package original retained loan changed owner")); }
        Ok(read)
    }

    pub fn waiting(&self) -> bool { self.round.as_ref().is_some_and(OriginalRound::waiting) }

    pub fn stage(&self) -> (&'static str, &'static [u8]) {
        match self.round.as_ref().map(OriginalRound::step) {
            Some(OriginalStep::Open) => ("layout.export.original.verify", r#"{"en":"Verifying image original","de":"Bildoriginal wird geprüft"}"#.as_bytes()),
            Some(OriginalStep::Pull { pass: PackageAssetPass::Scan, .. }) => ("layout.export.original.scan", r#"{"en":"Reading image original","de":"Bildoriginal wird gelesen"}"#.as_bytes()),
            Some(OriginalStep::Pull { pass: PackageAssetPass::Replay, .. }) => ("layout.export.original.archive", r#"{"en":"Writing image into package","de":"Bild wird ins Paket geschrieben"}"#.as_bytes()),
            Some(OriginalStep::Close) => ("layout.export.original.release", r#"{"en":"Releasing image original","de":"Bildoriginal wird freigegeben"}"#.as_bytes()),
            None => ("layout.export.original", b""),
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.round.is_none() && self.owner.is_none() && self.page.is_none() && self.admission.terminal_is_empty() && self.source.terminal_is_empty() && self.host.terminal_is_empty()
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(round) = self.round.as_ref() {
            if round.step() == OriginalStep::Close && self.owner.is_some() { return round.demand("", "", self.owner, body); }
            if round.terminal_is_empty() { return Ok(fixed(size_of::<Option<OriginalRound>>())); }
            return round.close_demand(body);
        }
        if self.owner.is_some() { return Ok(fixed(size_of::<Option<OriginalRound>>())); }
        if let Some(page) = self.page.as_ref() {
            return Ok(RetirementDemand { release_bytes: page.capacity(), ..fixed(size_of::<Option<OriginalPage>>()) });
        }
        if !self.admission.terminal_is_empty() { return self.admission.next_demand(body); }
        if !self.source.terminal_is_empty() { return self.source.next_demand(body); }
        self.host.next_demand(body)
    }

    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate(cx)?;
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) || cx.retirement_should_yield() { return Ok(()); }
        if let Some(round) = self.round.as_mut() {
            if round.step() == OriginalStep::Close && self.owner.is_some() {
                let host = self.host.original().ok_or_else(|| invalid("package original host has retired"))?;
                match round.advance(host, "", "", [0; 32], self.owner, self.polling, cx) {
                    Ok(Some(OriginalAnswer::Pending { .. })) => {
                        self.round = Some(OriginalRound::new(OriginalStep::Close));
                        self.polling = true;
                    }
                    Ok(Some(OriginalAnswer::Closed)) => {
                        self.round = None;
                        self.owner = None;
                        self.polling = false;
                    }
                    Ok(None) => {}
                    Ok(Some(_)) | Err(_) => self.owner = None,
                }
                return Ok(());
            }
            if round.terminal_is_empty() {
                self.round = None;
                return debit(cx, demand);
            }
            if self.owner.is_none() && round.step() == OriginalStep::Open {
                let before = cx.retained_progress();
                self.owner = round.collect_for_close(cx)?;
                if cx.retained_progress() != before { return Ok(()); }
            }
            return round.close(cx);
        }
        if self.owner.is_some() {
            self.round = Some(OriginalRound::new(OriginalStep::Close));
            self.polling = false;
            return debit(cx, demand);
        }
        if let Some(page) = self.page.take() {
            let released = page.capacity();
            drop(page);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(());
        }
        if !self.admission.terminal_is_empty() { return retire_owner(&mut self.admission, cx); }
        if !self.source.terminal_is_empty() { return retire_owner(&mut self.source, cx); }
        retire_owner(&mut self.host, cx)
    }
}

impl PackageAssetProvider for HostPackageProviderTurn<'_> {
    type Bytes = StreamBytes;

    fn read<'a>(&'a self, request: &PackageAssetRequest<'_>, _: &mut StepContext<'_>) -> Result<PackageAssetRead<'a, Self::Bytes>, OriginalTurnFailure> {
        if self.provider.link != Some(request.link_index) { return Err(invalid("package original provider has a different link").into()); }
        self.provider.live_source().map_or(Ok(PackageAssetRead::Pending), |source| Ok(PackageAssetRead::Ready(source.try_borrow()?)))
    }
}

impl RetainedPackageAssetProvider for HostPackageProviderTurn<'_> {
    fn retained_provider_identity(&self) -> u64 { self.provider.identity }

    fn borrow_retained<'a>(&'a self, request: &PackageAssetRequest<'_>, identity: AssetSourceIdentity) -> Result<RetainedCloneRef<'a, Self::Bytes>, ValueError> {
        self.provider.loan(request, identity)
    }

    fn retained_work_demand(&self, request: &PackageAssetRequest<'_>, work: PackageAssetProviderWork) -> Result<Option<RetirementDemand>, ValueError> {
        self.provider.quote(request, self.document, work)
    }

    fn advance_retained_work(&mut self, request: &PackageAssetRequest<'_>, work: PackageAssetProviderWork, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.provider.prepare(request, self.document, work, cx)
    }
}

fn original_hash(text: &str) -> Result<[u8; 32], ValueError> {
    fn digit(byte: u8) -> Option<u8> { match byte { b'0'..=b'9' => Some(byte - b'0'), b'a'..=b'f' => Some(byte - b'a' + 10), _ => None } }
    let text = text.strip_prefix("blake3:").filter(|hex| hex.len() == 64).ok_or_else(|| invalid("package original link lacks a valid BLAKE3 address"))?;
    let mut hash = [0; 32];
    for (out, pair) in hash.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
        *out = digit(pair[0]).zip(digit(pair[1])).map(|(hi, lo)| hi * 16 + lo).ok_or_else(|| invalid("package original link address is malformed"))?;
    }
    Ok(hash)
}

pub(super) fn open_publication_bytes() -> usize { size_of::<Option<Admission>>() + size_of::<Option<OriginalDescriptor>>() }

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn debit(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

fn retire_owner<T: RetireOwned>(owner: &mut ControlledRetirement<T>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let body = cx.retained_grant().maximum_copy_bytes;
    let demand = owner.next_demand(body)?;
    semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
    Ok(())
}
