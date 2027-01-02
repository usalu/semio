//! 📝️ Native staged publications hold the exact original window and actor frontier.
use super::{inspect_native_staged_body, NativeStagedBody, ProgramBridgeBackend, ProgramBridgeEntry, ProgramFault};
use replication::LocalInteractionIdentity;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use semio_framework::action_staging::{StagedFormRequest, StagedFormToken};
use semio_framework::{kernel::Effect, Locale};
use semio_framework_job::OriginalSourceTurnIdentity;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_renderer_wgpu_program_exchange::{wasm_program_exchange, NativeStagedSeed, NativeStagedSeedWire, NativeStagedWire};
use ui_contract::UiDocumentLease;

/// 🪟️ The host's mounted staged surface and its exact originating window.
pub struct NativeStagedTarget<'a> {
    pub instance_id: u32,
    pub app_id: &'a str,
    pub window_id: &'a str,
    pub window: &'a crate::NativeWindowWitness,
    pub body_key: &'a str,
    pub locale: Locale,
}

static NEXT_FRONTIER_ACTIVATION: AtomicU64 = AtomicU64::new(1);
static NEXT_STAGED_SEED_GENERATION: AtomicU64 = AtomicU64::new(1);

pub(super) fn next_frontier_activation() -> u64 {
    NEXT_FRONTIER_ACTIVATION.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
        .expect("staged frontier activation identities are never reused")
}

static NEXT_STAGED_SURFACE: AtomicU64 = AtomicU64::new(1);

fn next_staged_surface_name(sequence: &AtomicU64) -> Option<ui_contract::UiText> {
    let mut value = sequence.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
        if value == 0 { None } else { value.checked_add(1) }
    }).ok()?;
    let prefix = b"framework.staged-action-";
    let mut buffer = [0u8; 64];
    buffer[..prefix.len()].copy_from_slice(prefix);
    let mut digits = [0u8; 20];
    let mut count = 0;
    loop {
        digits[count] = b'0' + (value % 10) as u8;
        value /= 10;
        count += 1;
        if value == 0 { break; }
    }
    for index in 0..count { buffer[prefix.len() + index] = digits[count - index - 1]; }
    ui_contract::UiText::try_from_str(std::str::from_utf8(&buffer[..prefix.len() + count]).ok()?)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum NativeStagedSurfacePhase { Fresh, Submitted, Retiring, Requested }

impl NativeStagedSurfacePhase {
    fn begin_retirement(&mut self) -> bool {
        match self {
            Self::Fresh => { *self = Self::Requested; false }
            Self::Submitted | Self::Retiring => { *self = Self::Retiring; true }
            Self::Requested => false,
        }
    }
}

/// 🪟️ Owns one staged pane incarnation until actor-side hide is requested.
pub struct NativeStagedSurface {
    instance_id: u32,
    activation: u64,
    window: crate::NativeWindowWitness,
    name: ui_contract::UiText,
    phase: NativeStagedSurfacePhase,
    publication: u64,
    ready: Arc<AtomicU64>,
}

impl NativeStagedSurface {
    /// 📍️ The logical staged surface within its originating actor.
    pub fn surface_id(&self) -> &str { self.name.as_str() }

    /// 📍️ The exact actor-qualified surface used by the retained renderer.
    pub fn qualified_id(&self) -> String { wasm_program_exchange::kernel_surface_id(self.instance_id, self.name.as_str()) }

    fn accepts_target(&self, program: &ProgramBridgeEntry, target: &NativeStagedTarget<'_>) -> bool {
        matches!(self.phase, NativeStagedSurfacePhase::Fresh | NativeStagedSurfacePhase::Submitted)
            && self.instance_id == target.instance_id
            && self.activation == program.native_frontier_serial
            && same_live_staged_window(&self.window, target.window)
    }
}

impl Drop for NativeStagedSurface {
    fn drop(&mut self) { self.ready.store(0, Ordering::Release); }
}

struct FundedSurfaceSeed {
    instance_id: u32,
    window: crate::NativeWindowWitness,
    name: ui_contract::UiText,
}

/// 🧷️ Retains one surface and its publication backing under the original Source.
pub struct NativeStagedSurfaceOwner {
    source: OriginalSourceTurnIdentity,
    activation: u64,
    seed: std::mem::ManuallyDrop<Option<FundedSurfaceSeed>>,
    value: Option<AtomicU64>,
    empty: std::mem::ManuallyDrop<Option<Arc<std::mem::MaybeUninit<AtomicU64>>>>,
    ready: std::mem::ManuallyDrop<Option<Arc<AtomicU64>>>,
    surface: std::mem::ManuallyDrop<Option<NativeStagedSurface>>,
    closing: bool,
}

fn surface_actor_releasable(phase: NativeStagedSurfacePhase) -> bool {
    matches!(phase, NativeStagedSurfacePhase::Fresh | NativeStagedSurfacePhase::Requested)
}
fn surface_pending() -> RetainedCloneStep { RetainedCloneStep::Progress(RetainedCloneProgress::default()) }
fn surface_fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn surface_progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }
}
fn pay_surface(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    if !effect.funds(demand, work)? { return Ok(false); }
    if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "staged surface exceeded original work")); }
    Ok(true)
}

impl ProgramBridgeEntry {
    /// 📏️ Quotes the fixed seed, original Source and window owner.
    pub fn funded_staged_surface_start_demand() -> RetirementDemand { surface_fixed(std::mem::size_of::<Option<NativeStagedSurfaceOwner>>()) }

    /// ⛽️ Quotes the bounded decimal name and seed admission.
    pub fn funded_staged_surface_start_work() -> u64 { 64 }

    /// 🌱️ Admits an exact live mount and inline surface name before allocating its backing.
    pub fn begin_funded_staged_surface(&self, target: &NativeStagedTarget<'_>, output: &mut Option<NativeStagedSurfaceOwner>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("staged surface requires original source"))?;
        if output.is_some() { return Err(ValueError::invariant("staged surface requires an empty owner slot")); }
        match self.try_staged_window(target) {
            None => return Ok(surface_pending()),
            Some(false) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staging.window-owner")),
            Some(true) => {}
        }
        let demand = Self::funded_staged_surface_start_demand();
        if !pay_surface(effect, demand, Self::funded_staged_surface_start_work())? { return Ok(surface_pending()); }
        let name = next_staged_surface_name(&NEXT_STAGED_SURFACE).ok_or_else(|| ValueError::invariant("staged surface sequence exhausted"))?;
        *output = Some(NativeStagedSurfaceOwner {
            source, activation: self.native_frontier_serial,
            seed: std::mem::ManuallyDrop::new(Some(FundedSurfaceSeed { instance_id: target.instance_id, window: (*target.window).clone(), name })),
            value: Some(AtomicU64::new(0)), empty: std::mem::ManuallyDrop::new(None), ready: std::mem::ManuallyDrop::new(None),
            surface: std::mem::ManuallyDrop::new(None), closing: false,
        });
        Ok(RetainedCloneStep::Complete(surface_progress(demand)))
    }
}

impl NativeStagedSurfaceOwner {
    fn validate(&self, program: &ProgramBridgeEntry, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn() != Some(self.source) || program.native_frontier_serial != self.activation {
            return Err(ValueError::invariant("staged surface requires its original source and activation"));
        }
        Ok(())
    }
    fn window(&self) -> Option<&crate::NativeWindowWitness> {
        self.surface.as_ref().map(|surface| &surface.window).or_else(|| self.seed.as_ref().map(|seed| &seed.window))
    }
    /// 📏️ Quotes the next allocation, publication, transfer or retirement step.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        use semio_framework_value::retirement::allocation_return::{shared_allocation_bytes, shared_arc_publication_demand, shared_uninitialized_demand, uninitialized_arc_release_demand};
        if self.closing {
            if self.surface.is_some() { return Ok(RetirementDemand { release_bytes: shared_allocation_bytes::<AtomicU64>(), ..surface_fixed(std::mem::size_of::<Option<NativeStagedSurface>>()) }); }
            if self.ready.is_some() { return Ok(RetirementDemand { release_bytes: shared_allocation_bytes::<AtomicU64>(), ..surface_fixed(std::mem::size_of::<Option<Arc<AtomicU64>>>()) }); }
            if self.empty.is_some() { return Ok(uninitialized_arc_release_demand(&self.empty)); }
            if self.seed.is_some() || self.value.is_some() { return Ok(surface_fixed(std::mem::size_of::<Option<FundedSurfaceSeed>>() + std::mem::size_of::<Option<AtomicU64>>())); }
            return Ok(Default::default());
        }
        if self.surface.is_some() { return Ok(Default::default()); }
        if self.ready.is_some() { return Ok(surface_fixed(std::mem::size_of::<Option<NativeStagedSurface>>())); }
        if self.empty.is_some() { return shared_arc_publication_demand::<AtomicU64>(); }
        shared_uninitialized_demand::<AtomicU64>()
    }
    /// ⛽️ Quotes the next indivisible owner operation.
    pub fn work_demand(&self) -> u64 {
        if self.closing { return u64::from(!self.terminal_is_empty()); }
        if self.surface.is_some() { return 0; }
        if self.ready.is_some() { return 1; }
        if self.empty.is_some() { return semio_framework_value::retirement::allocation_return::shared_arc_publication_work_demand(); }
        1
    }
    /// 👣️ Advances the same live mounted owner one funded operation at a time.
    pub fn advance(&mut self, program: &ProgramBridgeEntry, target: &NativeStagedTarget<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        use semio_framework_value::retirement::allocation_return::{publish_uninitialized_arc_from, try_uninitialized_arc_into};
        self.validate(program, effect)?;
        if self.closing || self.window().is_none_or(|window| !same_live_staged_window(window, target.window)) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staging.window-owner"));
        }
        match program.try_staged_window(target) {
            None => return Ok(surface_pending()),
            Some(false) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staging.window-owner")),
            Some(true) => {}
        }
        if let Some(surface) = self.surface.as_ref() {
            if !surface.accepts_target(program, target) { return Err(ValueError::invariant("staged surface target changed")); }
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        let seed = self.seed.as_ref().ok_or_else(|| ValueError::invariant("staged surface seed missing"))?;
        if seed.instance_id != target.instance_id { return Err(ValueError::invariant("staged surface target changed")); }
        if self.ready.is_some() {
            let demand = self.demand()?;
            if !pay_surface(effect, demand, 1)? { return Ok(surface_pending()); }
            let seed = self.seed.take().expect("funded surface seed remains owned");
            *self.surface = Some(NativeStagedSurface { instance_id: seed.instance_id, activation: self.activation, window: seed.window, name: seed.name, phase: NativeStagedSurfacePhase::Fresh, publication: 0, ready: self.ready.take().expect("funded surface backing remains owned") });
            return Ok(RetainedCloneStep::Complete(surface_progress(demand)));
        }
        let step = if self.empty.is_some() { publish_uninitialized_arc_from(&mut self.empty, &mut self.value, &mut self.ready, effect).result? } else { try_uninitialized_arc_into(&mut self.empty, effect).result? };
        Ok(RetainedCloneStep::Progress(step.progress()))
    }
    /// 🖼️ Lends the completed surface while the owner is open.
    pub fn surface_mut(&mut self) -> Option<&mut NativeStagedSurface> { if self.closing { None } else { self.surface.as_mut() } }
    /// 🛑️ Lends the same surface for its actor-side hide while closing.
    pub fn retiring_surface_mut(&mut self) -> Option<&mut NativeStagedSurface> {
        if !self.closing { return None; }
        self.surface.as_mut().filter(|surface| surface.phase == NativeStagedSurfacePhase::Submitted)
    }
    fn validate_retirement(&self, witness: &crate::NativeWindowWitness, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn() != Some(self.source) || self.window().is_some_and(|window| !window.shares_issued_backing(witness)) {
            return Err(ValueError::invariant("staged surface requires its original source and issued window backing"));
        }
        Ok(())
    }

    /// 🛑️ Invalidates publications before any paid resource retirement, including after window revocation.
    pub fn begin_close(&mut self, witness: &crate::NativeWindowWitness, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        self.validate_retirement(witness, effect)?;
        if self.closing { return Ok(true); }
        let demand = surface_fixed(std::mem::size_of::<bool>());
        if !pay_surface(effect, demand, 1)? { return Ok(false); }
        self.closing = true;
        if let Some(surface) = self.surface.as_ref() { surface.ready.store(0, Ordering::Release); }
        Ok(true)
    }
    /// ♻️ Returns local backing only after actor hide acknowledgement, or before submission.
    pub fn close(&mut self, witness: &crate::NativeWindowWitness, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        use semio_framework_value::retirement::allocation_return::release_uninitialized_arc_from;
        self.validate_retirement(witness, effect)?;
        if !self.closing { return Err(ValueError::invariant("staged surface retirement requires a closing owner")); }
        if let Some(surface) = self.surface.as_mut() {
            if !surface_actor_releasable(surface.phase) { return Ok(surface_pending()); }
            if Arc::get_mut(&mut surface.ready).is_none() { return Ok(surface_pending()); }
            let demand = self.demand()?;
            if !pay_surface(effect, demand, 1)? { return Ok(surface_pending()); }
            drop(self.surface.take());
            return Ok(RetainedCloneStep::Progress(surface_progress(demand)));
        }
        if let Some(ready) = self.ready.as_mut() {
            if Arc::get_mut(ready).is_none() { return Ok(surface_pending()); }
            let demand = self.demand()?;
            if !pay_surface(effect, demand, 1)? { return Ok(surface_pending()); }
            drop(self.ready.take());
            return Ok(RetainedCloneStep::Progress(surface_progress(demand)));
        }
        if self.empty.is_some() {
            let step = release_uninitialized_arc_from(&mut self.empty, effect).result?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.seed.is_some() || self.value.is_some() {
            let demand = self.demand()?;
            if !pay_surface(effect, demand, 1)? { return Ok(surface_pending()); }
            drop(self.seed.take()); self.value = None;
            return Ok(RetainedCloneStep::Progress(surface_progress(demand)));
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }
    /// 🛑️ Reports whether the owner has entered retirement.
    pub fn is_closing(&self) -> bool { self.closing }
    /// ✅️ Tests that every paid piece has been returned.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.seed.is_none() && self.value.is_none() && self.empty.is_none() && self.ready.is_none() && self.surface.is_none() }
}
impl Drop for NativeStagedSurfaceOwner {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "funded staged surface requires original retirement"); }
}

/// 🧭️ A sampled authenticated actor frontier lent to the exact mounted window.
pub struct NativeStagedFrontier<'a> {
    program: &'a ProgramBridgeEntry,
    app_id: &'a str,
    identity: LocalInteractionIdentity,
    window_id: &'a str,
    window: &'a crate::NativeWindowWitness,
}

impl NativeStagedFrontier<'_> {
    /// 📄️ The actor's canonical document revision bytes at the sampled frontier.
    pub fn document_revision(&self) -> &[u8; 32] { &self.identity.document_revision }

    pub(super) fn owns_token(&self, token: &StagedFormToken) -> bool {
        self.program.has_live_native_window(self.identity.app_instance_id, self.app_id, self.window_id, self.window)
            && frontier_matches(self.identity.app_instance_id, self.window_id, token, &self.identity)
    }
}

/// 🏷️ Stores canonical staged token text without allocation.
pub struct NativeStagedSeedText {
    generation: [u8; 20],
    start: usize,
    revision: [u8; 64],
}
impl NativeStagedSeedText {
    fn new(mut generation: u64, revision: &[u8; 32]) -> Self {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut text = Self { generation: [b'0'; 20], start: 19, revision: [0; 64] };
        loop {
            text.generation[text.start] = b'0' + (generation % 10) as u8;
            generation /= 10;
            if generation == 0 { break; }
            text.start -= 1;
        }
        for (&byte, pair) in revision.iter().zip(text.revision.chunks_exact_mut(2)) {
            pair[0] = HEX[usize::from(byte >> 4)];
            pair[1] = HEX[usize::from(byte & 15)];
        }
        text
    }

    /// 🔢 Lends the exact unsigned decimal action generation.
    pub fn generation(&self) -> &str { std::str::from_utf8(&self.generation[self.start..]).expect("decimal ASCII digits") }

    /// 🧾 Lends the exact lowercase hexadecimal document revision.
    pub fn revision(&self) -> &str { std::str::from_utf8(&self.revision).expect("hexadecimal ASCII digits") }
}

enum NativeStagedFrontierState {
    Reserved,
    Observed(LocalInteractionIdentity),
    Sealed(LocalInteractionIdentity),
}

/// 🧭️ Owns the sampled actor frontier under the original window and Source.
pub struct NativeStagedFrontierReceipt {
    state: NativeStagedFrontierState,
    activation: u64,
    generation: u64,
    window: crate::NativeWindowWitness,
    source_turn: OriginalSourceTurnIdentity,
}

impl NativeStagedFrontierReceipt {
    /// 📄️ Lends the exact revision only after the original frame accepts the observation.
    pub fn document_revision(&self) -> Option<&[u8; 32]> {
        match &self.state {
            NativeStagedFrontierState::Sealed(identity) => Some(&identity.document_revision),
            _ => None,
        }
    }

    /// 🎟️ Derives the token text once the original frame has accepted the actor observation.
    pub fn seed_text(&self, source_turn: Option<OriginalSourceTurnIdentity>) -> Option<NativeStagedSeedText> {
        if source_turn != Some(self.source_turn) || !self.window.is_live() { return None; }
        self.document_revision().map(|revision| NativeStagedSeedText::new(self.generation, revision))
    }

    pub(super) fn matches_issued_window(&self, witness: &crate::NativeWindowWitness) -> bool { same_live_staged_window(&self.window, witness) }

    /// 📏️ Quotes the fixed receipt move on the original source.
    pub fn receipt_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    fn accepts_target(&self, program: &ProgramBridgeEntry, target: &NativeStagedTarget<'_>) -> bool {
        self.activation == program.native_frontier_serial
            && same_live_staged_window(&self.window, target.window)
            && program.has_live_native_window(target.instance_id, target.app_id, target.window_id, target.window)
    }

    fn matches(&self, sample: &NativeStagedFrontier<'_>) -> bool {
        self.activation == sample.program.native_frontier_serial
            && same_live_staged_window(&self.window, sample.window)
            && matches!(&self.state, NativeStagedFrontierState::Sealed(identity) if *identity == sample.identity)
    }

    /// ♻️ Returns the receipt under its original Source while the exact window backing remains owned.
    pub fn retire(
        witness: &crate::NativeWindowWitness,
        receipt: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let Some(owned) = receipt.as_ref() else { return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default())) };
        if !frontier_retirement_authorized(owned.source_turn, effect.work_source_turn(), &owned.window, witness) {
            return Err(ValueError::invariant("staged frontier retirement requires its issued window and original source"));
        }
        let demand = Self::receipt_demand();
        if !pay_frontier_metadata(effect, demand)? {
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()));
        }
        drop(receipt.take());
        Ok(RetainedCloneStep::Complete(frontier_receipt_progress(demand)))
    }
}

fn same_live_staged_window(original: &crate::NativeWindowWitness, current: &crate::NativeWindowWitness) -> bool {
    original.is_live() && original.shares_issued_backing(current)
}

fn frontier_retirement_authorized(
    expected: OriginalSourceTurnIdentity,
    offered: Option<OriginalSourceTurnIdentity>,
    original: &crate::NativeWindowWitness,
    surviving: &crate::NativeWindowWitness,
) -> bool {
    offered == Some(expected) && original.shares_issued_backing(surviving)
}

fn pay_frontier_metadata(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    if !effect.funds(demand, 1)? { return Ok(false); }
    if !effect.performed(1)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "staged frontier exceeded its original work"));
    }
    Ok(true)
}

fn frontier_receipt_progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: demand.copy_bytes,
        ..RetainedCloneProgress::default()
    }
}

fn publication_is_current(ready: &AtomicU64, publication: u64) -> bool {
    publication != 0 && ready.load(Ordering::Acquire) == publication
}

/// 🧾️ Proves that the mounted actor delivered this exact staged document lease.
pub struct NativeStagedPublicationReceipt {
    body: NativeStagedBody,
    publication: u64,
    ready: Arc<AtomicU64>,
    identity: LocalInteractionIdentity,
    activation: u64,
    window: crate::NativeWindowWitness,
}

impl NativeStagedPublicationReceipt {
    /// 📄️ Lends the inspected body identity for the retained renderer.
    pub fn body(&self) -> NativeStagedBody { self.body }

    /// 🪟️ Requires the current publication and its original live mounted window scope.
    pub fn matches_window(&self, witness: &crate::NativeWindowWitness) -> bool {
        publication_is_current(&self.ready, self.publication) && same_live_staged_window(&self.window, witness)
    }

    pub(super) fn covers(&self, document: &UiDocumentLease, token: &StagedFormToken, frontier: &NativeStagedFrontier<'_>) -> bool {
        document.root_identity() == Some(self.body.owner)
            && self.matches_window(frontier.window)
            && self.activation == frontier.program.native_frontier_serial
            && self.identity == frontier.identity
            && frontier.owns_token(token)
    }
}

fn frontier_matches(instance: u32, window: &str, token: &StagedFormToken, identity: &LocalInteractionIdentity) -> bool {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let revision = token.revision.as_bytes();
    token.admitted()
        && token.window == window
        && identity.app_instance_id == instance
        && revision.len() == 64
        && identity.document_revision.iter().zip(revision.chunks_exact(2)).all(|(&byte, pair)| {
            pair[0] == HEX[usize::from(byte >> 4)] && pair[1] == HEX[usize::from(byte & 15)]
        })
}

fn frontier_unchanged(
    instance: u32,
    window: &str,
    token: &StagedFormToken,
    before: &LocalInteractionIdentity,
    after: &LocalInteractionIdentity,
) -> bool {
    before == after && frontier_matches(instance, window, token, after)
}

fn seed_context_matches(token: &StagedFormToken, locale: &str, window: &str, expected_locale: Locale) -> bool {
    token.admitted() && !window.is_empty() && token.window == window && locale == expected_locale.as_str()
}

trait NativeStagedRenderWire {
    type Source;
    fn token(&self) -> &StagedFormToken;
    fn context_matches(&self, window: &str, locale: Locale) -> bool;
    fn into_source_and_bytes(self) -> (Self::Source, Vec<u8>);
    fn source_token(source: &Self::Source) -> &StagedFormToken;
}
impl NativeStagedRenderWire for NativeStagedWire {
    type Source = StagedFormRequest;
    fn token(&self) -> &StagedFormToken { &self.request().token }
    fn context_matches(&self, window: &str, locale: Locale) -> bool { self.request().context_matches(Some(window), locale) }
    fn into_source_and_bytes(self) -> (Self::Source, Vec<u8>) { self.into_parts() }
    fn source_token(source: &Self::Source) -> &StagedFormToken { &source.token }
}
impl NativeStagedRenderWire for NativeStagedSeedWire {
    type Source = NativeStagedSeed;
    fn token(&self) -> &StagedFormToken { self.source().token() }
    fn context_matches(&self, window: &str, locale: Locale) -> bool { seed_context_matches(self.source().token(), self.source().locale(), window, locale) }
    fn into_source_and_bytes(self) -> (Self::Source, Vec<u8>) { self.into_parts() }
    fn source_token(source: &Self::Source) -> &StagedFormToken { source.token() }
}

impl ProgramBridgeEntry {
    /// 🌱️ Issues a separate surface name for the exact live staged pane, including across reopen.
    pub fn begin_native_staged_surface(&self, target: &NativeStagedTarget<'_>) -> Result<NativeStagedSurface, ProgramFault> {
        if !self.has_live_native_window(target.instance_id, target.app_id, target.window_id, target.window) {
            return Err("staging.window-owner".to_owned().into());
        }
        let name = next_staged_surface_name(&NEXT_STAGED_SURFACE)
            .ok_or_else(|| ProgramFault::from("staging.surface-sequence".to_owned()))?;
        Ok(NativeStagedSurface {
            instance_id: target.instance_id,
            activation: self.native_frontier_serial,
            window: (*target.window).clone(),
            name,
            phase: NativeStagedSurfacePhase::Fresh,
            publication: 0,
            ready: Arc::new(AtomicU64::new(0)),
        })
    }

    /// 🛑️ Delivers an exact hidden event for this pane, including after its window witness is revoked.
    /// The caller retains its local lease and original work until their paid closure.
    pub async fn request_native_staged_surface_retirement(&self, surface: &mut NativeStagedSurface, effects: &mut Vec<Effect>) -> Result<(), ProgramFault> {
        if surface.activation != self.native_frontier_serial { return Err("staging.surface-owner".to_owned().into()); }
        surface.ready.store(0, Ordering::Release);
        if !surface.phase.begin_retirement() { return Ok(()); }
        if !self.native_generation_is_active() || !semio_renderer_wgpu_kernel_pool::owns_operation_activation(surface.instance_id, &self.native_identity) {
            return Err("staging.surface-owner".to_owned().into());
        }
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::hide_staged_document(client, surface.instance_id, surface.name.as_str(), effects).await?;
        surface.phase = NativeStagedSurfacePhase::Requested;
        Ok(())
    }

    /// 🧭️ Samples the mounted actor while its component and exact window are still live.
    pub async fn read_native_staged_frontier<'a>(
        &'a self,
        target: &NativeStagedTarget<'a>,
        cancelled: impl Fn() -> bool,
    ) -> Result<NativeStagedFrontier<'a>, ProgramFault> {
        let current = || !cancelled() && self.has_live_native_window(target.instance_id, target.app_id, target.window_id, target.window);
        if !current() { return Err("staging.window-owner".to_owned().into()); }
        let identity = self.read_local_interaction(target.instance_id, || !current()).await?.identity;
        if !current() || identity.app_instance_id != target.instance_id {
            return Err("staging.window-owner".to_owned().into());
        }
        Ok(NativeStagedFrontier { program: self, app_id: target.app_id, identity, window_id: target.window_id, window: target.window })
    }

    /// 🧭️ Reopens the same live actor frontier carried by the original frame continuation.
    pub async fn recheck_native_staged_frontier<'a>(
        &'a self,
        target: &NativeStagedTarget<'a>,
        captured: &NativeStagedFrontierReceipt,
        cancelled: impl Fn() -> bool,
    ) -> Result<NativeStagedFrontier<'a>, ProgramFault> {
        let sample = self.read_native_staged_frontier(target, cancelled).await?;
        if !captured.matches(&sample) {
            return Err("staging.actor-frontier".to_owned().into());
        }
        Ok(sample)
    }

    fn try_staged_window(&self, target: &NativeStagedTarget<'_>) -> Option<bool> {
        if !target.window.matches(&self.plugin_id, target.instance_id, target.app_id, target.window_id)
            || !self.has_native_generation_lease()
            || !self.native_generation_is_active()
        {
            return Some(false);
        }
        semio_renderer_wgpu_kernel_pool::try_owns_operation_activation(target.instance_id, &self.native_identity, target.app_id)
            .map(|owned| owned && target.window.is_live())
    }

    fn staged_seed_snapshot_matches(&self, target: &NativeStagedTarget<'_>, receipt: &NativeStagedFrontierReceipt, source_turn: OriginalSourceTurnIdentity) -> bool {
        receipt.source_turn == source_turn
            && matches!(receipt.state, NativeStagedFrontierState::Sealed(_))
            && receipt.activation == self.native_frontier_serial
            && same_live_staged_window(&receipt.window, target.window)
    }

    /// 🎟️ Lends sealed text for local token construction. Dispatch rechecks current actor authority.
    pub fn staged_seed_snapshot(
        &self, target: &NativeStagedTarget<'_>, receipt: &NativeStagedFrontierReceipt, source_turn: OriginalSourceTurnIdentity,
    ) -> Option<(u64, NativeStagedSeedText)> {
        if !self.staged_seed_snapshot_matches(target, receipt, source_turn) { return None; }
        receipt.seed_text(Some(source_turn)).map(|text| (receipt.generation, text))
    }

    /// 🔎 Checks the same immutable preparation snapshot without formatting the token again.
    pub fn staged_seed_snapshot_is_same(
        &self, target: &NativeStagedTarget<'_>, receipt: &NativeStagedFrontierReceipt, source_turn: OriginalSourceTurnIdentity, generation: u64,
    ) -> bool {
        receipt.generation == generation && self.staged_seed_snapshot_matches(target, receipt, source_turn)
    }

    /// 🎫️ Parks a receipt on its original Source before the checked-out frame samples the actor.
    pub fn reserve_native_staged_frontier(
        &self,
        target: &NativeStagedTarget<'_>,
        output: &mut Option<NativeStagedFrontierReceipt>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let source_turn = effect.work_source_turn().ok_or_else(|| ValueError::invariant("staged frontier receipt requires its original source"))?;
        if output.is_some() {
            return Err(ValueError::invariant("staged frontier receipt requires an empty slot"));
        }
        let demand = NativeStagedFrontierReceipt::receipt_demand();
        match self.try_staged_window(target) {
            None => return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),
            Some(false) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staged frontier window was revoked")),
            Some(true) => {}
        }
        if !pay_frontier_metadata(effect, demand)? {
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()));
        }
        let generation = NEXT_STAGED_SEED_GENERATION
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
            .map_err(|_| ValueError::invariant("staged seed generation exhausted"))?;
        *output = Some(NativeStagedFrontierReceipt {
            generation,
            state: NativeStagedFrontierState::Reserved,
            activation: self.native_frontier_serial,
            window: (*target.window).clone(),
            source_turn,
        });
        Ok(RetainedCloneStep::Complete(frontier_receipt_progress(demand)))
    }

    /// 🛰️ Places the actor's snapshot into the reserved frame slot without issuing a token.
    pub async fn observe_native_staged_frontier(
        &self,
        target: &NativeStagedTarget<'_>,
        receipt: &mut NativeStagedFrontierReceipt,
        cancelled: impl Fn() -> bool,
    ) -> Result<(), ProgramFault> {
        if !matches!(receipt.state, NativeStagedFrontierState::Reserved) || !receipt.accepts_target(self, target) {
            return Err("staging.actor-frontier".into());
        }
        let sample = self.read_native_staged_frontier(target, &cancelled).await?;
        if cancelled() || !receipt.accepts_target(self, target) {
            return Err("staging.actor-frontier".into());
        }
        receipt.state = NativeStagedFrontierState::Observed(sample.identity);
        Ok(())
    }

    /// 🧾️ Makes one observed revision available to the exact original action and window.
    pub fn seal_native_staged_frontier(
        &self,
        target: &NativeStagedTarget<'_>,
        receipt: &mut NativeStagedFrontierReceipt,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn() != Some(receipt.source_turn)
            || receipt.activation != self.native_frontier_serial
            || !same_live_staged_window(&receipt.window, target.window)
        {
            return Err(ValueError::invariant("staged frontier observation returned to a different source or window"));
        }
        if !matches!(receipt.state, NativeStagedFrontierState::Observed(_)) {
            return Err(ValueError::invariant("staged frontier has no unsealed observation"));
        }
        match self.try_staged_window(target) {
            None => return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),
            Some(false) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staged frontier window was revoked")),
            Some(true) => {}
        }
        let demand = NativeStagedFrontierReceipt::receipt_demand();
        if !pay_frontier_metadata(effect, demand)? {
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()));
        }
        let previous = std::mem::replace(&mut receipt.state, NativeStagedFrontierState::Reserved);
        let NativeStagedFrontierState::Observed(identity) = previous else { unreachable!("admitted receipt still carries its observation") };
        receipt.state = NativeStagedFrontierState::Sealed(identity);
        Ok(RetainedCloneStep::Complete(frontier_receipt_progress(demand)))
    }

    /// 🛡️ Renders one paid staged wire while the host owns its mount and exact actor frontier.
    /// The caller retains the request, returned lease and staged effects until publication or paid retirement.
    pub async fn render_native_staged_body(
        &self,
        target: NativeStagedTarget<'_>,
        surface: &mut NativeStagedSurface,
        captured: &NativeStagedFrontierReceipt,
        paid: &mut Option<NativeStagedWire>,
        returned: &mut Option<StagedFormRequest>,
        pending_document: &mut Option<UiDocumentLease>,
        cancelled: impl Fn() -> bool,
        staged_effects: &mut Vec<Effect>,
    ) -> Result<(UiDocumentLease, NativeStagedPublicationReceipt), ProgramFault> {
        self.render_native_staged_wire(target, surface, captured, paid, returned, pending_document, cancelled, staged_effects).await
    }

    /// 🌱️ Renders the initial paid seed wire under the caller's request, lease and effect custody.
    pub async fn render_native_staged_seed_body(
        &self,
        target: NativeStagedTarget<'_>,
        surface: &mut NativeStagedSurface,
        captured: &NativeStagedFrontierReceipt,
        paid: &mut Option<NativeStagedSeedWire>,
        returned: &mut Option<NativeStagedSeed>,
        pending_document: &mut Option<UiDocumentLease>,
        cancelled: impl Fn() -> bool,
        staged_effects: &mut Vec<Effect>,
    ) -> Result<(UiDocumentLease, NativeStagedPublicationReceipt), ProgramFault> {
        self.render_native_staged_wire(target, surface, captured, paid, returned, pending_document, cancelled, staged_effects).await
    }

    async fn render_native_staged_wire<W: NativeStagedRenderWire>(
        &self,
        target: NativeStagedTarget<'_>,
        surface: &mut NativeStagedSurface,
        captured: &NativeStagedFrontierReceipt,
        paid: &mut Option<W>,
        returned: &mut Option<W::Source>,
        pending_document: &mut Option<UiDocumentLease>,
        cancelled: impl Fn() -> bool,
        staged_effects: &mut Vec<Effect>,
    ) -> Result<(UiDocumentLease, NativeStagedPublicationReceipt), ProgramFault> {
        let window_current = || !cancelled() && self.has_live_native_window(target.instance_id, target.app_id, target.window_id, target.window);
        let issued = paid.as_ref()
            .ok_or_else(|| ProgramFault::from("staging.request-owner".to_owned()))?;
        if returned.is_some() || pending_document.is_some() || !staged_effects.is_empty() {
            return Err("staging.render-owner".into());
        }
        if !surface.accepts_target(self, &target) || !window_current() || !issued.context_matches(target.window_id, target.locale) {
            return Err("staging.window-owner".to_owned().into());
        }
        surface.ready.store(0, Ordering::Release);
        let before = self.recheck_native_staged_frontier(&target, captured, &cancelled).await?;
        if !window_current() || !before.owns_token(issued.token()) {
            return Err("staging.document-revision".to_owned().into());
        }
        let publication = surface.publication.checked_add(1).ok_or_else(|| ProgramFault::from("staging.publication-sequence".to_owned()))?;
        let qualified = surface.qualified_id();
        surface.publication = publication;
        let (source, wire) = paid.take().expect("paid donor held across the original read").into_source_and_bytes();
        let issued = W::source_token(returned.insert(source));
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        surface.phase = NativeStagedSurfacePhase::Submitted;
        wasm_program_exchange::render_staged_document(
            client, target.instance_id, surface.name.as_str(), target.body_key, wire, pending_document, staged_effects, || !window_current(),
        ).await?;
        let lease = pending_document.as_ref().ok_or_else(|| ProgramFault::from("staging.render-owner"))?;
        let after = self.read_native_staged_frontier(&target, &cancelled).await?;
        if !window_current() { return Err("staging.surface-cancelled".into()); }
        if !after.owns_token(issued) || !frontier_unchanged(target.instance_id, target.window_id, issued, &before.identity, &after.identity) {
            return Err("staging.document-revision".into());
        }
        let body = inspect_native_staged_body(lease, &qualified, issued)
            .map_err(|error| ProgramFault::from(error.to_owned()))?;
        let receipt = NativeStagedPublicationReceipt { body, publication, ready: surface.ready.clone(), identity: after.identity, activation: self.native_frontier_serial, window: (*target.window).clone() };
        surface.ready.store(publication, Ordering::Release);
        Ok((pending_document.take().expect("authenticated staged lease remains owned"), receipt))
    }
}

#[cfg(test)]
#[path = "staged-seed-render-tests.rs"]
mod seed_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn funded_surface_retirement_obeys_actor_and_alias_law() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("staged-surface-funding.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let phase = match row["phase"].as_str().unwrap() {
                "fresh" => NativeStagedSurfacePhase::Fresh,
                "submitted" => NativeStagedSurfacePhase::Submitted,
                "retiring" => NativeStagedSurfacePhase::Retiring,
                "requested" => NativeStagedSurfacePhase::Requested,
                _ => panic!("invalid surface phase"),
            };
            let ready = surface_actor_releasable(phase)
                && row["unique"].as_bool().unwrap() && row["funded"].as_bool().unwrap() && row["sameSource"].as_bool().unwrap();
            assert_eq!(ready, row["released"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn native_staged_surface_never_recycles_and_only_requests_its_own_hide() {
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        for row in law["sequenceCases"].as_array().unwrap() {
            let sequence = AtomicU64::new(row["first"].as_str().unwrap().parse().unwrap());
            for name in row["names"].as_array().unwrap() {
                assert_eq!(next_staged_surface_name(&sequence).as_ref().map(ui_contract::UiText::as_str), name.as_str(), "{}", row["id"]);
            }
        }
        for row in law["publicationCases"].as_array().unwrap() {
            let ready = AtomicU64::new(row["current"].as_u64().unwrap());
            assert_eq!(publication_is_current(&ready, row["issued"].as_u64().unwrap()), row["allowed"].as_bool().unwrap(), "{}", row["id"]);
        }
        let phase = |name| match name {
            "fresh" => NativeStagedSurfacePhase::Fresh,
            "submitted" => NativeStagedSurfacePhase::Submitted,
            "retiring" => NativeStagedSurfacePhase::Retiring,
            "requested" => NativeStagedSurfacePhase::Requested,
            _ => panic!("unknown native stage retirement phase"),
        };
        for row in law["retirementCases"].as_array().unwrap() {
            let mut active = phase(row["before"].as_str().unwrap());
            assert_eq!(active.begin_retirement(), row["send"].as_bool().unwrap(), "{}", row["id"]);
            assert_eq!(active, phase(row["after"].as_str().unwrap()), "{}", row["id"]);
        }
    }

    #[test]
    fn native_staged_window_witness_matches_exact_mounted_owner() {
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        let base = &law["base"];
        let text = |value: &serde_json::Value, key| value[key].as_str().unwrap().to_owned();
        let instance = base["instance"].as_u64().unwrap() as u32;
        for row in law["windowCases"].as_array().unwrap() {
            let registry = crate::NativeWindowRegistry::default();
            let witness = registry.issue(&text(base, "plugin"), instance, &text(base, "app"), &text(base, "window")).unwrap();
            if let Some(window) = row["revoked"].as_str() { registry.revoke_window(window); }
            let field = |key| text(if row.get(key).is_some() { row } else { base }, key);
            let requested = row.get("instance").unwrap_or(&base["instance"]).as_u64().unwrap() as u32;
            assert_eq!(witness.matches(&field("plugin"), requested, &field("app"), &field("window")), row["allowed"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn native_staged_publication_requires_the_exact_live_window_issuance() {
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        let base = &law["base"];
        let plugin = base["plugin"].as_str().unwrap();
        let app = base["app"].as_str().unwrap();
        let window = base["window"].as_str().unwrap();
        let instance = base["instance"].as_u64().unwrap() as u32;
        for row in law["scopeCases"].as_array().unwrap() {
            let registry = crate::NativeWindowRegistry::default();
            let foreign = crate::NativeWindowRegistry::default();
            let original = registry.issue(plugin, instance, app, window).unwrap();
            let original = if row["bound"].as_bool().unwrap_or(false) {
                original.with_document(3, "local:inspector", "document").unwrap()
            } else {
                original
            };
            let peer = match row["peer"].as_str().unwrap() {
                "clone" => original.clone(),
                "separate-document" => original.clone().with_document(3, "local:inspector", "document").unwrap(),
                "separate" => registry.issue(plugin, instance, app, window).unwrap(),
                "foreign" => foreign.issue(plugin, instance, app, window).unwrap(),
                _ => panic!("unknown window scope"),
            };
            if row["revoked"].as_bool().unwrap() { registry.revoke_window(window); }
            assert_eq!(same_live_staged_window(&original, &peer), row["allowed"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn native_staged_frontier_retirement_uses_its_original_source_and_surviving_roots() {
        use semio_framework_job::OriginalSourceTurnIssuer;
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        let source = OriginalSourceTurnIssuer::new();
        let foreign = OriginalSourceTurnIssuer::new();
        let original_turn = source.issue().unwrap().identity();
        let next_turn = source.issue().unwrap().identity();
        let foreign_turn = foreign.issue().unwrap().identity();
        for row in law["sourceRetirementCases"].as_array().unwrap() {
            let registry = crate::NativeWindowRegistry::default();
            let original = registry.issue("block", 31, "editor", "inspector").unwrap();
            let reissued = registry.issue("block", 31, "editor", "inspector").unwrap();
            let surviving_window = if row[3].as_bool().unwrap() { &original } else { &reissued };
            let offered = match row[1].as_str().unwrap() {
                "original" => Some(original_turn),
                "next" => Some(next_turn),
                "foreign" => Some(foreign_turn),
                "none" => None,
                _ => panic!("unknown source fixture"),
            };
            if row[4].as_bool().unwrap() {
                registry.revoke_window("inspector");
                assert!(!original.is_live());
            }
            assert_eq!(
                frontier_retirement_authorized(original_turn, offered, &original, surviving_window),
                row[5].as_bool().unwrap(),
                "{}", row[0],
            );
        }
    }

    #[test]
    fn native_staged_seed_text_is_exact_at_token_boundaries() {
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        for row in law["seedTextCases"].as_array().unwrap() {
            let generation = row[0].as_str().unwrap();
            let pattern = row[1].as_array().unwrap();
            let mut document = [0; 32];
            for (index, byte) in document.iter_mut().enumerate() {
                *byte = pattern[index % pattern.len()].as_u64().unwrap() as u8;
            }
            let text = NativeStagedSeedText::new(generation.parse().unwrap(), &document);
            assert_eq!(text.generation(), generation);
            assert_eq!(text.revision(), row[2].as_str().unwrap());
        }
    }

    #[test]
    fn native_staged_frontier_hides_revision_until_sealed() {
        use semio_framework_job::OriginalSourceTurnIssuer;
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        let registry = crate::NativeWindowRegistry::default();
        let issuer = OriginalSourceTurnIssuer::new();
        let source_turn = issuer.issue().unwrap().identity();
        let mut receipt = NativeStagedFrontierReceipt {
            state: NativeStagedFrontierState::Reserved,
            activation: next_frontier_activation(),
            generation: 1,
            window: registry.issue("block", 31, "editor", "inspector").unwrap(),
            source_turn,
        };
        let identity = LocalInteractionIdentity {
            app_instance_id: 31,
            generation: 1,
            revision: [2; 32],
            document_revision: [0xa1; 32],
            topology_revision: [3; 32],
        };
        assert_ne!(receipt.activation, next_frontier_activation());
        for row in law["receiptRevisionCases"].as_array().unwrap() {
            receipt.state = match row[0].as_str().unwrap() {
                "reserved" => NativeStagedFrontierState::Reserved,
                "observed" => NativeStagedFrontierState::Observed(identity.clone()),
                "sealed" => NativeStagedFrontierState::Sealed(identity.clone()),
                _ => panic!("unknown receipt state"),
            };
            let expected = row[1].as_bool().unwrap().then_some(&identity.document_revision);
            assert_eq!(receipt.document_revision(), expected);
            assert_eq!(receipt.seed_text(Some(source_turn)).is_some(), expected.is_some());
            assert!(receipt.seed_text(None).is_none());
            assert!(receipt.seed_text(Some(issuer.issue().unwrap().identity())).is_none());
        }
        registry.revoke_window("inspector");
        assert!(receipt.seed_text(Some(source_turn)).is_none());
    }

    #[test]
    fn native_staged_frontier_matches_exact_neutral_window_and_revision_vectors() {
        let law: serde_json::Value = serde_json::from_str(include_str!("staged-owner-frontier.json")).unwrap();
        let base = &law["base"];
        let instance = base["instance"].as_u64().unwrap() as u32;
        let window = base["window"].as_str().unwrap();
        for row in law["cases"].as_array().unwrap() {
            let field = |key: &str| row.get(key).unwrap_or(&base[key]).as_str().unwrap().to_owned();
            let witness = LocalInteractionIdentity {
                app_instance_id: row.get("instance").unwrap_or(&base["instance"]).as_u64().unwrap() as u32,
                generation: 1,
                revision: [2; 32],
                document_revision: [0xa1; 32],
                topology_revision: [3; 32],
            };
            let token = StagedFormToken {
                window: field("window"), action: field("action"), generation: field("generation"), revision: field("revision"),
            };
            let mut after = witness.clone();
            match row["after"].as_str() {
                Some("generation") => after.generation += 1,
                Some("interaction") => after.revision[0] ^= 1,
                Some("topology") => after.topology_revision[0] ^= 1,
                Some("document") => after.document_revision[0] ^= 1,
                _ => {}
            }
            assert_eq!(frontier_unchanged(instance, window, &token, &witness, &after), row["allowed"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}
