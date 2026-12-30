//! 🧺️ Checks the original file's resource dependencies before compacting an owned GLB BIN interval.
use super::bin_window::BinWindow;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{
    io::{data_uri, import::BufferSource},
    schema::snapshot::GltfDocument,
};
use std::{mem::size_of, ops::Range};

/// 📂️ A direct input either yields its original BIN bytes, has no BIN owner, or needs package lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DirectResourceOutcome { Bin, NoBin, Package }

/// 🧮️ Visits each reference at most once before any raw bytes are touched.
pub(super) struct DirectResources {
    ordinal: usize,
    remaining_bytes: usize,
    outcome: Option<DirectResourceOutcome>,
    bin: Option<BinWindow>,
}

impl Default for DirectResources {
    fn default() -> Self {
        Self { ordinal: 0, remaining_bytes: 1 << 30, outcome: None, bin: None }
    }
}

impl DirectResources {
    pub(super) fn remaining_bytes(&self) -> usize { self.remaining_bytes }

    pub(super) fn result(&self) -> Option<DirectResourceOutcome> {
        self.outcome.or_else(|| self.bin.as_ref().filter(|bin| bin.ready()).map(|_| DirectResourceOutcome::Bin))
    }

    /// 🔎️ Identifies package references before the original file can be withdrawn.
    pub(super) fn references_complete(&self, document: &GltfDocument) -> bool {
        self.ordinal == document.buffers.len().saturating_add(document.images.len())
    }

    /// ⏱️ Inspects one typed URI without borrowing or changing original file bytes.
    pub(super) fn scan(&mut self, document:&GltfDocument, unresolved:bool, cx:&mut StepContext<'_>) -> Result<(),OriginalTurnFailure> {
        if self.outcome.is_some() || self.references_complete(document) || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining()==0 { return Ok(()); }
        let reference = if let Some(buffer) = document.buffers.get(self.ordinal) {
            match BufferSource::for_buffer(buffer, self.ordinal) {
                BufferSource::External(_) => (true, 0),
                BufferSource::DataUri(uri) => (false, uri.len()),
                BufferSource::GlbBin | BufferSource::Missing => (false, 0),
            }
        } else {
            let image = document.images.get(self.ordinal-document.buffers.len()).ok_or_else(||ValueError::invariant("glTF resource ordinal changed"))?;
            match image.uri.as_deref() { Some(uri) if data_uri::has_scheme(uri) => (false,uri.len()), Some(_) => (true,0), None => (false,0) }
        };
        let demand=RetainedCloneProgress{copied_items:1,copied_bytes:2*size_of::<usize>()+size_of::<Option<DirectResourceOutcome>>(),..Default::default()};
        if cx.retained_grant().maximum_depth==0 || !demand.fits(cx.retained_grant()) { return Ok(()); }
        cx.consume_fuel(1);cx.consume_retained(demand)?;
        if reference.0 && !unresolved { self.outcome=Some(DirectResourceOutcome::Package); }
        else { self.remaining_bytes=self.remaining_bytes.checked_sub(reference.1).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"glTF embedded resources exceed the package limit"))?;self.ordinal+=1; }
        Ok(())
    }

    /// ⏱️ Examines one document reference or advances one paid binary page.
    pub(super) fn advance(
        &mut self,
        document: &GltfDocument,
        range: Option<Range<usize>>,
        bytes: &mut Vec<u8>,
        cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        self.advance_mode(document,range,bytes,false,cx)
    }

    pub(super) fn advance_mode(&mut self, document:&GltfDocument, range:Option<Range<usize>>, bytes:&mut Vec<u8>, unresolved:bool, cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
        if self.result().is_some() || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(());
        }
        if let Some(bin) = self.bin.as_mut() {
            bin.advance(bytes, cx)?;
            return Ok(());
        }
        let previous = self.ordinal;
        self.scan(document, unresolved, cx)?;
        if self.ordinal != previous || self.outcome.is_some() || !self.references_complete(document) { return Ok(()); }
        if let Some((range, buffer)) = range.zip(document.buffers.first().filter(|buffer| buffer.uri.is_none())) {
            self.bin = BinWindow::begin(bytes, range, buffer.byte_length, cx)?;
        } else {
            let demand = RetainedCloneProgress {
                copied_items: 1,
                copied_bytes: size_of::<Option<DirectResourceOutcome>>(),
                ..Default::default()
            };
            if cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) {
                return Ok(());
            }
            cx.consume_fuel(1);
            cx.consume_retained(demand)?;
            self.outcome = Some(DirectResourceOutcome::NoBin);
        }
        Ok(())
    }
}
