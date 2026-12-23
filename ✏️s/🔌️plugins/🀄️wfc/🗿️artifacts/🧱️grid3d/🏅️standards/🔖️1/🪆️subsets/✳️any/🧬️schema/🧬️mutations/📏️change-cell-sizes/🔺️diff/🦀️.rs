//! 🔺️ Sparse diff builder for `ChangeCellSizes` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{Grid3dAxisPatch, Grid3dAxisSize, Grid3dDiff};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::ChangeCellSizes, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let extent = payload.axis.extent(base) as usize;
    if payload.sizes.len() != extent {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Axis {0} needs exactly {extent} cell sizes, got {1}. / Die Achse {0} braucht genau {extent} Zellgrößen, erhalten {1}.", payload.axis.label(), payload.sizes.len()), [payload.axis.label().to_string()]);
    }
    if payload.sizes.iter().any(|size| !size.is_finite() || *size <= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Axis {0} cell sizes must all be finite and positive. / Die Zellgrößen der Achse {0} müssen alle endlich und positiv sein.", payload.axis.label()), [payload.axis.label().to_string()]);
    }
    if payload.axis.sizes(base) == &payload.sizes {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Axis {0} already carries these cell sizes. / Die Achse {0} hat diese Zellgrößen bereits.", payload.axis.label()));
    }
    let current = payload.axis.sizes(base);
    let sizes = payload.sizes.iter().enumerate().filter(|(index, size)| current.get(*index) != Some(*size)).map(|(index, size)| Grid3dAxisSize { index: index as u32, size: *size }).collect();
    let patch = Some(Grid3dAxisPatch { length: None, sizes });
    protocol::MutationOutcome::new(match payload.axis {
        Grid3dAxis::X => Grid3dDiff { cell_sizes_x: patch, ..Default::default() },
        Grid3dAxis::Y => Grid3dDiff { cell_sizes_y: patch, ..Default::default() },
        Grid3dAxis::Z => Grid3dDiff { cell_sizes_z: patch, ..Default::default() },
    })
}
