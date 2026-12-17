//! 🧾 Original-Source receipt frontier for one already-owned scene pointer retirement.
use semio_framework_job::{OriginalRetainedReceipt, StepContext};
use semio_framework_value::ValueError;
use crate::scene_pointer_retirement::ScenePointerOwnerRetirement;

/// 📦 Owns a paid cursor and its original retained action across interrupted turns.
pub struct ScenePointerRetirementFlight {
    cursor: ScenePointerOwnerRetirement,
    action: Option<OriginalRetainedReceipt>,
}

impl ScenePointerRetirementFlight {
    /// 📥 Adopts an already-funded cursor; caller must prove its original Source owns the backing.
    pub fn from_source_owned(cursor: ScenePointerOwnerRetirement) -> Self { Self { cursor, action: None } }
    /// ⏳ Keeps retirement scheduled while either the cursor or its receipt remains live.
    pub fn is_pending(&self) -> bool { !self.cursor.is_empty() || self.action.is_some() }
    /// 🧾 Settles recorded work first, and advances at most one original field.
    pub fn step_original(&mut self, cx: &mut StepContext<'_>) -> Result<bool, ValueError> {
        if let Some(action) = self.action.as_mut() {
            if action.has_actual() && !action.is_settled() && !cx.settle_original_retained_receipt(action)? { return Ok(false); }
            if action.has_actual() && !action.is_settled() { return Ok(false); }
            if action.has_actual() && !cx.close_original_retained_receipt(&mut self.action)? { return Ok(false); }
        }
        if self.cursor.is_empty() { return Ok(self.action.is_none()); }
        let quote = self.cursor.next_demand();
        if !cx.reserve_original_retained_receipt(&mut self.action, quote)? { return Ok(false); }
        let cursor = &mut self.cursor;
        let action = self.action.as_mut().expect("funded original receipt");
        let performed = cx.with_original_source_effect(quote, |_, effect| {
            let (done, progress) = cursor.close_step(effect)?;
            if progress.copied_items != 0 { action.record(progress)?; }
            Ok::<_, ValueError>((done, progress))
        })?;
        if let Some((result, _work)) = performed { result?; }
        Ok(false)
    }
}
