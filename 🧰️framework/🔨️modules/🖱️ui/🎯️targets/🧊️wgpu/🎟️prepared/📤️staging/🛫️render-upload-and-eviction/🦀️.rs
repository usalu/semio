//! 🛫️ Render upload and eviction: the render directive, the prepared render upload and the prepared render eviction. See [`super`].

use super::*;

/// 🧲️ Presentation behavior selected during worker preparation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderDirective {
    FullRedraw,
    DamageOnly,
    PreservePreviousOnFailure,
}

/// 🧷️ One packed render vertex replacement in a mesh preview.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PreparedMeshPreviewPatch {
    pub vertex: u32,
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

/// 🧩️ A bounded, allocation-free page of strictly ordered vertex replacements.
#[derive(Clone, Debug)]
pub struct PreparedMeshPreviewPage {
    patches: [PreparedMeshPreviewPatch; 64],
    len: usize,
}

impl PreparedMeshPreviewPage {
    pub const CAPACITY: usize = 64;
    pub const MAX_BATCH_PAGES: usize = 8;

    pub fn new() -> Self { Self { patches: [PreparedMeshPreviewPatch::default(); 64], len: 0 } }

    pub fn as_slice(&self) -> &[PreparedMeshPreviewPatch] { &self.patches[..self.len] }

    pub fn try_push(&mut self, patch: PreparedMeshPreviewPatch) -> Result<(), PreparedMeshPreviewPatch> {
        if self.len == self.patches.len() || self.as_slice().last().is_some_and(|last| last.vertex >= patch.vertex) || !patch.position.iter().chain(patch.normal.iter()).all(|value| value.is_finite()) {
            return Err(patch);
        }
        self.patches[self.len] = patch;
        self.len += 1;
        Ok(())
    }
}

impl PartialEq for PreparedMeshPreviewPage {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice().len() == other.as_slice().len() && self.as_slice().iter().zip(other.as_slice()).all(|(a, b)| a.vertex == b.vertex && a.position.iter().chain(a.normal.iter()).zip(b.position.iter().chain(b.normal.iter())).all(|(x, y)| x.to_bits() == y.to_bits()))
    }
}

impl Default for PreparedMeshPreviewPage {
    fn default() -> Self { Self::new() }
}

/// 🚦 Whether one page advances a staged preview or repeats its last accepted page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreparedMeshPreviewPageDisposition { Next, Duplicate, Refused }

/// 🧮️ Fixed-size sequencing state for a single preview sample.
#[derive(Clone, Debug, Default)]
pub struct PreparedMeshPreviewSequence {
    next: u64,
    last: Option<(u32, bool, PreparedMeshPreviewPage)>,
    sealed: bool,
}

impl PreparedMeshPreviewSequence {
    pub fn classify(&self, index: u32, final_page: bool, page: &PreparedMeshPreviewPage) -> PreparedMeshPreviewPageDisposition {
        use PreparedMeshPreviewPageDisposition::*;
        if page.as_slice().is_empty() { return Refused; }
        if let Some((last_index, last_final, last_page)) = &self.last {
            if *last_index == index {
                let same = *last_final == final_page && last_page.as_slice().len() == page.as_slice().len() && last_page.as_slice().iter().zip(page.as_slice()).all(|(a, b)| a.vertex == b.vertex && a.position.iter().chain(a.normal.iter()).zip(b.position.iter().chain(b.normal.iter())).all(|(x, y)| x.to_bits() == y.to_bits()));
                return if same { Duplicate } else { Refused };
            }
        }
        if self.sealed || u64::from(index) != self.next { return Refused; }
        if let Some((_, _, previous)) = &self.last {
            if previous.as_slice().last().unwrap().vertex >= page.as_slice()[0].vertex { return Refused; }
        }
        Next
    }

    pub fn commit(&mut self, index: u32, final_page: bool, page: &PreparedMeshPreviewPage) -> bool {
        if self.classify(index, final_page, page) != PreparedMeshPreviewPageDisposition::Next { return false; }
        self.next = u64::from(index) + 1;
        self.last = Some((index, final_page, page.clone()));
        self.sealed = final_page;
        true
    }

    pub fn next_page(&self) -> u64 { self.next }
    pub fn sealed(&self) -> bool { self.sealed }
}

/// 📤️ Typed upload data owned by the prepared transaction.
#[derive(Debug, PartialEq)]
pub enum PreparedRenderUpload {
    #[cfg(any(test, feature = "testkit"))]
    GlyphAtlas {
        pixels: Vec<u8>,
        width: u32,
        height: u32,
    },
    #[cfg(any(test, feature = "testkit"))]
    IconAtlas {
        pixels: Vec<u8>,
        width: u32,
        height: u32,
    },
    GlyphAtlasPages {
        pixels: PreparedAtlasPages,
    },
    IconAtlasPages {
        pixels: PreparedAtlasPages,
    },
    #[cfg(any(test, feature = "testkit"))]
    Raster {
        key: String,
        pixels: Vec<u8>,
        width: u32,
        height: u32,
    },
    RasterPages {
        key: String,
        pixels: PreparedRasterPages,
    },
    SceneRaster {
        key: String,
        lease: semio_ui_raster_owner::SceneRasterLease,
    },
    Mesh {
        key: String,
        version: u64,
        lease: Mesh3dLease,
    },
    MeshPreview {
        identity: PreparedMeshPreviewIdentity,
        page_index: u32,
        final_page: bool,
        patches: PreparedMeshPreviewPage,
        acknowledger: Option<PreparedMeshPreviewAcknowledger>,
    },
}

/// 🧹️ UI-thread GPU cache invalidation selected during worker preparation.
#[derive(Debug, PartialEq, Eq)]
pub enum PreparedRenderEviction {
    Mesh { key: String },
}

impl PreparedRenderEviction {
    pub fn byte_len(&self) -> Option<usize> {
        match self {
            Self::Mesh { key } => Some(key.len()),
        }
    }
}

impl PreparedRenderUpload {
    pub fn next_close_demands(&self, maximum_copy_bytes: usize) -> Result<RetainedCloneGrant, ValueError> {
        if let Self::SceneRaster { key, lease } = self {
            if key.capacity() == 0 && !lease.terminal_is_empty() {
                let demand = lease.next_close_demand(maximum_copy_bytes)?;
                return Ok(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth });
            }
        }
        let mut demand = prepared_owner_demands(self.terminal_is_empty(), self.next_close_release_byte_demand())?;
        demand.maximum_copy_bytes = self.next_close_copy_byte_demand()?;
        Ok(demand)
    }

    pub fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        match self {
            #[cfg(any(test, feature = "testkit"))]
            Self::GlyphAtlas { pixels, .. } | Self::IconAtlas { pixels, .. } | Self::Raster { pixels, .. } => Ok(usize::from(!pixels.is_empty())),
            Self::GlyphAtlasPages { pixels } | Self::IconAtlasPages { pixels } => pixels.next_close_copy_byte_demand(),
            Self::MeshPreview { acknowledger, .. } => Ok(acknowledger.as_ref().map_or(0, |owner| owner.close_demand().copy_bytes)),
            _ => Ok(0),
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        match self {
            #[cfg(any(test, feature = "testkit"))]
            Self::GlyphAtlas { pixels, .. } | Self::IconAtlas { pixels, .. } => pixels.capacity() == 0,
            Self::GlyphAtlasPages { pixels } | Self::IconAtlasPages { pixels } => pixels.terminal_is_empty(),
            #[cfg(any(test, feature = "testkit"))]
            Self::Raster { key, pixels, .. } => pixels.capacity() == 0 && key.capacity() == 0,
            Self::RasterPages { key, pixels } => pixels.terminal_is_empty() && key.capacity() == 0,
            Self::SceneRaster { key, lease } => key.capacity() == 0 && lease.terminal_is_empty(),
            Self::Mesh { key, .. } => key.capacity() == 0,
            Self::MeshPreview { acknowledger, .. } => acknowledger.is_none(),
        }
    }

    pub fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        match self {
            #[cfg(any(test, feature = "testkit"))]
            Self::GlyphAtlas { pixels, .. } | Self::IconAtlas { pixels, .. } => if pixels.is_empty() { prepared_vec_bytes(pixels) } else { Ok(0) },
            Self::GlyphAtlasPages { pixels } | Self::IconAtlasPages { pixels } => pixels.next_close_release_byte_demand(),
            #[cfg(any(test, feature = "testkit"))]
            Self::Raster { key, pixels, .. } => if !pixels.is_empty() { Ok(0) } else if pixels.capacity() != 0 { prepared_vec_bytes(pixels) } else { Ok(if key.is_empty() { key.capacity() } else { 0 }) },
            Self::RasterPages { key, pixels } => pixels.next_close_release_byte_demand(key),
            Self::SceneRaster { key, lease } => if key.capacity() != 0 { Ok(if key.is_empty() { key.capacity() } else { 0 }) } else { lease.next_close_demand(0).map(|demand| demand.release_bytes) },
            Self::Mesh { key, .. } => Ok(if key.is_empty() { key.capacity() } else { 0 }),
            Self::MeshPreview { acknowledger, .. } => Ok(acknowledger.as_ref().map_or(0, |owner| owner.close_demand().release_bytes)),
        }
    }

    pub fn close_granted(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> PreparedClose {
        let grant = effect.grant();
        let demand = self.next_close_release_byte_demand();
        if let Some(step) = prepared_close_gate(grant, self.terminal_is_empty(), demand.clone()) { return step; }
        match self {
            #[cfg(any(test, feature = "testkit"))]
            Self::GlyphAtlas { pixels, .. } | Self::IconAtlas { pixels, .. } => return prepared_close_bytes(pixels, grant).map_err(Into::into),
            Self::GlyphAtlasPages { pixels } | Self::IconAtlasPages { pixels } => return pixels.close_original_step(grant).map_err(Into::into),
            #[cfg(any(test, feature = "testkit"))]
            Self::Raster { key, pixels, .. } => { if !pixels.is_empty() || pixels.capacity() != 0 { return prepared_close_bytes(pixels, grant).map_err(Into::into); } else { prepared_close_text(key); } }
            Self::RasterPages { key, pixels } => return pixels.close_with_key_granted(key, grant).map_err(Into::into),
            Self::SceneRaster { key, lease } => {
                if key.capacity() != 0 { prepared_close_text(key); }
                else { return prepared_close_poll(lease.close_step(grant.maximum_copy_bytes, effect)); }
            }
            Self::Mesh { key, .. } => { prepared_close_text(key); }
            Self::MeshPreview { acknowledger, .. } => {
                let Some(owner) = acknowledger.as_mut() else { return prepared_close_progress(0) };
                let Some(progress) = owner.close_step(effect)? else { return Ok(CloseStep::Pending { progress: Default::default() }) };
                *acknowledger = None;
                return Ok(CloseStep::Pending { progress });
            }
        }
        prepared_close_progress(demand.unwrap_or(0))
    }

    pub fn byte_len(&self) -> Option<usize> {
        match self {
            #[cfg(any(test, feature = "testkit"))]
            Self::GlyphAtlas { pixels, .. } | Self::IconAtlas { pixels, .. } => Some(pixels.len()),
            Self::GlyphAtlasPages { pixels } | Self::IconAtlasPages { pixels } => Some(pixels.byte_len()),
            #[cfg(any(test, feature = "testkit"))]
            Self::Raster { key, pixels, .. } => key.len().checked_add(pixels.len()),
            Self::RasterPages { key, pixels } => key.len().checked_add(pixels.byte_len()),
            Self::SceneRaster { key, .. } => key.len().checked_add(size_of::<semio_ui_raster_owner::SceneRasterLease>()),
            Self::MeshPreview { patches, .. } => patches.as_slice().len().checked_mul(size_of::<PreparedMeshPreviewPatch>()),
            Self::Mesh { key, lease, .. } => {
                let Ok(schema) = lease.schema() else { return Some(key.len()) };
                let bytes = usize::try_from(schema.vertices)
                    .ok()?
                    .checked_mul(24)?
                    .checked_add(usize::try_from(schema.indices).ok()?.checked_mul(4)?)?
                    .checked_add(usize::try_from(schema.face_ids).ok()?.checked_mul(4)?)?
                    .checked_add(usize::try_from(schema.vertex_ids).ok()?.checked_mul(4)?)?
                    .checked_add(usize::try_from(schema.edges).ok()?.checked_mul(24)?)?
                    .checked_add(usize::try_from(schema.edge_ids).ok()?.checked_mul(4)?)?
                    .checked_add(usize::try_from(schema.uvs).ok()?.checked_mul(8)?)?
                    .checked_add(usize::try_from(schema.colors).ok()?.checked_mul(16)?)?;
                key.len().checked_add(bytes)
            }
        }
    }

    pub fn scene_raster_byte_len(&self) -> usize {
        match self {
            Self::SceneRaster { lease, .. } => lease.byte_len(),
            _ => 0,
        }
    }

    /// 📪️ Releases one page, byte, or key scalar from a rejected upload owner.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> PreparedClose {
        self.close_granted(effect)
    }
}
