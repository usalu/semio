//! 📦️ Connects checked BRep header admission to the same original-file blob stream.
use super::{NaturalBrepHeader, SourceCarrierHeader};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use semio_plugin::original_media::{natural_source::{NaturalBlobIngest, NaturalBlobReceipt, NaturalBlobSink, NaturalPagedRead}, with_picker_original_effect};

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

/// 🪢️ Holds the source-bound header, its rewound reader, and the blob ingest in order.
pub struct NaturalBrepArchive<const N: usize> {
    binding: OriginalSourceBinding,
    header: NaturalBrepHeader<N>,
    reader: Option<NaturalPagedRead<N>>,
    ingest: Option<NaturalBlobIngest<N>>,
}

impl<const N: usize> NaturalBrepArchive<N> {
    /// 🌱️ Moves the header owner into the pipeline only under the original Source.
    pub fn admit(input: &mut Option<NaturalBrepHeader<N>>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if input.is_none() || output.is_some() { return Err(ValueError::invariant("natural BRep archive admission is invalid").into()); }
        let binding = OriginalSourceBinding::borrow(cx);
        with_picker_original_effect(cx, |effect| {
            let d = RetirementDemand { copy_bytes: std::mem::size_of::<(Option<NaturalBrepHeader<N>>, Option<Self>)>(), depth: 1, ..Default::default() };
            if !effect.funds(d, 1)? { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(ValueError::invariant("natural BRep archive admission is unfunded")); }
            *output = Some(Self { binding, header: input.take().expect("funded header"), reader: None, ingest: None });
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })
        })?;
        Ok(output.is_some())
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) { return Err(ValueError::invariant("natural BRep archive caller changed").into()); }
        Ok(())
    }

    /// ⏭️ Checks the source, rewinds it, then advances the real host sink until commit.
    pub fn advance(&mut self, sink: &mut impl NaturalBlobSink, cx: &mut StepContext<'_>) -> Result<Option<NaturalBlobReceipt>, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        if let Some(ingest) = self.ingest.as_mut() { return ingest.advance(sink, cx); }
        if self.reader.is_some() {
            NaturalBlobIngest::admit(&mut self.reader, &mut self.ingest, cx)?;
            return Ok(None);
        }
        if self.header.advance(cx)? { self.header.take_reader(&mut self.reader, cx)?; }
        Ok(None)
    }

    /// 🏷️ The validated producer claim, separate from the host-confirmed blob address.
    pub fn source_id(&self) -> Option<&str> { self.header.source_id() }
    /// 📏️ The checked source metadata.
    pub fn header(&self) -> Option<SourceCarrierHeader> { self.header.header() }
    /// 📐️ The exact Pack range in the unchanged whole-file blob.
    pub fn pack_range(&self) -> Option<std::ops::Range<usize>> { self.header.pack_range() }

    /// 🎁️ Closes the sink and returns the original source for retirement at every stage.
    pub fn close(&mut self, sink: &mut impl NaturalBlobSink, output: &mut Option<ControlledRetirement<PagedBytes<N>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if output.is_some() { return Err(ValueError::invariant("natural BRep source return is occupied").into()); }
        if let Some(ingest) = self.ingest.as_mut() { return ingest.close(sink, output, cx); }
        if let Some(reader) = self.reader.as_mut() { return reader.return_source(output, cx); }
        self.header.return_source(output, cx)
    }
}
