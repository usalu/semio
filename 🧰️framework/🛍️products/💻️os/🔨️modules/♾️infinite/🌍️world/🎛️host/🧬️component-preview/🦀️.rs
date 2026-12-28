//! 🧬️ Incremental native component-preview source-vertex binding.

use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use ui_scene::math::{Mesh3dFault, Mesh3dField, Mesh3dLease};

const PAGE_ITEMS: usize = 64;

/// 📍️ One selected packed render vertex and its unmodified local-space source position.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldComponentPreviewVertex {
    pub vertex: u32,
    pub source_vertex: u32,
    pub position: [f32; 3],
}

struct Page {
    items: [WorldComponentPreviewVertex; PAGE_ITEMS],
    len: usize,
    next: Option<Box<Page>>,
}

/// 🧬️ Retains source bindings in fixed pages while scanning the original mesh backwards.
pub struct WorldComponentPreviewSelection {
    lease: Mesh3dLease,
    revision: u64,
    remaining: u32,
    total: u32,
    pages: Option<Box<Page>>,
    closing: bool,
}

/// 🧾️ Reports whether one bounded selection-preparation turn completed the scan.
pub struct WorldComponentPreviewSelectionStep {
    pub complete: bool,
    pub progress: RetainedCloneProgress,
}

impl WorldComponentPreviewSelection {
    /// 📥️ Starts preparation for the caller's immutable selection revision.
    pub fn new(lease: Mesh3dLease, selection_revision: u64) -> Result<Self, Mesh3dFault> {
        let schema = lease.schema()?;
        if schema.vertex_ids != schema.vertices { return Err(Mesh3dFault::Schema); }
        Ok(Self { lease, revision: selection_revision, remaining: schema.vertices, total: schema.vertices, pages: None, closing: false })
    }

    /// 🪜️ Scans at most one original render vertex and retains it when selected.
    pub fn step(&mut self, vertex_ids: &[u32], selection_revision: u64, grant: RetainedCloneGrant) -> Result<WorldComponentPreviewSelectionStep, Mesh3dFault> {
        if self.closing || self.revision != selection_revision { return Err(Mesh3dFault::Stale); }
        if self.remaining == 0 { return Ok(WorldComponentPreviewSelectionStep { complete: true, progress: RetainedCloneProgress::default() }); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }); }
        let index = self.remaining - 1;
        let source_vertex = self.lease.u32(Mesh3dField::VertexIds, index)?;
        if vertex_ids.binary_search(&source_vertex).is_ok() {
            let bytes = std::mem::size_of::<WorldComponentPreviewVertex>();
            if grant.maximum_copy_bytes < bytes { return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }); }
            if self.pages.as_ref().is_none_or(|page| page.len == PAGE_ITEMS) {
                let size = std::mem::size_of::<Page>();
                if grant.maximum_capacity_bytes < size { return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }); }
                self.pages = Some(Box::new(Page { items: [WorldComponentPreviewVertex::default(); PAGE_ITEMS], len: 0, next: self.pages.take() }));
                return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size, ..Default::default() } });
            }
            let position = self.lease.vec3(Mesh3dField::Positions, index)?;
            let page = self.pages.as_mut().unwrap();
            page.items[page.len] = WorldComponentPreviewVertex { vertex: index, source_vertex, position };
            page.len += 1;
            self.remaining -= 1;
            return Ok(WorldComponentPreviewSelectionStep { complete: self.remaining == 0, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
        }
        self.remaining -= 1;
        Ok(WorldComponentPreviewSelectionStep { complete: self.remaining == 0, progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } })
    }

    /// ✅️ Whether the entire original vertex stream has been scanned.
    pub fn ready(&self) -> bool { !self.closing && self.remaining == 0 }

    /// 📊️ Returns the scanned and total original render vertex counts.
    pub fn progress(&self) -> (u32, u32) { (self.total - self.remaining, self.total) }

    /// 📋️ Iterates selected render slots in ascending order after preparation completes.
    pub fn selected(&self) -> Option<WorldComponentPreviewVertices<'_>> {
        if self.closing || self.remaining != 0 { return None; }
        Some(WorldComponentPreviewVertices { page: self.pages.as_deref(), index: self.pages.as_ref().map_or(0, |page| page.len) })
    }

    /// ♻️ Releases at most one fixed page under the caller's release budget.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> WorldComponentPreviewSelectionStep {
        self.closing = true;
        if self.pages.is_none() { return WorldComponentPreviewSelectionStep { complete: true, progress: RetainedCloneProgress::default() }; }
        let size = std::mem::size_of::<Page>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < size { return WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }; }
        let mut page = self.pages.take().unwrap();
        self.pages = page.next.take();
        drop(page);
        WorldComponentPreviewSelectionStep { complete: self.pages.is_none(), progress: RetainedCloneProgress { copied_items: 1, released_bytes: size, ..Default::default() } }
    }
}

/// 📃️ Streams retained selected render slots without copying their pages.
pub struct WorldComponentPreviewVertices<'a> { page: Option<&'a Page>, index: usize }
impl Iterator for WorldComponentPreviewVertices<'_> {
    type Item = WorldComponentPreviewVertex;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let page = self.page?;
            if self.index > 0 { self.index -= 1; return Some(page.items[self.index]); }
            self.page = page.next.as_deref();
            self.index = self.page.map_or(0, |next| next.len);
        }
    }
}

/// 🔺️ An original triangle incident to at least one selected source vertex.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldComponentPreviewFace { pub triangle: u32, pub vertices: [u32; 3] }

struct FacePage { items: [WorldComponentPreviewFace; PAGE_ITEMS], len: usize, next: Option<Box<FacePage>> }

/// 🕸️ Incrementally gathers selected-incident triangles from the original mesh.
pub struct WorldComponentPreviewTouchedFaces {
    lease: Mesh3dLease,
    revision: u64,
    remaining: u32,
    total: u32,
    pages: Option<Box<FacePage>>,
    closing: bool,
}

impl WorldComponentPreviewTouchedFaces {
    /// 📥️ Starts an incident-triangle scan for an immutable selection revision.
    pub fn new(lease: Mesh3dLease, selection_revision: u64) -> Result<Self, Mesh3dFault> {
        let schema = lease.schema()?;
        if schema.vertex_ids != schema.vertices || schema.indices % 3 != 0 { return Err(Mesh3dFault::Schema); }
        let total = schema.indices / 3;
        Ok(Self { lease, revision: selection_revision, remaining: total, total, pages: None, closing: false })
    }

    /// 🪜️ Scans at most one triangle and retains selected-incident topology.
    pub fn step(&mut self, vertex_ids: &[u32], selection_revision: u64, grant: RetainedCloneGrant) -> Result<WorldComponentPreviewSelectionStep, Mesh3dFault> {
        if self.closing || self.revision != selection_revision { return Err(Mesh3dFault::Stale); }
        if self.remaining == 0 { return Ok(WorldComponentPreviewSelectionStep { complete: true, progress: RetainedCloneProgress::default() }); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }); }
        let triangle = self.remaining - 1;
        let vertices = [self.lease.u32(Mesh3dField::Indices, triangle * 3)?, self.lease.u32(Mesh3dField::Indices, triangle * 3 + 1)?, self.lease.u32(Mesh3dField::Indices, triangle * 3 + 2)?];
        let mut touched = false;
        for vertex in vertices {
            if vertex_ids.binary_search(&self.lease.u32(Mesh3dField::VertexIds, vertex)?).is_ok() { touched = true; break; }
        }
        if touched {
            let bytes = std::mem::size_of::<WorldComponentPreviewFace>();
            if grant.maximum_copy_bytes < bytes { return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }); }
            if self.pages.as_ref().is_none_or(|page| page.len == PAGE_ITEMS) {
                let size = std::mem::size_of::<FacePage>();
                if grant.maximum_capacity_bytes < size { return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }); }
                self.pages = Some(Box::new(FacePage { items: [WorldComponentPreviewFace::default(); PAGE_ITEMS], len: 0, next: self.pages.take() }));
                return Ok(WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size, ..Default::default() } });
            }
            let page = self.pages.as_mut().unwrap();
            page.items[page.len] = WorldComponentPreviewFace { triangle, vertices };
            page.len += 1;
            self.remaining -= 1;
            return Ok(WorldComponentPreviewSelectionStep { complete: self.remaining == 0, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
        }
        self.remaining -= 1;
        Ok(WorldComponentPreviewSelectionStep { complete: self.remaining == 0, progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } })
    }

    /// ✅️ Whether the selected-incident triangle scan completed.
    pub fn ready(&self) -> bool { !self.closing && self.remaining == 0 }

    /// 📊️ Returns the scanned and total triangle counts.
    pub fn progress(&self) -> (u32, u32) { (self.total - self.remaining, self.total) }

    /// 📋️ Streams retained triangles in original index-buffer order.
    pub fn faces(&self) -> Option<WorldComponentPreviewFaces<'_>> {
        if !self.ready() { return None; }
        Some(WorldComponentPreviewFaces { page: self.pages.as_deref(), index: self.pages.as_ref().map_or(0, |page| page.len) })
    }

    /// ♻️ Releases at most one fixed triangle page.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> WorldComponentPreviewSelectionStep {
        self.closing = true;
        if self.pages.is_none() { return WorldComponentPreviewSelectionStep { complete: true, progress: RetainedCloneProgress::default() }; }
        let size = std::mem::size_of::<FacePage>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < size { return WorldComponentPreviewSelectionStep { complete: false, progress: RetainedCloneProgress::default() }; }
        let mut page = self.pages.take().unwrap();
        self.pages = page.next.take();
        drop(page);
        WorldComponentPreviewSelectionStep { complete: self.pages.is_none(), progress: RetainedCloneProgress { copied_items: 1, released_bytes: size, ..Default::default() } }
    }
}

/// 📃️ Streams selected-incident triangles without copying their pages.
pub struct WorldComponentPreviewFaces<'a> { page: Option<&'a FacePage>, index: usize }
impl Iterator for WorldComponentPreviewFaces<'_> {
    type Item = WorldComponentPreviewFace;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let page = self.page?;
            if self.index > 0 { self.index -= 1; return Some(page.items[self.index]); }
            self.page = page.next.as_deref();
            self.index = self.page.map_or(0, |next| next.len);
        }
    }
}

#[path = "📐️normal-patches/🦀️.rs"]
mod normal_patches;
pub use normal_patches::*;
