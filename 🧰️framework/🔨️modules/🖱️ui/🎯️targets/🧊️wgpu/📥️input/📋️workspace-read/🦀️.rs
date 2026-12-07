//! 📋️ One source-bound workspace clipboard read and its exact owned completion.
use super::{BoundedActionFault, ClipboardIntentRecipient, ClipboardIntentSource, InputState, OriginalClipboardIntent};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};

/// 🪪️ A workspace read belongs to its initiating source and one non-reusable slot generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceClipboardToken { pub source: ClipboardIntentSource, pub generation: u64 }

/// 📥️ `None` is an absent system clipboard; an empty string remains a present value.
pub type WorkspaceClipboardResult = Result<Option<String>, BoundedActionFault>;

pub(super) struct WorkspaceClipboardRead { token: WorkspaceClipboardToken, result: Option<WorkspaceClipboardResult>, taken: bool }

fn validate(token: WorkspaceClipboardToken, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if token.source.operation != cx.operation() || token.source.generation != cx.generation()
        || token.source.epoch == 0 || !cx.original_source_epoch().is_some_and(|epoch| epoch >= token.source.epoch) {
        return Err(ValueError::invariant("workspace clipboard read requires its original source").into());
    }
    Ok(())
}

impl<E: Clone> InputState<E> {
    /// 🎟️ Atomically retains one workspace recipient and its worker intent, or leaves both untouched on backpressure.
    pub fn begin_workspace_clipboard_read(&mut self, cx: &mut StepContext<'_>) -> Result<Option<WorkspaceClipboardToken>, OriginalTurnFailure> {
        let source = self.original_clipboard_source.ok_or_else(|| ValueError::invariant("workspace clipboard read has no admitted dispatch"))?;
        let generation = self.workspace_clipboard_generation.checked_add(1).ok_or_else(|| ValueError::invariant("workspace clipboard generation exhausted"))?;
        let token = WorkspaceClipboardToken { source, generation };
        validate(token, cx)?;
        if self.workspace_clipboard_read.is_some() || !self.original_clipboard_has_capacity() || cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        let bytes = std::mem::size_of::<Option<WorkspaceClipboardRead>>() + std::mem::size_of::<Option<OriginalClipboardIntent>>() + std::mem::size_of::<u64>();
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.workspace_clipboard_generation = generation;
        self.workspace_clipboard_read = Some(WorkspaceClipboardRead { token, result: None, taken: false });
        self.retain_original_clipboard_intent(ClipboardIntentRecipient::Workspace(token), None).unwrap_or_else(|_| unreachable!("workspace clipboard capacity was reserved"));
        Ok(Some(token))
    }

    /// 🧭️ Checks whether an original worker may transfer its completion into this fixed slot.
    pub fn accepts_workspace_clipboard_result(&self, token: WorkspaceClipboardToken) -> bool {
        self.workspace_clipboard_read.as_ref().is_some_and(|slot| slot.token == token && slot.result.is_none() && !slot.taken)
    }

    /// 📬️ Moves a completion after its caller has paid the fixed result-header transfer.
    pub fn record_workspace_clipboard_result(&mut self, token: WorkspaceClipboardToken, result: WorkspaceClipboardResult) -> Result<(), WorkspaceClipboardResult> {
        let Some(slot) = self.workspace_clipboard_read.as_mut().filter(|slot| slot.token == token && slot.result.is_none() && !slot.taken) else { return Err(result) };
        slot.result = Some(result);
        Ok(())
    }

    /// 📤️ Transfers the original completion once; outer `None` means it is still pending.
    pub fn take_workspace_clipboard_result(&mut self, token: WorkspaceClipboardToken, cx: &mut StepContext<'_>) -> Result<Option<WorkspaceClipboardResult>, OriginalTurnFailure> {
        validate(token, cx)?;
        let slot = self.workspace_clipboard_read.as_mut().filter(|slot| slot.token == token).ok_or_else(|| ValueError::invariant("workspace clipboard token is stale"))?;
        if slot.taken { return Err(ValueError::invariant("workspace clipboard result was already taken").into()); }
        if slot.result.is_none() { return Ok(None); }
        let bytes = std::mem::size_of::<Option<WorkspaceClipboardResult>>() + std::mem::size_of::<bool>();
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        slot.taken = true;
        Ok(slot.result.take())
    }

    /// ♻️ After the worker has drained, retires an untaken completion or the transferred slot.
    pub fn close_workspace_clipboard_read(&mut self, token: WorkspaceClipboardToken, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        validate(token, cx)?;
        let slot = self.workspace_clipboard_read.as_ref().filter(|slot| slot.token == token).ok_or_else(|| ValueError::invariant("workspace clipboard token is stale"))?;
        if slot.result.is_none() && !slot.taken { return Ok(false); }
        let release = match slot.result.as_ref() { Some(Ok(Some(text))) => text.capacity(), _ => 0 };
        let bytes = std::mem::size_of::<Option<WorkspaceClipboardRead>>();
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_release_bytes < release { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: release, ..Default::default() })?;
        cx.consume_fuel(1);
        drop(self.workspace_clipboard_read.take());
        Ok(true)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
