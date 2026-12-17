import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {mkdir} from "node:fs/promises";
const ticket=dirname(fileURLToPath(import.meta.url));
const source=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs");
const live=await Bun.file(source).text();
const begin=live.indexOf("enum ColdDocumentPairPhase {");
const end=live.indexOf("pub struct ColdDocumentPairLoad {");
if(begin<0||end<0||begin>=end)throw Error("cold pair owner anchors changed");
let owner=live.slice(begin,end);
owner=owner.replace("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nstruct ColdDocumentPairCloseStep", "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nstruct ColdDocumentPairCloseStep");
const prelude=`extern crate semio_os_kernel as store;
use std::cell::RefCell;
use std::rc::Rc;
use semio_framework::kernel::{ActorInstanceLifetime, ColdDocumentPairCursor, ColdDocumentPairHeader, ColdDocumentPairPage, COLD_PAIR_PAGE_MAXIMUM_BYTES};
`;
const authority=`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColdDocumentPairCloseStep { pub wiped_bytes: usize, pub closed: bool }

/// 🧊️ Exact private owner of a validated cold document pair.
pub struct ColdPairAuthority { owner: ColdDocumentPairOwner, gate: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>, pending: Option<ColdPairLoadingLease>, gate_binding: Option<semio_framework_job::OriginalSourceBinding>, issued: bool }

/// 🎟️ A lease issued only for a verified owner entering Loading.
pub struct ColdPairLoadingLease { gate: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>, lifetime: ActorInstanceLifetime, generation: u64, binding: semio_framework_job::OriginalSourceBinding }

impl ColdPairAuthority {
    pub fn reserve(header: ColdDocumentPairHeader) -> Result<Self, &'static str> {
        Ok(Self { owner: ColdDocumentPairOwner::reserve(header)?, gate: None, pending: None, gate_binding: None, issued: false })
    }
    pub fn header(&self) -> &ColdDocumentPairHeader { &self.owner.header }
    pub fn files(&self) -> Rc<store::os_store::serialization::ArtifactPackFiles> { Rc::clone(&self.owner.files) }
    pub fn owns_files(&self, files: &Rc<store::os_store::serialization::ArtifactPackFiles>) -> bool { Rc::ptr_eq(&self.owner.files, files) }
    pub fn reserved_bytes(&self) -> usize { self.owner.reserved_bytes }
    pub fn reserved_pages(&self) -> u32 { self.owner.reserved_pages }
    pub fn cursor(&self) -> ColdDocumentPairCursor { self.owner.cursor() }
    pub fn is_receiving(&self) -> bool { matches!(self.owner.phase, ColdDocumentPairPhase::Receiving) }
    pub fn is_loading(&self) -> bool { matches!(self.owner.phase, ColdDocumentPairPhase::Loading) }
    pub fn is_closing(&self) -> bool { matches!(self.owner.phase, ColdDocumentPairPhase::Closing) }
    pub fn is_applied(&self) -> bool { matches!(self.owner.phase, ColdDocumentPairPhase::Applied) }
    pub fn retained_bytes(&self) -> usize { self.owner.files.pack.len() + self.owner.files.spr.len() }
    pub fn mark_faulted(&mut self) { if let Some(gate) = &self.gate { gate.store(false, std::sync::atomic::Ordering::Release); } self.owner.phase = ColdDocumentPairPhase::Faulted; }
    pub fn mark_applied(&mut self) { if let Some(gate) = &self.gate { gate.store(false, std::sync::atomic::Ordering::Release); } self.owner.phase = ColdDocumentPairPhase::Applied; }
    pub fn mark_closing(&mut self) { if let Some(gate) = &self.gate { gate.store(false, std::sync::atomic::Ordering::Release); } self.owner.phase = ColdDocumentPairPhase::Closing; }
    pub fn accept(&mut self, page: &ColdDocumentPairPage) -> Result<bool, &'static str> {
        self.owner.accept(page)
    }
    pub fn finish_receiving(&mut self) -> bool {
        let state = &mut self.owner;
        if !matches!(state.phase, ColdDocumentPairPhase::Receiving) || state.next_page != state.header.page_count { return false; }
        state.finish_receiving()
    }
    pub fn claim_loading(&mut self, lifetime: ActorInstanceLifetime, generation: u64, live: Option<ActorInstanceLifetime>) -> bool {
        let state = &mut self.owner;
        if live != Some(lifetime) || state.header.lifetime != lifetime || state.header.transfer_generation != generation || generation == 0 || generation >= (1 << 63) || !matches!(state.phase, ColdDocumentPairPhase::Verified) { return false; }
        state.phase = ColdDocumentPairPhase::Loading;
        true
    }
    pub(crate) fn begin_loading(&mut self, lifetime: ActorInstanceLifetime, generation: u64, live: Option<ActorInstanceLifetime>, binding: semio_framework_job::OriginalSourceBinding, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(ColdPairLoadingLease, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        let state = &self.owner;
        if live != Some(lifetime) || state.header.lifetime != lifetime || state.header.transfer_generation != generation || self.issued || !matches!(state.phase, ColdDocumentPairPhase::Loading) { return Ok(None); }
        let bytes = std::mem::size_of::<ColdPairLoadingLease>() + std::mem::size_of::<Option<ColdPairLoadingLease>>() + std::mem::size_of::<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>>() + std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>() + std::mem::size_of::<bool>();
        let capacity = semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<std::sync::atomic::AtomicBool>();
        let grant = effect.grant();
        if effect.actual().is_some() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_capacity_bytes < capacity || !effect.performed(1)? { return Ok(None); }
        *effect.actual() = Some(0);
        let gate = std::sync::Arc::try_new(std::sync::atomic::AtomicBool::new(true)).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "cold pair witness allocation failed"))?;
        *effect.actual() = Some(capacity);
        let lease = ColdPairLoadingLease { gate: Some(std::sync::Arc::clone(&gate)), lifetime, generation, binding };
        self.gate = Some(gate);
        self.gate_binding = Some(binding);
        self.issued = true;
        Ok(Some((lease, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: capacity, ..Default::default() })))
    }
    /// 🎟️ Issues one witness using the current original source and its paid effect.
    pub fn issue_lease(&mut self, lifetime: ActorInstanceLifetime, generation: u64, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<ColdPairLoadingLease>, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if let Some(lease) = self.pending.as_ref() {
            if lease.operation(lifetime, live, cx).is_none() { return Err(semio_framework_value::ValueError::invariant("pending cold pair witness lost its original Source").into()); }
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<ColdPairLoadingLease>>(), ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(None); }
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            return Ok(self.pending.take());
        }
        let binding = semio_framework_job::OriginalSourceBinding::borrow(cx);
        let grant = cx.retained_grant();
        let Some((answer, work)) = cx.with_original_source_effect(grant, |_, effect| self.begin_loading(lifetime, generation, live, binding, effect))? else { return Ok(None); };
        cx.consume_work(work);
        if let Some((lease, progress)) = answer? {
            self.pending = Some(lease);
            cx.consume_retained(progress)?;
            Ok(self.pending.take())
        } else {
            Ok(None)
        }
    }
    /// 🧹️ Retires a witness retained after a refused handoff.
    pub fn cancel_pending_source(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(lease) = self.pending.as_mut() else { return Ok(true); };
        if !lease.release_source(cx)? { return Ok(false); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<ColdPairLoadingLease>>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        self.pending = None;
        Ok(true)
    }
    /// ♻️ Returns the authority gate on its issuing original Source after its lease.
    pub fn release_gate_source(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.gate.is_none() && self.gate_binding.is_none() && self.pending.is_none() { return Ok(true); }
        if self.pending.is_some() || self.gate_binding.is_some_and(|binding| !binding.matches(cx)) { return Err(semio_framework_value::ValueError::invariant("cold pair gate requires its issuing Source and returned lease").into()); }
        let grant = cx.retained_grant();
        let extra = std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>();
        if grant.maximum_copy_bytes < extra { return Ok(false); }
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
        let Some((answer, work)) = cx.with_original_effect(child, |_, effect| self.release_gate(effect))? else { return Ok(false); };
        cx.consume_work(work);
        if let Some(mut progress) = answer? { progress.copied_bytes += extra; cx.consume_retained(progress)?; self.gate_binding = None; Ok(true) } else { Ok(false) }
    }
    pub fn close_step(&mut self) -> ColdDocumentPairCloseStep {
        if let Some(gate) = &self.gate { gate.store(false, std::sync::atomic::Ordering::Release); }
        let step = self.owner.close_step();
        ColdDocumentPairCloseStep { wiped_bytes: step.wiped_bytes, closed: step.closed && self.gate.is_none() && self.pending.is_none() }
    }
    pub(crate) fn release_gate(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if self.gate.as_ref().is_some_and(|gate| std::sync::Arc::strong_count(gate) != 1) { return Ok(None); }
        release_gate(&mut self.gate, effect)
    }
}
impl ColdPairLoadingLease {
    pub fn operation(&self, lifetime: ActorInstanceLifetime, live: Option<ActorInstanceLifetime>, cx: &semio_framework_job::StepContext<'_>) -> Option<u64> {
        let gate = self.gate.as_ref()?;
        if live != Some(self.lifetime) || lifetime != self.lifetime || !self.binding.matches(cx) || !gate.load(std::sync::atomic::Ordering::Acquire) { return None; }
        Some((1 << 63) | self.generation)
    }
    /// ♻️ Returns this witness only on its issuing original Source.
    pub fn release_source(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if !self.binding.matches(cx) { return Err(semio_framework_value::ValueError::invariant("cold pair witness requires its issuing Source").into()); }
        let grant = cx.retained_grant();
        let Some((answer, work)) = cx.with_original_effect(grant, |_, effect| self.release(effect))? else { return Ok(false); };
        cx.consume_work(work);
        if let Some(progress) = answer? { cx.consume_retained(progress)?; Ok(true) } else { Ok(false) }
    }
    pub(crate) fn release(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if self.gate.as_ref().is_some_and(|gate| std::sync::Arc::strong_count(gate) < 2) {
            return Err(semio_framework_value::ValueError::invariant("cold pair authority must outlive its lease"));
        }
        release_gate(&mut self.gate, effect)
    }
}
fn release_gate(gate: &mut Option<std::sync::Arc<std::sync::atomic::AtomicBool>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
    let Some(source) = gate.as_ref() else { return Ok(Some(Default::default())); };
    let bytes = std::mem::size_of_val(gate);
    let release = if std::sync::Arc::strong_count(source) == 1 { semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<std::sync::atomic::AtomicBool>() } else { 0 };
    let grant = effect.grant();
    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_release_bytes < release || !effect.performed(1)? { return Ok(None); }
    gate.take();
    Ok(Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: release, ..Default::default() }))
}

impl Drop for ColdPairAuthority {
    fn drop(&mut self) {
        if let Some(gate) = &self.gate { gate.store(false, std::sync::atomic::Ordering::Release); }
        assert!(std::thread::panicking() || self.gate.is_none() && self.pending.is_none(), "cold pair authority requires funded gate retirement");
    }
}
impl Drop for ColdPairLoadingLease {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.gate.is_none(), "cold pair lease requires funded retirement");
    }
}

`;
const out=join(ticket,"🗑️generated/cold-authority");
await mkdir(out,{recursive:true});
await Bun.write(join(out,"owner.rs"),prelude+owner+authority);
console.log("Extracted exact live cold verifier with private Loading lease.");
