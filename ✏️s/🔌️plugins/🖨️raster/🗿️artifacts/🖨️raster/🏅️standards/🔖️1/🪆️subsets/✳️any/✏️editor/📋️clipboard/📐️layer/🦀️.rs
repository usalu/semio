//! 📐️ Finds one original layer and composes its ancestor transforms in bounded turns.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pixels::compositing::multiply;
use semio_framework_value::{RetainedCloneProgress, ValueError};
use semio_s_artifact_raster_raster_host_retirement_bounds::bounds_census::{RasterLayerAddress, RasterLayerLocator};
use semio_s_artifact_raster_raster_model::{RasterLayerNode, snapshot::RasterSnapshot};

/// 🧭️ Holds only fixed-size traversal state and borrows the same original document each turn.
pub struct ClipboardLayerLookup {
    locator: RasterLayerLocator,
    original: usize,
    target: (usize, usize),
    depth: usize,
    affine: [f64; 6],
    locked: bool,
    visible: bool,
}

impl ClipboardLayerLookup {
    pub fn new(snapshot: &RasterSnapshot, target: &str) -> Self {
        Self {
            locator: RasterLayerLocator::new(),
            original: snapshot as *const RasterSnapshot as usize,
            target: (target.as_ptr() as usize, target.len()),
            depth: 0,
            affine: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            locked: false,
            visible: true,
        }
    }

    pub fn advance(&mut self, snapshot: &RasterSnapshot, target: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.original != snapshot as *const RasterSnapshot as usize || self.target != (target.as_ptr() as usize, target.len()) {
            return Err(ValueError::invariant("clipboard layer lookup changed its original source").into());
        }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if !self.locator.terminal {
            if !self.locator.step(snapshot, target, cx).map_err(ValueError::invariant)? { return Ok(false); }
            if self.locator.found.is_none() { return Err(ValueError::invariant("clipboard layer is absent").into()); }
            return Ok(false);
        }
        let address = self.locator.found.ok_or_else(|| ValueError::invariant("clipboard layer is absent"))?;
        if self.depth == address.length { return Ok(true); }
        let grant = cx.retained_grant();
        let bytes = std::mem::size_of::<[f64; 6]>() + std::mem::size_of::<usize>() + 2 * std::mem::size_of::<bool>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || cx.fuel_remaining() == 0 { return Ok(false); }
        let prefix = RasterLayerAddress { length: self.depth + 1, indices: address.indices };
        let node = RasterLayerLocator::node_at(snapshot, prefix).ok_or_else(|| ValueError::invariant("clipboard layer path changed"))?;
        let (transform, locked, visible) = match node {
            RasterLayerNode::Pixel { transform, locked, visible, .. }
            | RasterLayerNode::Group { transform, locked, visible, .. }
            | RasterLayerNode::Adjustment { transform, locked, visible, .. } => (transform.as_affine(), *locked, *visible),
        };
        let affine = multiply(self.affine, transform);
        if affine.iter().any(|value| !value.is_finite()) { return Err(ValueError::invariant("clipboard layer transform is invalid").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.affine = affine;
        self.locked |= locked;
        self.visible &= visible;
        self.depth += 1;
        Ok(self.depth == address.length)
    }

    pub fn result<'a>(&self, snapshot: &'a RasterSnapshot) -> Result<Option<(&'a RasterLayerNode, [f64; 6], bool, bool)>, ValueError> {
        if self.original != snapshot as *const RasterSnapshot as usize { return Err(ValueError::invariant("clipboard layer snapshot changed")); }
        let Some(address) = self.locator.found else { return Ok(None); };
        if self.depth != address.length { return Ok(None); }
        let node = RasterLayerLocator::node_at(snapshot, address).ok_or_else(|| ValueError::invariant("clipboard layer path changed"))?;
        Ok(Some((node, self.affine, self.locked, self.visible)))
    }
}
