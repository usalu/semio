//! 📥️ A bounded, paid collector for consecutively delivered Original byte pages.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::ValueError;

#[derive(Default)]
pub(super) struct RetainedByteCollector {
    pub(super) bytes: Vec<u8>,
    declared: Option<usize>,
    page_start: usize,
    page_offset: usize,
    page_identity: Option<(usize, usize)>,
}

impl RetainedByteCollector {
    pub(super) fn for_extent(declared: usize) -> Self {
        Self { declared: Some(declared), ..Self::default() }
    }
    pub(super) fn page_start(&self) -> usize {
        self.page_start
    }
    pub(super) fn is_page_boundary(&self) -> bool {
        self.page_offset == 0
    }

    pub(super) fn admit_backing(&mut self, length: usize, maximum: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.declared != Some(length) {
            return Err(ValueError::invariant("retained byte extent changed").into());
        }
        semio_s_artifact_layout_layout_engine_export::admit_original_byte_backing(&mut self.bytes, length, maximum, cx)
    }

    pub(super) fn append(&mut self, declared: usize, page_start: usize, page: &[u8], cx: &mut StepContext<'_>) -> Result<(usize, bool), OriginalTurnFailure> {
        let identity = (page.as_ptr() as usize, page.len());
        if self.declared != Some(declared) || self.page_identity.is_some_and(|expected| expected != identity) || page_start != self.page_start || page_start.checked_add(self.page_offset) != Some(self.bytes.len()) {
            return Err(ValueError::invariant("retained byte page does not follow its source offset").into());
        }
        let count = super::append_retained_export_page(&mut self.bytes, declared, page, &mut self.page_offset, cx)?;
        if count != 0 {
            self.page_identity = Some(identity);
        }
        let finished = count != 0 && self.page_offset == page.len();
        if finished {
            self.page_start = self.page_start.checked_add(page.len()).ok_or_else(|| ValueError::invariant("retained byte page offset overflow"))?;
            self.page_offset = 0;
            self.page_identity = None;
        }
        Ok((count, finished))
    }
}
