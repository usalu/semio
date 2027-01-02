//! 🖼️ Prepares a bounded exact BRep and its attached preview from an original-file loan.

use super::{BrepPickerPages, InlineBrepPreview, InlineBrepReceiving, PreparedSourceCarrier, SemioBrepSnapshot, SourceCarrierPreparation};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_plugin::original_media::{OriginalGuestMediaInput, OriginalMediaLoan, with_picker_original_effect};
use std::mem::ManuallyDrop;

/// 🪪 Keeps prepared bytes and preview under the original picker instance until paid retirement.
#[derive(Default)]
pub struct BrepPickerPreview {
    pages: BrepPickerPages,
    bytes: ManuallyDrop<Option<Vec<u8>>>,
    preparation: ManuallyDrop<Option<SourceCarrierPreparation>>,
    prepared: ManuallyDrop<Option<PreparedSourceCarrier>>,
    decoded: ManuallyDrop<Option<SemioBrepSnapshot>>,
    receiving: InlineBrepReceiving,
    geometry: ManuallyDrop<Option<InlineBrepPreview>>,
    glb: ManuallyDrop<Option<Vec<u8>>>,
    preview_offset: u32,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl BrepPickerPreview {
    /// 🧱 Prepares the preview through the same still-current file loan.
    pub fn step<T, const N: usize>(&mut self, input: &mut OriginalGuestMediaInput<T, N>, loan: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.step_source(input, loan, cx)? { return Ok(false); }
        match self.advance_preview(cx) {
            Ok(ready) => Ok(ready),
            Err(error) => {
                self.begin_close();
                Err(error)
            }
        }
    }

    /// 📤 Publishes the verified GLB one paid page at a time before its encoder takes ownership.
    pub fn publish_preview<T, const N: usize>(&mut self, input: &mut OriginalGuestMediaInput<T, N>, loan: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !input.preview_requested() { return Ok(true); }
        let glb = self.glb.as_ref().ok_or_else(|| ValueError::invariant("BRep preview has no verified GLB"))?;
        if glb.is_empty() || glb.len() > 4 * 1024 * 1024 { return Ok(true); }
        if input.preview_page_pending(loan, cx)? { return Ok(false); }
        let Some((offset, end)) = preview_page_range(glb.len(), self.preview_offset as usize) else { return Ok(true); };
        cx.set_stage("brep-preview-page");
        if input.publish_preview_page(loan, glb.len() as u32, self.preview_offset, &glb[offset..end], cx)? {
            self.preview_offset = end as u32;
        }
        Ok(false)
    }

    /// 🏷️ Reads the label shared by the authored source and the attached preview.
    pub fn label(&self) -> Option<&str> {
        self.source().map(|(carrier, _)| carrier.claim().source_id())
    }

    /// 📦 Borrows the admitted GLB slot for a paid output handoff.
    pub fn glb_mut(&mut self) -> &mut Option<Vec<u8>> { &mut self.glb }

    /// 🗂️ The independently decoded model with its unchanged original carrier.
    pub fn source(&self) -> Option<(&PreparedSourceCarrier, &SemioBrepSnapshot)> {
        if self.closing { return None; }
        self.prepared.as_ref().zip(self.decoded.as_ref())
    }

    /// ♻️ Withdraws the source and pauses its preview until all owners close.
    pub fn begin_close(&mut self) {
        self.closing = true;
        self.pages.begin_close();
    }

    /// 🧾 Whether picker or decoder ownership still needs to close first.
    pub fn has_input_owners(&self) -> bool {
        !self.receiving.terminal_is_empty() || !self.pages.terminal_is_empty()
    }

    /// 🔎 Admits or revalidates the exact source before another paid preview or output step.
    pub fn step_source<T, const N: usize>(
        &mut self,
        input: &mut OriginalGuestMediaInput<T, N>,
        loan: OriginalMediaLoan<'_>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Ok(false); }
        if cx.is_cancelled() {
            self.begin_close();
            return Ok(false);
        }
        match input.current_input(loan, cx) {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(false),
            Err(error) => {
                self.begin_close();
                return Err(error);
            }
        }
        if self.decoded.is_some() { return Ok(true); }
        if let Some(carrier) = self.prepared.as_ref() {
            if self.receiving.step(carrier, cx)? {
                return self.receiving.take(carrier, &mut self.decoded, cx);
            }
            return Ok(false);
        }
        let generation = cx.generation().0;
        if let Some(preparation) = self.preparation.as_mut() {
            cx.set_stage("brep-prepare");
            if preparation.pack_limit().is_some() {
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "BRep Pack exceeds its inline bound").into());
            }
            if preparation.ready() {
                with_picker_original_effect(cx, |effect| {
                    let (carrier, progress) = preparation.take(generation, effect)?;
                    *self.prepared = carrier;
                    Ok(progress)
                })?;
            } else {
                with_picker_original_effect(cx, |effect| preparation.step(generation, effect))?;
            }
            return Ok(false);
        }
        if self.bytes.is_some() {
            cx.set_stage("brep-prepare-admission");
            with_picker_original_effect(cx, |effect| {
                let (preparation, progress) = SourceCarrierPreparation::start(&mut self.bytes, generation, effect)?;
                *self.preparation = preparation;
                Ok(progress)
            })?;
            return Ok(false);
        }
        cx.set_stage("brep-read");
        if self.pages.step(input, loan, cx)? {
            self.pages.take(input, loan, &mut self.bytes, cx)?;
        }
        Ok(false)
    }

    fn advance_preview(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.glb.is_some() { return Ok(true); }
        let (Some(carrier), Some(source)) = (self.prepared.as_ref(), self.decoded.as_ref()) else {
            return Ok(false);
        };
        let revision = cx.generation().0;
        cx.set_stage("brep-preview");
        with_picker_original_effect(cx, |effect| {
            if let Some(geometry) = self.geometry.as_mut() {
                if geometry.ready() {
                    let (glb, progress) = geometry.take(carrier, source, revision, effect)?;
                    *self.glb = glb;
                    return Ok(progress);
                }
                return geometry.step(carrier, source, revision, effect);
            }
            let (geometry, progress) = InlineBrepPreview::admit(carrier, source, revision, effect)?;
            *self.geometry = geometry;
            Ok(progress)
        })?;
        Ok(self.glb.is_some())
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.receiving.terminal_is_empty() { return self.receiving.close_demand(body); }
        if !self.pages.terminal_is_empty() { return self.pages.close_demand(body); }
        if !self.retirement.is_empty() { return self.retirement.next_owner_demands::<()>(false, &None, body); }
        if self.glb.is_some() { return self.retirement.next_owner_demands::<Vec<u8>>(true, &None, body); }
        if self.geometry.is_some() { return self.retirement.next_owner_demands::<InlineBrepPreview>(true, &None, body); }
        if self.decoded.is_some() { return self.retirement.next_owner_demands::<SemioBrepSnapshot>(true, &None, body); }
        if self.prepared.is_some() { return self.retirement.next_owner_demands::<PreparedSourceCarrier>(true, &None, body); }
        if self.preparation.is_some() { return self.retirement.next_owner_demands::<SourceCarrierPreparation>(true, &None, body); }
        self.retirement.next_owner_demands::<Vec<u8>>(self.bytes.is_some(), &None, body)
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let step = if !self.receiving.terminal_is_empty() {
            self.receiving.close_step(cx)?
        } else if !self.pages.terminal_is_empty() {
            self.pages.close_step(cx)?
        } else if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: Default::default() }
        } else {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.close_demand(body)?;
            close_original_effect_step(cx, demand, |effect| {
                if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
                let turn = if self.glb.is_some() {
                    self.retirement.begin_granted(&mut self.glb, effect)
                } else if self.geometry.is_some() {
                    self.retirement.begin_granted(&mut self.geometry, effect)
                } else if self.decoded.is_some() {
                    self.retirement.begin_granted(&mut self.decoded, effect)
                } else if self.prepared.is_some() {
                    self.retirement.begin_granted(&mut self.prepared, effect)
                } else if self.preparation.is_some() {
                    self.retirement.begin_granted(&mut self.preparation, effect)
                } else {
                    self.retirement.begin_granted(&mut self.bytes, effect)
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                })
            })?
        };
        Ok(if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: step.progress() }
        } else {
            InteractiveJobCloseStep::Pending { progress: step.progress() }
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.receiving.terminal_is_empty() && self.pages.terminal_is_empty()
            && self.retirement.is_empty() && self.decoded.is_none() && self.prepared.is_none()
            && self.preparation.is_none() && self.bytes.is_none() && self.geometry.is_none() && self.glb.is_none()
    }
}

fn preview_page_range(extent: usize, offset: usize) -> Option<(usize, usize)> {
    if extent == 0 || extent > 4 * 1024 * 1024 || offset >= extent || offset % 4096 != 0 { return None; }
    Some((offset, (offset + 4096).min(extent)))
}

#[cfg(test)]
mod preview_page_tests {
    #[test]
    fn bounds_match_language_neutral_fixture() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("preview-pages.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let extent = case["extent"].as_u64().unwrap() as usize;
            let offset = case["offset"].as_u64().unwrap() as usize;
            let actual = super::preview_page_range(extent, offset).map(|(start, end)| end - start);
            assert_eq!(actual, case["length"].as_u64().map(|value| value as usize));
        }
    }
}
