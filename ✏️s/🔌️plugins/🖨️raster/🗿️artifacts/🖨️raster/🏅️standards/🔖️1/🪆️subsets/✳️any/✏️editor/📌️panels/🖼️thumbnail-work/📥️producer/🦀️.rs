//! 🖼️ Original PNG import thumbnail admission and bounded scan custody.
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin::{ArtifactInferenceSessionAccess, ArtifactInstanceOperationOwnerHandle};
use semio_s_artifact_raster_raster_model::RasterImagePayload;
use crate::{RasterThumbnailVersion, RasterThumbnailWork, session::{RasterThumbnailSession, MAX_KEY_BYTES}};
use semio_plugin::plugin_app_close_prelude::PublishedAccess;

/// 📌️ Instance-owned address for the Raster thumbnail session.
pub const SLOT: usize = 0;
/// 🪪️ Stable typed name for the Raster thumbnail session.
pub static NAME: &str = "s.raster.thumbnail.import";

#[derive(Default, semio_framework_value::RetireOwned)]
#[value(send_only)]
struct PreviewState {
    access: ArtifactInferenceSessionAccess<RasterThumbnailSession>,
    image: Option<RasterImagePayload>,
    work: Option<RasterThumbnailWork>,
    encoder: Option<semio_framework_ui_row_thumbnail::IndexedWork>,
    phase: u8,
}

/// 🧵️ Retains every original ingress lease until it is transferred or paid closed.
pub struct PngPreview { state: ControlledRetirement<PreviewState> }
impl Default for PngPreview {
    fn default() -> Self { Self { state: ControlledRetirement::retain(PreviewState::default()) } }
}

fn transition(cx: &mut StepContext<'_>, phase: &mut u8, next: u8) -> Result<bool, OriginalTurnFailure> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() };
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
    cx.consume_retained(progress)?;
    cx.consume_fuel(1);
    *phase = next;
    Ok(true)
}

impl PngPreview {
    /// 📏️ Quotes the next selected original close action.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.state.selected_demand(body) }
    /// ♻️ Advances only this original scan and access owner.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        semio_plugin::__job::close_original_effect_step(cx, demand, |effect| self.state.step(body, effect))
    }
    /// 🪹️ Reports whether all local original owners have retired.
    pub fn terminal_is_empty(&self) -> bool { self.state.terminal_is_empty() }

    /// ⏭️ Admits the exact PNG source and advances at most one funded preview turn.
    pub fn step(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, operation: u64, key: &str, image: &RasterImagePayload, version: RasterThumbnailVersion, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let state = self.state.original_mut().ok_or_else(|| ValueError::invariant("PNG preview owner is already retiring"))?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if (key.is_empty() || key.len() > MAX_KEY_BYTES) && state.phase < 7 {
            let next = if state.phase >= 5 { 8 } else { 7 };
            transition(cx, &mut state.phase, next)?;
            return Ok(state.phase == 7);
        }
        match state.phase {
            0 => {
                let size = std::mem::size_of::<RasterThumbnailSession>();
                let ready = owner.with_inference_session(NAME, &mut state.access, cx, |cx| {
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size, ..Default::default() };
                    if cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(None); }
                    cx.consume_retained(progress)?; cx.consume_fuel(1);
                    Ok(Some(RasterThumbnailSession::default()))
                }, |_, _| ())?.is_some();
                if ready { transition(cx, &mut state.phase, 1)?; }
            }
            1 => { if owner.publish_exact_inference_slot(SLOT, NAME, &state.access, cx)? { transition(cx, &mut state.phase, 2)?; } }
            2 => {
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<RasterImagePayload>>() + 1, ..Default::default() };
                if cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
                cx.consume_retained(progress)?; cx.consume_fuel(1);
                state.image = Some(image.clone());
                state.phase = 3;
            }
            3 => {
                let mut demand = RasterThumbnailWork::demands();
                demand.copy_bytes += std::mem::size_of::<Option<RasterImagePayload>>() + std::mem::size_of::<Option<RasterThumbnailWork>>() + 1;
                if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
                let Some(image) = state.image.take() else { return Err(ValueError::invariant("PNG preview source disappeared").into()) };
                let turn = RasterThumbnailWork::admit(image, version, cx.retained_grant());
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                match turn.result {
                    Ok((work, _)) => { state.work = Some(work); state.phase = 4; }
                    Err(image) => { state.image = Some(image); state.phase = 7; }
                }
                cx.consume_retained(progress)?; cx.consume_fuel(1);
            }
            4 => {
                let applied = owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, cx| {
                    let mut demand = RasterThumbnailSession::start_demands();
                    demand.copy_bytes += 1;
                    if cx.fuel_remaining() < RasterThumbnailSession::start_work(key.len()) || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0u8); }
                    let Some(work) = state.work.take() else { return Err(ValueError::invariant("PNG preview scan disappeared").into()) };
                    let turn = session.start(operation, key, work, cx.retained_grant());
                    match turn.result {
                        Ok(mut progress) => { progress.copied_bytes += 1; cx.consume_retained(progress)?; cx.consume_work(turn.work); state.phase = 5; Ok(1) }
                        Err(work) => { state.work = Some(work); Ok(2) }
                    }
                })?;
                match applied { PublishedAccess::Applied(1) => {}, PublishedAccess::Applied(2) | PublishedAccess::Closing | PublishedAccess::Missing => { transition(cx, &mut state.phase, 7)?; }, _ => {} }
            }
            5 => {
                let applied = owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, cx| {
                    let identity_work = key.len().min(MAX_KEY_BYTES) as u64 + 33;
                    if cx.fuel_remaining() < identity_work { return Ok(0u8); }
                    cx.consume_fuel(identity_work);
                    if !session.matches_source(operation, key, version, image.image()) { return Ok(2u8); }
                    if session.is_complete(operation) { return Ok(1u8); }
                    let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(4096);
                    let demand = RasterThumbnailWork::advance_demands();
                    if budget == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                    let spent = session.advance(operation, budget);
                    if spent != 0 {
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                        cx.consume_fuel(spent as u64);
                    }
                    Ok(u8::from(session.is_complete(operation)))
                })?;
                match applied { PublishedAccess::Applied(1) => { transition(cx, &mut state.phase, 6)?; }, PublishedAccess::Applied(2) => { transition(cx, &mut state.phase, 8)?; }, _ => {} }
            }
            6 => {
                let applied = owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, cx| {
                    let identity_work = key.len().min(MAX_KEY_BYTES) as u64 + 33;
                    if cx.fuel_remaining() < identity_work { return Ok(0u8); }
                    cx.consume_fuel(identity_work);
                    if !session.matches_source(operation, key, version, image.image()) { return Ok(2u8); }
                    let mut demand = RasterThumbnailSession::complete_demands();
                    demand.copy_bytes += 1;
                    if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                    let turn = session.complete(operation, version, image.image(), cx.retained_grant());
                    match turn.result { Ok((done, mut progress)) => { if done { progress.copied_bytes += 1; cx.consume_retained(progress)?; cx.consume_work(turn.work); state.phase = 9; } Ok(u8::from(done)) }, Err(()) => Ok(0) }
                })?;
                if matches!(applied, PublishedAccess::Applied(2)) { transition(cx, &mut state.phase, 8)?; }
            }
            9 => {
                let applied = owner.with_published_slot(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, cx| {
                    let identity_work = key.len().min(MAX_KEY_BYTES) as u64 + 33;
                    if cx.fuel_remaining() < identity_work { return Ok(0u8); }
                    cx.consume_fuel(identity_work);
                    if state.encoder.is_none() {
                        if session.encoding_cells(operation, key, version, image.image()).is_none() { return Ok(2u8); }
                        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_ui_row_thumbnail::IndexedWork>>(), depth: 1, ..Default::default() };
                        if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                        state.encoder = Some(semio_framework_ui_row_thumbnail::IndexedWork::default());
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                        cx.consume_fuel(1);
                        return Ok(0);
                    }
                    let encoder = state.encoder.as_mut().expect("encoder was admitted");
                    if encoder.result().is_none() {
                        if encoder.is_invalid() { return Ok(2); }
                        let Some(cells) = session.encoding_cells(operation, key, version, image.image()) else { return Ok(2u8) };
                        let demand = RetirementDemand { copy_bytes: 128, depth: 1, ..Default::default() };
                        if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                        let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(cx.retained_grant().maximum_copy_bytes / demand.copy_bytes).min(4096);
                        let spent = encoder.advance(cells, budget);
                        if spent == 0 { return Ok(2); }
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes * spent, ..Default::default() })?;
                        cx.consume_fuel(spent as u64);
                        return Ok(0);
                    }
                    if cx.fuel_remaining() == 0 { return Ok(0); }
                    let turn = session.transfer_uri(operation, key, version, image.image(), encoder, cx.retained_grant());
                    match turn.result {
                        Ok(Some((done, progress))) => {
                            if progress != RetainedCloneProgress::default() { cx.consume_retained(progress)?; cx.consume_work(turn.work); }
                            Ok(u8::from(done))
                        }
                        Ok(None) => Ok(2),
                        Err(()) => Ok(0),
                    }
                })?;
                match applied { PublishedAccess::Applied(1) => { transition(cx, &mut state.phase, 7)?; }, PublishedAccess::Applied(2) => { transition(cx, &mut state.phase, 8)?; }, _ => {} }
            }
            8 => { if settle(owner, operation, version.generation, &version.canonical_revision, None, true, cx)? { transition(cx, &mut state.phase, 7)?; } }
            7 => return Ok(true),
            _ => return Err(ValueError::invariant("PNG preview phase is invalid").into()),
        }
        Ok(state.phase == 7)
    }
}

/// 🧾️ Settles or retires the matching operation before its result page advances.
/// 🚦️ Reports whether the exact candidate is already ready or may start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplacementState { Pending, Current, Vacant }

/// ♻️ Pays replacement and original cleanup before another candidate may enter.
pub fn prepare_candidate(owner: &ArtifactInstanceOperationOwnerHandle, key: &str, image: &semio_s_artifact_raster_raster_model::SemioImageSnapshot, generation: u64, revision: &[u8; 32], incarnation: u64, cx: &mut StepContext<'_>) -> Result<ReplacementState, OriginalTurnFailure> {
    use crate::session::SessionStep;
    if key.is_empty() || key.len() > MAX_KEY_BYTES { return Err(ValueError::invariant("preview candidate key exceeds its bound").into()); }
    let result = owner.with_published_slot(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, cx| {
        if cx.fuel_remaining() < key.len() as u64 + 35 { return Ok(ReplacementState::Pending); }
        let admitted = retained_clone_grant_admits(cx.retained_grant(), RasterThumbnailSession::replacement_demands());
        let turn = session.begin_candidate_replacement(key, generation, revision, incarnation, image, cx.retained_grant());
        cx.consume_work(turn.work);
        let (step, progress) = match turn.result {
            Ok(value) => value,
            Err(()) if !admitted => return Ok(ReplacementState::Pending),
            Err(()) => return Err(ValueError::invariant("preview candidate replacement is inconsistent").into()),
        };
        if progress != RetainedCloneProgress::default() { cx.consume_retained(progress)?; }
        if step != SessionStep::CleanupPending {
            return Ok(if session.committed_key().is_some() { ReplacementState::Current } else if session.is_vacant() { ReplacementState::Vacant } else { ReplacementState::Pending });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(cursor) = session.work_cleanup_owner_mut() {
            if !cursor.terminal_is_empty() { let demand = cursor.selected_demand(body)?; semio_plugin::__job::close_original_effect_step(cx, demand, |effect| cursor.step(body, effect))?; return Ok(ReplacementState::Pending); }
        }
        if let Some(cursor) = session.cleanup_owner_mut() {
            if !cursor.terminal_is_empty() { let demand = cursor.selected_demand(body)?; semio_plugin::__job::close_original_effect_step(cx, demand, |effect| cursor.step(body, effect))?; return Ok(ReplacementState::Pending); }
        }
        if let Some(cursor) = session.text_cleanup_owner_mut() {
            if !cursor.terminal_is_empty() { let demand = cursor.selected_demand(body)?; semio_plugin::__job::close_original_effect_step(cx, demand, |effect| cursor.step(body, effect))?; return Ok(ReplacementState::Pending); }
        }
        if cx.fuel_remaining() == 0 { return Ok(ReplacementState::Pending); }
        let turn = session.finish_cleanup(cx.retained_grant());
        let Ok((done, progress)) = turn.result else { return Ok(ReplacementState::Pending) };
        if done { cx.consume_retained(progress)?; cx.consume_work(turn.work); }
        Ok(if done { ReplacementState::Vacant } else { ReplacementState::Pending })
    })?;
    Ok(match result { PublishedAccess::Applied(state) => state, PublishedAccess::Missing => ReplacementState::Vacant, PublishedAccess::Busy | PublishedAccess::Closing => ReplacementState::Pending })
}

pub fn settle(owner: &ArtifactInstanceOperationOwnerHandle, operation: u64, generation: u64, revision: &[u8; 32], incarnation: Option<u64>, stale: bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    use crate::session::SessionStep;
    let result = owner.with_published_inference(SLOT, NAME, stale, cx, |session: &mut RasterThumbnailSession, cx| {
        if cx.fuel_remaining() == 0 { return Ok(false); }
        let admitted = retained_clone_grant_admits(cx.retained_grant(), RasterThumbnailSession::commit_demands(stale));
        let turn = session.commit(operation, generation, *revision, incarnation.unwrap_or(0), stale, cx.retained_grant());
        let (step, progress) = match turn.result {
            Ok(value) => value,
            Err(()) if !admitted => return Ok(false),
            Err(()) => return Err(ValueError::invariant("PNG preview commit frontier changed").into()),
        };
        if progress != RetainedCloneProgress::default() { cx.consume_retained(progress)?; cx.consume_work(turn.work); }
        if step != SessionStep::CleanupPending { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(cursor) = session.work_cleanup_owner_mut() {
            if !cursor.terminal_is_empty() {
                let demand = cursor.selected_demand(body)?;
                semio_plugin::__job::close_original_effect_step(cx, demand, |effect| cursor.step(body, effect))?;
                return Ok(false);
            }
        }
        if let Some(cursor) = session.cleanup_owner_mut() {
            if !cursor.terminal_is_empty() {
                let demand = cursor.selected_demand(body)?;
                semio_plugin::__job::close_original_effect_step(cx, demand, |effect| cursor.step(body, effect))?;
                return Ok(false);
            }
        }
        if let Some(cursor) = session.text_cleanup_owner_mut() {
            if !cursor.terminal_is_empty() {
                let demand = cursor.selected_demand(body)?;
                semio_plugin::__job::close_original_effect_step(cx, demand, |effect| cursor.step(body, effect))?;
                return Ok(false);
            }
        }
        if cx.fuel_remaining() == 0 { return Ok(false); }
        let turn = session.finish_cleanup(cx.retained_grant());
        let Ok((done, progress)) = turn.result else { return Ok(false) };
        if done { cx.consume_retained(progress)?; cx.consume_work(turn.work); }
        Ok(done)
    })?;
    Ok(match result { PublishedAccess::Applied(done) => done, PublishedAccess::Missing | PublishedAccess::Closing => true, PublishedAccess::Busy => false })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
