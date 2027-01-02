//! 🎒️ Paid Pack projection for one owned native staged window request.
use semio_framework::action_staging::{StagedFormRequest, StagedFormToken};
use semio_framework_dsl_record::native_encoding::{
    pay_projection_work, projection_path_error, FieldProjectionSource, FieldProjectionView as View, TextReadView,
};
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, OriginalSourceTurnIssuerIdentity, RetainedCloneClose};
use semio_os_kernel::os_pack::record::{BorrowedProjectedPackFailure, OwnedProjectedPackWireCursor, OwnedProjectedPackWireStep};
use semio_ui_declaration::layout::ActionDescriptor;
use std::mem::size_of;

/// 🌱️ The original action and bridge authorities retained through paid Pack projection.
#[derive(semio_framework_value::RetireOwned)]
pub struct NativeStagedSeed { action: ActionDescriptor, token: StagedFormToken, locale: String, transport: Option<usize> }

impl NativeStagedSeed {
    /// 📏️ Quotes the original source and cursor headers before their transfer.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<NativeStagedSeedCursor>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Moves the original action and authorities only after the actual source turn admits them.
    pub fn admit(action: &mut Option<ActionDescriptor>, token: &mut Option<StagedFormToken>, locale: &mut Option<String>, output: &mut Option<NativeStagedSeedCursor>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() || token.is_none() || locale.is_none() || !matches!(action.as_ref().and_then(|action| action.args.as_ref()), Some(DslValue::Object(_))) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staging.seed-admission"));
        }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| ValueError::invariant("staging.seed-source"))?;
        let demand = Self::admission_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let source = Self { action: action.take().expect("action checked"), token: token.take().expect("token checked"), locale: locale.take().expect("locale checked"), transport: None };
        *output = Some(NativeStagedSeedCursor { issuer, source: Some(source), cursor: None, retirement: RetainedCloneClose::default(), scan: 0, closing: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📤️ Recovers the exact original action and bridge authorities after encoding.
    pub fn into_parts(self) -> (ActionDescriptor, StagedFormToken, String) { (self.action, self.token, self.locale) }
    /// 🎟️ Borrows the exact authority projected into the request.
    pub fn token(&self) -> &StagedFormToken { &self.token }
    /// 🌐️ Borrows the exact locale projected into the request.
    pub fn locale(&self) -> &str { &self.locale }
    /// 🎬️ Borrows the complete original action, including its transport entry.
    pub fn action(&self) -> &ActionDescriptor { &self.action }

    fn entries(&self) -> &[(String, DslValue)] {
        match self.action.args.as_ref() { Some(DslValue::Object(entries)) => entries, _ => unreachable!("admitted object") }
    }
    fn entry(&self, index: usize) -> Result<&(String, DslValue), ValueError> {
        let physical = index.checked_add(usize::from(self.transport.is_some_and(|excluded| index >= excluded))).ok_or_else(projection_path_error)?;
        self.entries().get(physical).ok_or_else(projection_path_error)
    }
    fn view_at(&self, path: &[usize]) -> Result<View<'_>, ValueError> {
        match path {
            [] => Ok(View::IntrinsicObject(3)),
            [0] => Ok(View::IntrinsicObject(TOKEN_KEYS.len())),
            [0, index] => [self.token.action.as_str(), self.token.generation.as_str(), self.token.revision.as_str(), self.token.window.as_str()].get(*index).copied().map(View::IntrinsicText).ok_or_else(projection_path_error),
            [1] => Ok(View::IntrinsicObject(self.entries().len() - usize::from(self.transport.is_some()))),
            [1, index, tail @ ..] => self.entry(*index)?.1.projection_view(tail),
            [2] => Ok(View::IntrinsicText(&self.locale)),
            _ => Err(projection_path_error()),
        }
    }
    fn key_at(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        match path {
            [] => REQUEST_KEYS[..3].get(index).copied().ok_or_else(projection_path_error),
            [0] => TOKEN_KEYS.get(index).copied().ok_or_else(projection_path_error),
            [1] => Ok(&self.entry(index)?.0),
            [1, child, tail @ ..] => self.entry(*child)?.1.projection_key(tail, index),
            _ => Err(projection_path_error()),
        }
    }
}

/// 🧭️ Incrementally indexes the original transport field before the paid Pack cursor reads it.
pub struct NativeStagedSeedCursor {
    issuer: OriginalSourceTurnIssuerIdentity,
    source: Option<NativeStagedSeed>,
    cursor: Option<OwnedProjectedPackWireCursor<NativeStagedSeed>>,
    retirement: RetainedCloneClose,
    scan: usize,
    closing: bool,
}
impl NativeStagedSeedCursor {
    fn scan_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<usize>() + size_of::<Option<usize>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    fn transfer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<NativeStagedSeed>() + size_of::<Option<OwnedProjectedPackWireCursor<NativeStagedSeed>>>(), depth: 1, ..Default::default() } }
    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().is_some_and(|turn| turn.issuer() == self.issuer) { Ok(()) } else { Err(ValueError::invariant("staging.seed-foreign-source")) }
    }
    /// 📍️ Identifies indexing, the existing Pack phase, or original cleanup.
    pub fn phase(&self) -> &'static str { if self.closing { "closing" } else if let Some(cursor) = &self.cursor { cursor.phase() } else if self.source.is_some() { "indexing" } else { "complete" } }
    /// 📏️ Quotes the next bounded index, source transfer, Pack action, or cleanup.
    pub fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(cursor) = &self.cursor { return cursor.next_demand(body); }
        if self.closing { return if self.source.is_some() || !self.retirement.is_empty() { self.retirement.next_owner_demands::<NativeStagedSeed>(self.source.is_some(), &None, body) } else { Ok(Default::default()) }; }
        match &self.source {
            Some(source) if self.scan < source.entries().len() => Ok(Self::scan_demand()),
            Some(_) => Ok(Self::transfer_demand()),
            None => Ok(Default::default()),
        }
    }
    /// ⛽️ Quotes indexing under the same Source issuer; Pack phases require their own Work quote.
    pub fn next_turn_demand(&self, source: semio_framework_value::retained_clone::OriginalSourceTurnIdentity, body: usize) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if source.issuer() != self.issuer { return Err(ValueError::invariant("staging.seed-foreign-source")); }
        if self.closing || self.source.is_none() { return Ok(None); }
        Ok(Some((self.next_demand(body)?, 1)))
    }
    /// 📐️ Reports the measured wire length after the Pack cursor starts.
    pub fn measured_byte_length(&self) -> usize { self.cursor.as_ref().map_or(0, OwnedProjectedPackWireCursor::measured_byte_length) }
    /// 📖️ Borrows the same original seed throughout indexing and Pack projection.
    pub fn original(&self) -> Option<&NativeStagedSeed> { self.source.as_ref().or_else(|| self.cursor.as_ref().and_then(OwnedProjectedPackWireCursor::original)) }
    /// 📨️ Reports Pack bytes written after the cursor starts.
    pub fn output_bytes_written(&self) -> usize { self.cursor.as_ref().map_or(0, OwnedProjectedPackWireCursor::output_bytes_written) }
    /// 👣️ Examines one original key or advances the existing paid Pack cursor.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<OwnedProjectedPackWireStep<NativeStagedSeed>, BorrowedProjectedPackFailure> {
        self.check(effect)?;
        if self.closing { return Err(ValueError::invariant("staging.seed-closing").into()); }
        if let Some(cursor) = &mut self.cursor { return cursor.advance(effect); }
        if self.source.is_none() { return Err(ValueError::invariant("staging.seed-finished").into()); }
        let demand = self.next_demand(effect.grant().maximum_copy_bytes)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(OwnedProjectedPackWireStep { ready: None, progress: Default::default() }); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let source = self.source.as_mut().ok_or_else(|| ValueError::invariant("staging.seed-finished"))?;
        if self.scan < source.entries().len() {
            if source.entries()[self.scan].0 == "windowId" {
                if source.transport.is_some() { self.closing = true; return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "staging.seed-duplicate-window").with_retained_progress(progress).into()); }
                source.transport = Some(self.scan);
            }
            self.scan += 1;
        } else {
            let source = self.source.take().expect("indexed source");
            self.cursor = Some(semio_os_kernel::os_pack::pack_rt::begin_canonical_projected_wire(source));
        }
        Ok(OwnedProjectedPackWireStep { ready: None, progress })
    }
    /// 🛑️ Cancels indexing or Pack while retaining every original owner for paid close.
    pub fn begin_close(&mut self) { self.closing = true; if let Some(cursor) = &mut self.cursor { cursor.begin_close(); } }
    /// ♻️ Retires the exact partial source or Pack under its original source issuer.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, BorrowedProjectedPackFailure> {
        self.check(effect)?; self.begin_close();
        if let Some(cursor) = &mut self.cursor { return cursor.close_step(effect); }
        let failure = |error: semio_framework_value::OriginalRetirementFailure| error.primary().cloned().unwrap_or_else(|| ValueError::invariant("staging.seed-retirement"));
        if self.source.is_some() && self.retirement.is_empty() {
            return self.retirement.begin_granted(&mut self.source, effect).result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(|error| failure(error).into());
        }
        if !self.retirement.is_empty() {
            return match self.retirement.step_granted(effect.grant().maximum_copy_bytes, effect) {
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| failure(error).into()),
                RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
            };
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }
    /// ✅️ No original source, partial Pack or retirement remains.
    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.cursor.as_ref().is_none_or(OwnedProjectedPackWireCursor::terminal_is_empty) && self.retirement.is_empty() }
}
impl Drop for NativeStagedSeedCursor { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "staged seed cursor requires original paid closure"); } }

impl FieldProjectionSource for NativeStagedSeed {
    fn projection_requires_funding(&self) -> bool { true }
    fn projection_identity(&self) -> usize { self.token.action.as_ptr() as usize }
    fn projection_view(&self, _: &[usize]) -> Result<View<'_>, ValueError> { Err(funding_required()) }
    fn projection_key(&self, _: &[usize], _: usize) -> Result<&str, ValueError> { Err(funding_required()) }
    fn projection_work_demand(&self, path: &[usize]) -> Result<u64, ValueError> {
        if path.len() > 64 { return Err(projection_path_error()); }
        u64::try_from(path.len().saturating_add(1)).map_err(|_| projection_path_error())
    }
    fn projection_key_work_demand(&self, path: &[usize], _: usize) -> Result<u64, ValueError> { self.projection_work_demand(path) }
    fn projection_view_funded<'a>(&'a self, path: &[usize], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<View<'a>>, ValueError> {
        if !pay_projection_work(self.projection_work_demand(path)?, effect)? { return Ok(None); }
        self.view_at(path).map(Some)
    }
    fn projection_key_view_funded<'a>(&'a self, path: &[usize], index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<TextReadView<'a>>, ValueError> {
        if !pay_projection_work(self.projection_key_work_demand(path, index)?, effect)? { return Ok(None); }
        self.key_at(path, index).map(TextReadView::from_str).map(Some)
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct StagedRequestPack {
    request: StagedFormRequest,
}

/// 🎒️ Starts the existing paid wire cursor without cloning the issued request or its arguments.
pub fn begin_staged_request_pack(request: StagedFormRequest) -> semio_os_kernel::os_pack::record::OwnedProjectedPackWireCursor<StagedRequestPack> {
    semio_os_kernel::os_pack::pack_rt::begin_canonical_projected_wire(StagedRequestPack::new(request))
}

impl StagedRequestPack {
    pub(crate) fn new(request: StagedFormRequest) -> Self { Self { request } }

    /// 🎟️ Borrows the request associated with the paid wire.
    pub fn request(&self) -> &StagedFormRequest { &self.request }

    /// 🎫️ Recovers the original admitted request after the cursor returns its source.
    pub fn into_request(self) -> StagedFormRequest { self.request }
}


const REQUEST_KEYS: [&str; 4] = ["token", "args", "locale", "page"];
const TOKEN_KEYS: [&str; 4] = ["action", "generation", "revision", "window"];
const PAGE_KEYS: [&str; 3] = ["fieldOffset", "diagnosticOffset", "choice"];
const CHOICE_KEYS: [&str; 2] = ["path", "offset"];

fn funding_required() -> ValueError {
    ValueError::literal(ValueRefusalKind::UnsupportedOwner, "staged Pack request projection requires its original work grant")
}

impl StagedRequestPack {
    fn view_at(&self, path: &[usize]) -> Result<View<'_>, ValueError> {
        let request = &self.request;
        let token = &request.token;
        let page = request.page.as_ref();
        let choice = page.and_then(|page| page.choice.as_ref());
        match path {
            [] => Ok(View::IntrinsicObject(3 + usize::from(page.is_some()))),
            [0] => Ok(View::IntrinsicObject(TOKEN_KEYS.len())),
            [0, index] => [token.action.as_str(), token.generation.as_str(), token.revision.as_str(), token.window.as_str()]
                .get(*index).copied().map(View::IntrinsicText).ok_or_else(projection_path_error),
            [1, tail @ ..] => request.args.projection_view(tail),
            [2] => Ok(View::IntrinsicText(request.locale.as_str())),
            [3] => page.map(|page| View::IntrinsicObject(2 + usize::from(page.choice.is_some()))).ok_or_else(projection_path_error),
            [3, 0] => page.map(|page| View::IntrinsicText(&page.field_offset)).ok_or_else(projection_path_error),
            [3, 1] => page.map(|page| View::IntrinsicText(&page.diagnostic_offset)).ok_or_else(projection_path_error),
            [3, 2] => choice.map(|_| View::IntrinsicObject(CHOICE_KEYS.len())).ok_or_else(projection_path_error),
            [3, 2, 0] => choice.map(|choice| View::IntrinsicArray(choice.path.len())).ok_or_else(projection_path_error),
            [3, 2, 0, index] => choice.and_then(|choice| choice.path.get(*index)).map(|value| View::IntrinsicText(value)).ok_or_else(projection_path_error),
            [3, 2, 1] => choice.map(|choice| View::IntrinsicText(&choice.offset)).ok_or_else(projection_path_error),
            _ => Err(projection_path_error()),
        }
    }

    fn key_at(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        let page = self.request.page.as_ref();
        let choice = page.is_some_and(|page| page.choice.is_some());
        let keys: &[&str] = match path {
            [] => &REQUEST_KEYS[..3 + usize::from(page.is_some())],
            [0] => &TOKEN_KEYS,
            [1, tail @ ..] => return self.request.args.projection_key(tail, index),
            [3] if page.is_some() => &PAGE_KEYS[..2 + usize::from(choice)],
            [3, 2] if choice => &CHOICE_KEYS,
            _ => return Err(projection_path_error()),
        };
        keys.get(index).copied().ok_or_else(projection_path_error)
    }
}

impl FieldProjectionSource for StagedRequestPack {
    fn projection_requires_funding(&self) -> bool { true }

    fn projection_identity(&self) -> usize { self.request.token.action.as_ptr() as usize }

    fn projection_view(&self, _: &[usize]) -> Result<View<'_>, ValueError> { Err(funding_required()) }

    fn projection_key(&self, _: &[usize], _: usize) -> Result<&str, ValueError> { Err(funding_required()) }

    fn projection_work_demand(&self, path: &[usize]) -> Result<u64, ValueError> {
        if path.len() > 64 { return Err(projection_path_error()); }
        Ok(path.len() as u64 + 1)
    }

    fn projection_key_work_demand(&self, path: &[usize], _: usize) -> Result<u64, ValueError> {
        self.projection_work_demand(path)
    }

    fn projection_view_funded<'a>(&'a self, path: &[usize], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<View<'a>>, ValueError> {
        if !pay_projection_work(self.projection_work_demand(path)?, effect)? { return Ok(None); }
        self.view_at(path).map(Some)
    }

    fn projection_key_view_funded<'a>(&'a self, path: &[usize], index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<TextReadView<'a>>, ValueError> {
        if !pay_projection_work(self.projection_key_work_demand(path, index)?, effect)? { return Ok(None); }
        self.key_at(path, index).map(TextReadView::from_str).map(Some)
    }
}

#[cfg(test)]
#[path = "staged-request-pack-tests.rs"]
mod tests;
