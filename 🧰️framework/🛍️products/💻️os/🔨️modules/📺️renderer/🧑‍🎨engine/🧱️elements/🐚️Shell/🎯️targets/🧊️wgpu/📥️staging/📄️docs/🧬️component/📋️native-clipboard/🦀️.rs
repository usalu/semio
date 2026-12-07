use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_ui_wgpu_input::ClipboardIntentSource;

const TEXT_PAGE_BYTES: usize = 4096;

#[derive(Default)]
pub struct NativeWorkspaceClipboard {
    source: Option<ClipboardIntentSource>,
    phase: Publication,
    text: Option<String>,
}

#[derive(Default, PartialEq, Eq)]
enum Publication {
    #[default]
    Idle,
    Waiting,
    Submitted,
}

impl NativeWorkspaceClipboard {
    pub fn pending(&self) -> bool {
        self.phase != Publication::Idle
    }

    /// 🎟️ Reports whether the current deferred operation admitted a clipboard source.
    pub fn is_bound(&self) -> bool {
        self.source.is_some()
    }

    pub fn bind(&mut self, source: ClipboardIntentSource, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        validate_source(source, cx)?;
        if self.pending() || self.text.is_some() {
            return Err(ValueError::invariant("workspace clipboard publication still owns its original dispatch").into());
        }
        let bytes = std::mem::size_of::<ClipboardIntentSource>();
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes {
            return Ok(false);
        }
        cx.consume_retained(RetainedCloneProgress { copied_bytes: bytes, ..Default::default() })?;
        self.source = Some(source);
        Ok(true)
    }

    pub fn wrote(&mut self, from_dispatch: bool) {
        debug_assert!(self.text.is_none() && self.phase != Publication::Submitted);
        self.phase = if from_dispatch && self.source.is_some() { Publication::Waiting } else { Publication::Idle };
    }

    pub fn advance(&mut self, source_text: Option<&str>, target: Option<ClipboardIntentSource>, target_ready: bool, cx: &mut StepContext<'_>, publish: impl FnOnce(String)) -> Result<bool, OriginalTurnFailure> {
        if !self.pending() {
            self.source = None;
            return Ok(false);
        }
        self.validate(cx)?;
        if self.phase == Publication::Submitted {
            self.phase = Publication::Idle;
            self.source = None;
            return Ok(false);
        }
        let source = source_text.ok_or_else(|| ValueError::invariant("workspace clipboard lost its published fragment"))?;
        if source.len() > semio_framework::kernel::CLIPBOARD_TEXT_MAX_BYTES {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "workspace clipboard text exceeds the clipboard byte limit").into());
        }
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(true);
        }
        if self.text.is_none() {
            if grant.maximum_capacity_bytes < source.len() || grant.maximum_copy_bytes < std::mem::size_of::<String>() {
                return Ok(true);
            }
            let mut text = String::new();
            text.try_reserve_exact(source.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "workspace clipboard text allocation failed"))?;
            let capacity = text.capacity();
            self.text = Some(text);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<String>(), retained_capacity_bytes: capacity, ..Default::default() })?;
        } else if let Some(text) = self.text.as_mut().filter(|text| text.len() < source.len()) {
            let page = clipboard_text_page(source, text.len(), grant.maximum_copy_bytes.min(TEXT_PAGE_BYTES));
            if page.is_empty() {
                return Ok(true);
            }
            text.push_str(page);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: page.len(), ..Default::default() })?;
        } else {
            if target != self.source {
                return Err(ValueError::invariant("workspace clipboard target lost the originating dispatch").into());
            }
            let bytes = std::mem::size_of::<semio_ui_wgpu_input::OriginalClipboardIntent>();
            if !target_ready || grant.maximum_copy_bytes < bytes {
                return Ok(true);
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            publish(self.text.take().expect("workspace clipboard text was funded and copied"));
            self.phase = Publication::Submitted;
        }
        cx.consume_fuel(1);
        Ok(true)
    }

    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.pending() {
            self.validate(cx)?;
        }
        if let Some(text) = self.text.as_ref() {
            let bytes = text.capacity();
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < bytes {
                return Ok(false);
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            drop(self.text.take());
        }
        self.phase = Publication::Idle;
        self.source = None;
        Ok(true)
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let source = self.source.ok_or_else(|| ValueError::invariant("workspace clipboard has no original dispatch"))?;
        validate_source(source, cx)
    }
}

fn validate_source(source: ClipboardIntentSource, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    if source.epoch == 0 || source.operation != cx.operation() || source.generation != cx.generation()
        || !cx.original_source_epoch().is_some_and(|epoch| epoch >= source.epoch)
    {
        return Err(ValueError::invariant("workspace clipboard must settle on its original dispatch").into());
    }
    Ok(())
}

fn clipboard_text_page(source: &str, start: usize, maximum: usize) -> &str {
    let mut end = start.saturating_add(maximum).min(source.len());
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    &source[start..end]
}

#[cfg(test)]
mod tests {
    use super::clipboard_text_page;

    #[test]
    fn text_pages_preserve_exact_utf8() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
        for row in rows {
            let source = row["source"].as_str().unwrap();
            let maximum = row["limit"].as_u64().unwrap() as usize;
            let mut offset = 0;
            for expected in row["pages"].as_array().unwrap() {
                let page = clipboard_text_page(source, offset, maximum);
                assert_eq!(page, expected.as_str().unwrap());
                assert!(page.len() <= maximum);
                offset += page.len();
            }
            assert_eq!(offset, source.len());
        }
    }
}
