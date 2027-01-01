//! 🖼️ Paid incremental Raster thumbnail source and completed-result custody.
use semio_framework_ui_row_thumbnail::{Cells, CompletedThumbnail, SparseThumbnailSource, SparseThumbnailWork};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::RetireOwned;
use semio_s_artifact_raster_raster_model::{RasterImagePayload, SemioImageSnapshot};


/// 🪪️ Snapshot and asset provenance captured for one thumbnail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RasterThumbnailVersion {
    pub generation: u64,
    pub canonical_revision: [u8; 32],
}

struct RasterThumbnailSource(RasterImagePayload);
impl SparseThumbnailSource for RasterThumbnailSource {
    fn rgba(&self) -> &[u8] { &self.0.image().frames[0].rgba8 }
}

/// 🧵️ Holds one admitted image lease through bounded incremental scanning.
pub struct RasterThumbnailWork {
    work: SparseThumbnailWork<RasterThumbnailSource>,
    version: RasterThumbnailVersion,
    progress: u64,
}

/// ✅️ Holds only cells actually produced from the retained image.
pub struct RasterThumbnailReady {
    completed: CompletedThumbnail<RasterThumbnailSource>,
    version: RasterThumbnailVersion,
}

impl RasterThumbnailWork {
    /// 📏️ Quotes the fixed cursor and source transfer.
    pub fn demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 🎟️ Admits a paid image lease and returns it untouched on refusal.
    pub fn admit(image: RasterImagePayload, version: RasterThumbnailVersion, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(Self, RetainedCloneProgress), RasterImagePayload> {
        let demand = Self::demands();
        if !retained_clone_grant_admits(grant, demand) || image.image().frames.is_empty() { return RetainedWorkOutcome { result: Err(image), work: 0 }; }
        let (width, height) = (image.image().width as usize, image.image().height as usize);
        match SparseThumbnailWork::new(RasterThumbnailSource(image), width, height) {
            Ok(work) => RetainedWorkOutcome { result: Ok((Self { work, version, progress: 0 }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 },
            Err(source) => RetainedWorkOutcome { result: Err(source.0), work: 0 },
        }
    }

    /// 📏️ Quotes the fixed mutable scan frontier for one bounded turn.
    pub fn advance_demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<u64>(), depth: 1, ..Default::default() } }
    /// ⏭️ Advances by at most the supplied budget and the scanner turn ceiling.
    pub fn advance(&mut self, budget: usize) -> usize { let work = self.work.advance(budget); self.progress = self.progress.saturating_add(work as u64); work }
    /// 📈️ Returns completed pixel inspections and fixed cell skips.
    pub fn progress(&self) -> u64 { self.progress }
    /// 🪪️ Reports whether the original image remains in this worker.
    pub fn has_source(&self) -> bool { self.work.has_source() }
    /// 🔐️ Tests the full captured frontier and exact retained image.
    pub fn matches_source(&self, version: RasterThumbnailVersion, image: &SemioImageSnapshot) -> bool { self.version == version && self.work.source_matches(|source| std::ptr::eq(source.0.image(), image)) }
    /// ✅️ Reports whether a complete result may be validated.
    pub fn is_complete(&self) -> bool { self.work.is_complete() }
    /// 📏️ Quotes the fixed certified-result transfer.
    pub fn publish_demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<RasterThumbnailReady>(), depth: 1, ..Default::default() } }
    /// 🪪️ Publishes only for the captured version, exact image and funded transfer.
    pub fn take_if(&mut self, version: RasterThumbnailVersion, image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(RasterThumbnailReady, RetainedCloneProgress)>, ()> {
        let demand = Self::publish_demands();
        if !self.work.is_complete() || self.version != version { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        if !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let ready = self.work.take_if(|source| std::ptr::eq(source.0.image(), image)).map(|completed| (RasterThumbnailReady { completed, version }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        let work = u128::from(ready.is_some());
        RetainedWorkOutcome { result: Ok(ready), work }
    }
    /// 📏️ Quotes the fixed source handback for cancellation.
    pub fn cancel_demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<RasterImagePayload>>(), depth: 1, ..Default::default() } }
    /// 🛑️ Returns the funded lease for controlled retirement without partial cells.
    pub fn cancel(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(RasterImagePayload, RetainedCloneProgress)>, ()> {
        let demand = Self::cancel_demands();
        if !self.work.has_source() { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        if !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let source = self.work.cancel().map(|source| (source.0, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        RetainedWorkOutcome { result: Ok(source), work: 1 }
    }
}

impl RasterThumbnailReady {
    /// 🎨️ Borrows the certified fixed cells.
    pub fn cells(&self) -> &Cells { self.completed.cells() }
    /// 🔎️ Borrows the same image that produced these cells.
    pub fn image(&self) -> &SemioImageSnapshot { self.completed.source().0.image() }
    /// 🪪️ Returns the captured source provenance.
    pub fn version(&self) -> RasterThumbnailVersion { self.version }
    /// 📤️ Transfers the image lease and certified cells to their next owner.
    fn into_parts(self) -> (RasterImagePayload, Cells) { let (source, cells) = self.completed.into_parts(); (source.0, cells) }
}

/// 📥️ A fixed recipient that retains one source-certified thumbnail.
#[derive(Default)]
pub struct RasterThumbnailSlot { ready: Option<RasterThumbnailReady> }

impl RasterThumbnailSlot {
    /// 📏️ Quotes the fixed result transfer into this recipient.
    pub fn install_demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<RasterThumbnailReady>(), depth: 1, ..Default::default() } }
    /// 🎟️ Installs only a funded, current result into an empty recipient.
    pub fn install(&mut self, ready: RasterThumbnailReady, version: RasterThumbnailVersion, image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<RetainedCloneProgress, RasterThumbnailReady> {
        let demand = Self::install_demands();
        if self.ready.is_some() || ready.version() != version || !std::ptr::eq(ready.image(), image) || !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(ready), work: 0 }; }
        self.ready = Some(ready);
        RetainedWorkOutcome { result: Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), work: 1 }
    }
    /// 🔎️ Borrows cells only while both source identity and provenance remain current.
    pub fn read(&self, version: RasterThumbnailVersion, image: &SemioImageSnapshot) -> Option<&Cells> {
        let ready = self.ready.as_ref()?;
        (ready.version() == version && std::ptr::eq(ready.image(), image)).then(|| ready.cells())
    }
    /// 📤️ Transfers a funded previous result to the caller for controlled retirement.
    pub fn take(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(RasterThumbnailReady, RetainedCloneProgress)>, ()> {
        let demand = Self::install_demands();
        if self.ready.is_none() { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        if !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let ready = self.ready.take().map(|ready| (ready, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        RetainedWorkOutcome { result: Ok(ready), work: 1 }
    }
}

impl RetireOwned for RasterThumbnailSlot {
    type RetirementCursor = <Option<RasterThumbnailReady> as RetireOwned>::RetirementCursor;
    fn retirement_seed(mut self) -> Self::RetirementCursor { self.ready.take().retirement_seed() }
    fn controlled_retirement_supported() -> bool { <Option<RasterThumbnailReady> as RetireOwned>::controlled_retirement_supported() }
}

impl RetireOwned for RasterThumbnailWork {
    type RetirementCursor = <Option<RasterImagePayload> as RetireOwned>::RetirementCursor;
    fn retirement_seed(mut self) -> Self::RetirementCursor { self.work.cancel().map(|source| source.0).retirement_seed() }
    fn controlled_retirement_supported() -> bool { <Option<RasterImagePayload> as RetireOwned>::controlled_retirement_supported() }
}

impl RetireOwned for RasterThumbnailReady {
    type RetirementCursor = <RasterImagePayload as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.into_parts().0.retirement_seed() }
    fn controlled_retirement_supported() -> bool { <RasterImagePayload as RetireOwned>::controlled_retirement_supported() }
}

#[path = "🗃️session/🦀️.rs"]
pub mod session;
#[path = "📥️producer/🦀️.rs"]
pub mod producer;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
