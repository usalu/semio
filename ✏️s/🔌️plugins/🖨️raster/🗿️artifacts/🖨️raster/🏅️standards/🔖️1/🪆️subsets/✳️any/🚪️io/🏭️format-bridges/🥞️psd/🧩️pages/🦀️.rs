//! 🧩️ Funded transfer from bounded Photoshop sample pages to one private Raster plane.
use super::{extent, MAX_OUTPUT};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_psd::PsdRect;
use std::mem::size_of;

const PAGE_SAMPLES: usize = 1024;

/// 🌓️ The admitted PSD colour or user mask plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum RasterPsdPlaneKind {
    Rgba,
    Mask,
}

impl RasterPsdPlaneKind {
    fn stride(self) -> usize {
        match self { Self::Rgba => 4, Self::Mask => 1 }
    }
}

/// 🔑️ Binds a private plane to one source record and original geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct RasterPsdPlaneKey {
    pub layer: usize,
    pub kind: RasterPsdPlaneKind,
    pub rect: PsdRect,
}

/// 🛑️ A refusal preserves the private allocation for controlled retirement.
#[derive(Debug)]
pub enum RasterPsdPlaneError {
    Extent,
    Page,
    Incomplete,
    Stopped,
    Capacity,
    Authority(ValueError),
}

impl From<ValueError> for RasterPsdPlaneError {
    fn from(error: ValueError) -> Self {
        Self::Authority(error)
    }
}

/// 📦️ A complete private plane whose byte allocation can move into asset construction.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdCollectedPlane {
    pub key: RasterPsdPlaneKey,
    pub bytes: Vec<u8>,
}

/// 🧵️ Receives consecutive pages for one plane within the caller's private import stream.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdPlaneCollector {
    key: RasterPsdPlaneKey,
    expected: usize,
    limit: usize,
    bytes: Vec<u8>,
    stopped: bool,
}

impl RasterPsdPlaneCollector {
    /// 📐️ Validates the admitted extent while leaving the byte allocation empty.
    pub fn new(key: RasterPsdPlaneKey, maximum_bytes: usize) -> Result<Self, RasterPsdPlaneError> {
        let (_, _, samples) = extent(key.rect).map_err(|_| RasterPsdPlaneError::Extent)?;
        let expected = samples * key.kind.stride();
        let limit = maximum_bytes.min(MAX_OUTPUT);
        if expected > limit {
            return Err(RasterPsdPlaneError::Capacity);
        }
        Ok(Self { key, expected, limit, bytes: Vec::new(), stopped: false })
    }

    /// 📏️ Number of accepted samples in the assembled prefix.
    pub fn samples(&self) -> usize {
        self.bytes.len() / self.key.kind.stride()
    }

    /// ⛽️ Quotes the one contiguous reservation without initializing any image bytes.
    pub fn reservation(&self) -> RetirementDemand {
        if self.stopped || self.bytes.capacity() != 0 {
            return RetirementDemand::default();
        }
        RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), capacity_bytes: self.expected, depth: 2, ..Default::default() }
    }

    /// 🧱️ Reserves the exact destination under the original capacity grant.
    pub fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdPlaneError> {
        if self.stopped {
            return Err(RasterPsdPlaneError::Stopped);
        }
        let demand = self.reservation();
        let grant = effect.grant();
        if demand.capacity_bytes == 0 || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand)
            || effect.actual().is_some() || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        self.bytes.try_reserve_exact(self.expected).map_err(|_| RasterPsdPlaneError::Capacity)?;
        let capacity = self.bytes.capacity();
        *effect.actual() = Some(capacity);
        if capacity > self.limit || capacity > grant.maximum_capacity_bytes {
            self.stopped = true;
            return Err(RasterPsdPlaneError::Capacity);
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
    }

    /// 📥️ Copies a paid prefix of an offered page; the caller retains and retires the source page.
    pub fn append(&mut self, key: RasterPsdPlaneKey, offset: usize, page: &[u8], effect: &mut RetainedAllocationEffect<'_>)
        -> Result<RetainedCloneProgress, RasterPsdPlaneError>
    {
        if self.stopped {
            return Err(RasterPsdPlaneError::Stopped);
        }
        let stride = self.key.kind.stride();
        if key != self.key || offset != self.samples() || page.is_empty() || page.len() % stride != 0
            || page.len() / stride > PAGE_SAMPLES || page.len() > self.expected - self.bytes.len() {
            return Err(RasterPsdPlaneError::Page);
        }
        let grant = effect.grant();
        let samples = (page.len() / stride).min(grant.maximum_items).min(grant.maximum_copy_bytes / stride)
            .min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
        if self.bytes.capacity() == 0 || grant.maximum_depth < 2 || samples == 0 || !effect.performed(samples as u64)? {
            return Ok(RetainedCloneProgress::default());
        }
        let copied_bytes = samples * stride;
        self.bytes.extend_from_slice(&page[..copied_bytes]);
        Ok(RetainedCloneProgress { copied_items: samples, copied_bytes, ..Default::default() })
    }

    /// 📤️ Moves a fully assembled plane without copying or dropping its allocation.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<Option<(RasterPsdCollectedPlane, RetainedCloneProgress)>, RasterPsdPlaneError>
    {
        if self.stopped {
            return Err(RasterPsdPlaneError::Stopped);
        }
        if self.bytes.len() != self.expected {
            return Err(RasterPsdPlaneError::Incomplete);
        }
        let copied_bytes = size_of::<RasterPsdCollectedPlane>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copied_bytes || grant.maximum_depth < 2 || !effect.performed(1)? {
            return Ok(None);
        }
        self.stopped = true;
        let output = RasterPsdCollectedPlane { key: self.key, bytes: std::mem::take(&mut self.bytes) };
        Ok(Some((output, RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })))
    }

    /// 🛑️ Stops further accepts while preserving custody for bounded retirement.
    pub fn cancel(&mut self) {
        self.stopped = true;
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
