//! 🖼️ A completed Raster preview remains paired with its exact immutable image lease.
use super::{RasterImagePayload, SemioImageSnapshot};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// 🪪️ The authoritative snapshot and content identity at the preview publication frontier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct RasterPreviewVersion {
    pub base_revision: u64,
    pub generation: u64,
    pub canonical_revision: [u8; 32],
    pub asset_digest: [u8; 8],
}

/// 🪆️ Fixed derived cells and the exact paid source lease share controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPreviewImage {
    image: RasterImagePayload,
    cells: [[u8; 4]; 256],
    version: RasterPreviewVersion,
}

impl RasterPreviewImage {
    /// 📏️ Quotes the fixed source, provenance and cell transfer; shared allocation is a separate birth.
    pub fn pair_demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 🎟️ Transfers completed cells only for the exact current revision, asset and live source lease.
    pub fn admit(image: RasterImagePayload, cells: [[u8; 4]; 256], captured: RasterPreviewVersion, current: RasterPreviewVersion, current_image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(Self, RetainedCloneProgress), (RasterImagePayload, [[u8; 4]; 256])> {
        let demand = Self::pair_demands();
        if captured != current || !std::ptr::eq(image.image(), current_image) || !retained_clone_grant_admits(grant, demand) {
            return RetainedWorkOutcome { result: Err((image, cells)), work: 0 };
        }
        RetainedWorkOutcome { result: Ok((Self { image, cells, version: captured }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
    }
    /// 🔎️ Borrows the exact paired image without an additional alias.
    pub fn image(&self) -> &SemioImageSnapshot { self.image.image() }
    /// 🎨️ Borrows fully completed cells without copying the source.
    pub fn cells(&self) -> &[[u8; 4]; 256] { &self.cells }
    /// 🪪️ Returns the captured source provenance.
    pub fn version(&self) -> RasterPreviewVersion { self.version }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
