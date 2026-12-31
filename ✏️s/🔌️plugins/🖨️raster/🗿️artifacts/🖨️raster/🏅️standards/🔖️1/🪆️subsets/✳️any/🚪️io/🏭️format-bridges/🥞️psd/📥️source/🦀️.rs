//! 📥️ Classifies native Photoshop imports without copying the original decoded file.
use super::{MAX_OUTPUT, RASTER_PSD_MAXIMUM_EDITABLE_RECORDS};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use semio_s_artifact_stdio_psd::{PsdError, PsdLimits, PsdOwnedAdmission};
use std::mem::size_of;

/// 🧭️ Routes a prepared source to the ordinary composite decoder or editable document planner.
#[derive(semio_framework_value::RetireOwned)]
pub enum RasterPsdSource {
    Composite(Vec<u8>),
    Editable { source: PsdOwnedAdmission, records: usize },
}

/// 🚫️ Refusal while retaining custody of the original PSD source.
#[derive(Debug)]
pub enum RasterPsdSourceError {
    Codec(PsdError),
    Authority(ValueError),
    Incomplete,
    Stopped,
}

impl From<PsdError> for RasterPsdSourceError {
    fn from(error: PsdError) -> Self {
        Self::Codec(error)
    }
}

impl From<ValueError> for RasterPsdSourceError {
    fn from(error: ValueError) -> Self {
        Self::Authority(error)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Phase {
    Header,
    Sections,
    Resources,
    LayerRecords,
    Ready,
    Stopped,
}

/// 🧵️ Holds one admitted file through bounded header and section validation.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdSourceWork {
    bytes: Vec<u8>,
    source: Option<PsdOwnedAdmission>,
    maximum_file_bytes: usize,
    records: usize,
    phase: Phase,
}

impl RasterPsdSourceWork {
    /// 📦️ Receives the caller's already retained, decoded input allocation.
    pub fn new(bytes: Vec<u8>, maximum_file_bytes: usize) -> Self {
        Self { bytes, source: None, maximum_file_bytes, records: 0, phase: Phase::Header }
    }

    /// 📎️ Borrows the exact input during admission, after refusal, or while waiting for transfer.
    pub fn source(&self) -> &[u8] {
        self.source.as_ref().map_or(self.bytes.as_slice(), PsdOwnedAdmission::bytes)
    }

    /// 🔢️ Reports the framed layer count, with zero identifying a composite-only input.
    pub fn layer_count(&self) -> Option<usize> {
        (self.phase == Phase::Ready).then_some(self.records)
    }

    /// 📏️ Quotes the fixed source-control movement for the next turn.
    pub fn next_copy_bytes(&self) -> usize {
        match self.phase {
            Phase::Header => size_of::<PsdOwnedAdmission>() + size_of::<Vec<u8>>() + 26,
            Phase::Sections | Phase::Resources | Phase::LayerRecords => size_of::<PsdOwnedAdmission>() + 64,
            Phase::Ready => size_of::<RasterPsdSource>() + size_of::<PsdOwnedAdmission>(),
            Phase::Stopped => 0,
        }
    }

    /// ⏱️ Admits one existing header, section, resource record, or layer envelope in a paid turn.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdSourceError> {
        if self.phase == Phase::Stopped {
            return Err(RasterPsdSourceError::Stopped);
        }
        let copied_bytes = self.next_copy_bytes();
        let grant = effect.grant();
        if self.phase == Phase::Ready || grant.maximum_items == 0 || grant.maximum_copy_bytes < copied_bytes
            || grant.maximum_depth < 2 || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        if let Err(error) = self.advance_source() {
            self.phase = Phase::Stopped;
            return Err(error.into());
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })
    }

    fn advance_source(&mut self) -> Result<(), PsdError> {
        match self.phase {
            Phase::Header => {
                let limits = PsdLimits {
                    maximum_file_bytes: self.maximum_file_bytes,
                    maximum_dimension: 300_000,
                    maximum_decoded_bytes: MAX_OUTPUT as u64,
                    maximum_layers: RASTER_PSD_MAXIMUM_EDITABLE_RECORDS,
                    ..PsdLimits::default()
                };
                match PsdOwnedAdmission::new(std::mem::take(&mut self.bytes), limits) {
                    Ok(source) => self.source = Some(source),
                    Err(failure) => {
                        self.bytes = failure.bytes;
                        return Err(failure.error);
                    }
                }
                self.phase = Phase::Sections;
            }
            Phase::Sections => {
                let source = self.source.as_mut().expect("PSD section admission has the original source");
                if source.advance(1).map_err(|failure| failure.error)?.done {
                    self.phase = Phase::Resources;
                }
            }
            Phase::Resources => {
                let source = self.source.as_mut().expect("PSD resource admission has the original source");
                if source.advance_resource(1).map_err(|failure| failure.error)?.done {
                    self.phase = Phase::LayerRecords;
                }
            }
            Phase::LayerRecords => {
                let source = self.source.as_mut().expect("PSD layer admission has the original source");
                self.records = source.begin_layer_records(1).map_err(|failure| failure.error)?.count;
                self.phase = Phase::Ready;
            }
            Phase::Ready | Phase::Stopped => unreachable!("terminal source admission"),
        }
        Ok(())
    }

    /// 📤️ Transfers a composite input or the original editable admission without copying bytes.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<Option<(RasterPsdSource, RetainedCloneProgress)>, RasterPsdSourceError>
    {
        if self.phase == Phase::Stopped {
            return Err(RasterPsdSourceError::Stopped);
        }
        let Some(records) = self.layer_count() else {
            return Err(RasterPsdSourceError::Incomplete);
        };
        let copied_bytes = self.next_copy_bytes();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copied_bytes || grant.maximum_depth < 2 || !effect.performed(1)? {
            return Ok(None);
        }
        let source = self.source.take().expect("prepared PSD admission has its original source");
        let result = if records == 0 {
            RasterPsdSource::Composite(source.into_bytes())
        } else {
            RasterPsdSource::Editable { source, records }
        };
        self.phase = Phase::Stopped;
        Ok(Some((result, RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })))
    }

    /// 🛑️ Stops further parsing while leaving the source available for controlled retirement.
    pub fn cancel(&mut self) {
        if let Some(source) = &mut self.source {
            source.cancel();
        }
        self.phase = Phase::Stopped;
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
