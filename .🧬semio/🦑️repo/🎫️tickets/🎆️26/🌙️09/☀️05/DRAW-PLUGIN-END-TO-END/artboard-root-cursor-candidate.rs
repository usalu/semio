//! 🎟️ Source-bound paid root lookup for a future incremental artboard worker.
use crate::store::os_store::snapshot_read::SnapshotRead;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, snapshot::DrawingSnapshot};

/// 🔐 Borrows roots only from the same original source and snapshot revision.
pub(crate) struct ArtboardRootCursor {
    source: OriginalSourceTurnIssuerIdentity,
    lease: (usize, u16, u64),
    generation: u64,
    canonical: [u8; 32],
}

/// 🚦 Distinguishes insufficient Work from the actual end of the root list.
pub(crate) enum ArtboardRoot<'a> { Pending, End, Found(&'a DrawingLayerNode) }

/// 📐 Resolves translation-only root images and rectangles one root per turn.
pub(crate) struct SimpleExtent { cursor: ArtboardRootCursor, index: usize, extent: [f64; 2], done: bool }

impl SimpleExtent {
    /// 🌱 Retains a funded lookup cursor as the extent owner.
    pub(crate) fn new(cursor: &mut Option<ArtboardRootCursor>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<ArtboardRootCursor>>(), ..Default::default() };
        if cursor.is_none() || !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 1 { return Ok((None, Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("artboard extent admission exceeded Work")); }
        Ok((Some(Self { cursor: cursor.take().ok_or_else(|| ValueError::invariant("artboard cursor missing"))?, index: 0, extent: [0.0; 2], done: false }), progress))
    }
    /// ▶ Pays for the fixed-width semantic work and copies one node's extent.
    pub(crate) fn step(&mut self, read: &SnapshotRead<DrawingSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.done { return Ok(Default::default()); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<usize>() + std::mem::size_of::<[f64; 2]>() + std::mem::size_of::<bool>(), ..Default::default() };
        if !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 { return Ok(Default::default()); }
        let value = match self.cursor.root_with_work(read, self.index, 11, effect)? {
            ArtboardRoot::Pending => return Ok(Default::default()),
            ArtboardRoot::End => None,
            ArtboardRoot::Found(node) => {
                let transform = &semio_s_artifact_draw_drawing_model::layer_base(node).transform;
                if transform.scale_x != 1.0 || transform.scale_y != 1.0 || transform.shear != 0.0 || transform.rotation != 0.0 { return Err(ValueError::invariant("artboard simple transform unsupported")); }
                let (x, y, width, height) = match node {
                    DrawingLayerNode::Image(image) => (0.0, 0.0, image.width, image.height),
                    DrawingLayerNode::Shape(shape) => { let rect = shape.rect.as_ref().ok_or_else(|| ValueError::invariant("artboard simple shape unsupported"))?; (rect.x, rect.y, rect.width, rect.height) },
                    _ => return Err(ValueError::invariant("artboard simple layer unsupported")),
                };
                if ![x, y, width, height, transform.x, transform.y].iter().all(|value| value.is_finite()) || width < 0.0 || height < 0.0 { return Err(ValueError::invariant("artboard simple rectangle invalid")); }
                Some((x, y, width, height, transform.x, transform.y))
            }
        };
        if let Some((x, y, width, height, tx, ty)) = value {
            self.extent[0] = self.extent[0].max(x + width + tx); self.extent[1] = self.extent[1].max(y + height + ty); self.index += 1;
        } else { self.done = true; }
        Ok(progress)
    }
    /// 📏 Returns the completed extent using the existing default-size convention.
    pub(crate) fn dimensions(&self) -> Option<[f64; 2]> { self.done.then_some(if self.extent[0] <= 0.0 || self.extent[1] <= 0.0 { [1024.0, 1024.0] } else { self.extent }) }
}

impl ArtboardRootCursor {
    /// 🌱 Binds a cursor to the exact snapshot and pays its retained metadata.
    pub(crate) fn new(read: &SnapshotRead<DrawingSnapshot>, generation: u64, canonical: [u8; 32], effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() };
        if !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 1 { return Ok((None, Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("artboard cursor admission exceeded Work")); }
        let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("artboard source turn missing"))?.issuer();
        let lease = read.lease_identity().ok_or_else(|| ValueError::invariant("artboard snapshot lease missing"))?;
        if !read.commit_authority_matches(generation, canonical) { return Err(ValueError::invariant("artboard snapshot revision mismatch")); }
        Ok((Some(Self { source, lease, generation, canonical }), progress))
    }

    /// 📖 Pays for one root lookup and lends it only for the current source turn.
    pub(crate) fn root<'a>(&self, read: &'a SnapshotRead<DrawingSnapshot>, index: usize, effect: &'a mut RetainedAllocationEffect<'_>) -> Result<ArtboardRoot<'a>, ValueError> {
        self.root_with_work(read, index, 0, effect)
    }

    fn root_with_work<'a>(&self, read: &'a SnapshotRead<DrawingSnapshot>, index: usize, semantic: u64, effect: &'a mut RetainedAllocationEffect<'_>) -> Result<ArtboardRoot<'a>, ValueError> {
        if effect.grant().maximum_items == 0 || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 1 { return Ok(ArtboardRoot::Pending); }
        if !effect.performed(1)? { return Err(ValueError::invariant("artboard root admission exceeded Work")); }
        if effect.work_source_turn().is_none_or(|turn| turn.issuer() != self.source) || read.lease_identity() != Some(self.lease) || !read.commit_authority_matches(self.generation, self.canonical) { return Err(ValueError::invariant("artboard root source changed")); }
        if index >= read.get().layers.len() { return Ok(ArtboardRoot::End); }
        let rows = &read.get().layers;
        let depth = rows.next_get_depth_demand(index).map_err(ValueError::from)?;
        let quote = rows.get_source_work_demand(index).map_err(ValueError::from)?;
        let total = quote.checked_add(semantic).ok_or_else(|| ValueError::invariant("artboard Work overflow"))?;
        if effect.grant().maximum_depth < depth || effect.remaining_work_units()? < total { return Ok(ArtboardRoot::Pending); }
        let turn = rows.get_source_step(index, quote);
        let actual = u64::try_from(turn.work).map_err(|_| ValueError::invariant("artboard root Work overflow"))?;
        if !effect.performed(actual.checked_add(semantic).ok_or_else(|| ValueError::invariant("artboard Work overflow"))?)? { return Err(ValueError::invariant("artboard root exceeded Work")); }
        Ok(ArtboardRoot::Found(turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("artboard funded root lookup refused"))?))
    }
}
