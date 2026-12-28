//! 🧩️ Merges an exact Block geometry catalog into retained Puzzle catalog rows.

use super::{codec::MAX_ROWS, projection::{pay, receipt, reserve}};
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dCatalogPartKind, Puzzle5dKindCatalogs};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError, ValueRefusalKind};
use std::mem::take;

fn bits(value: Option<f64>) -> Option<u64> { value.map(f64::to_bits) }

fn same_part(a: &Puzzle5dCatalogPartKind, b: &Puzzle5dCatalogPartKind) -> bool {
    a == b
        && a.presentation_2d.as_ref().map(|p| [bits(p.radius), bits(p.width), bits(p.height)])
            == b.presentation_2d.as_ref().map(|p| [bits(p.radius), bits(p.width), bits(p.height)])
        && a.presentation_3d.as_ref().map(|p| (p.orientation.map(|v| v.map(f64::to_bits)), p.scale.map(|v| v.map(f64::to_bits))))
            == b.presentation_3d.as_ref().map(|p| (p.orientation.map(|v| v.map(f64::to_bits)), p.scale.map(|v| v.map(f64::to_bits))))
        && a.block_source.as_ref().map(|view| (view.camera2d.map(f64::to_bits), view.camera3d.map(f64::to_bits)))
            == b.block_source.as_ref().map(|view| (view.camera2d.map(f64::to_bits), view.camera3d.map(f64::to_bits)))
        && a.grips.iter().zip(&b.grips).all(|(a, b)| {
            a.point.map(f64::to_bits) == b.point.map(f64::to_bits)
                && a.direction.map(f64::to_bits) == b.direction.map(f64::to_bits)
                && [bits(a.t), bits(a.angle_2d), bits(a.radius_2d), bits(a.radius)]
                    == [bits(b.t), bits(b.angle_2d), bits(b.radius_2d), bits(b.radius)]
        })
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

/// 📚️ Holds both original catalogs and withholds output until every collision and transfer has settled.
#[derive(semio_framework_value::RetireOwned)]
pub struct GeometryCatalogMerge {
    base: Puzzle5dKindCatalogs,
    incoming: Puzzle5dKindCatalogs,
    merged: Puzzle5dKindCatalogs,
    existing_part: bool,
    existing_grips: [bool; MAX_ROWS],
    new_grips: usize,
    row: usize,
    scan: usize,
    incoming_grip: usize,
    auxiliary_moved: bool,
    closed: bool,
}

impl GeometryCatalogMerge {
    /// 🎟️ Takes one projected catalog and the revision-matched base after paying their header moves.
    pub fn admit(base: &mut Option<Puzzle5dKindCatalogs>, incoming: &mut Option<Puzzle5dKindCatalogs>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let candidate = incoming.as_ref().ok_or_else(|| invalid("geometry merge requires its projected catalog"))?;
        if base.is_none() || candidate.parts.len() != 1 || candidate.grips.len() > MAX_ROWS || !candidate.fasteners.is_empty() || !candidate.ropes.is_empty() {
            return Err(invalid("geometry merge catalog is outside the projected profile"));
        }
        let copy = size_of::<Option<Self>>() + 2 * size_of::<Option<Puzzle5dKindCatalogs>>();
        if !pay(effect, copy, 1)? { return Ok((None, Default::default())); }
        let new_grips = candidate.grips.len();
        Ok((Some(Self {
            base: base.take().expect("base checked"),
            incoming: incoming.take().expect("candidate checked"),
            merged: Default::default(),
            existing_part: false, existing_grips: [false; MAX_ROWS],
            new_grips, row: 0, scan: 0, incoming_grip: 0, auxiliary_moved: false, closed: false,
        }), receipt(copy, 0)))
    }

    fn compared(&self) -> bool { self.row > self.incoming.grips.len() }
    fn changed(&self) -> bool { !self.existing_part || self.new_grips != 0 }

    /// ✅️ Reports a complete merge or a verified idempotent import.
    pub fn ready(&self) -> bool { !self.closed && self.compared() && (!self.changed() || self.auxiliary_moved) }

    /// 🛑️ Withholds partial state and keeps all owners available to controlled retirement.
    pub fn cancel(&mut self) { self.closed = true; }

    /// 💾️ The capacity the next transfer needs before it starts moving catalog rows.
    pub(super) fn next_capacity_bytes(&self) -> usize {
        use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogGripKind;
        if !self.compared() || self.ready() { return 0; }
        let parts = self.base.parts.len().saturating_add(usize::from(!self.existing_part));
        if self.merged.parts.capacity() < parts { return parts.saturating_mul(size_of::<Puzzle5dCatalogPartKind>()); }
        let grips = self.base.grips.len().saturating_add(self.new_grips);
        if self.merged.grips.capacity() < grips { return grips.saturating_mul(size_of::<Puzzle5dCatalogGripKind>()); }
        0
    }

    /// ⏭️ Compares one stored row or transfers one row into privately reserved storage.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.closed { return Err(invalid("geometry merge is closed")); }
        if self.ready() { return Ok(Default::default()); }
        if !self.compared() { return self.compare_step(effect); }

        let part_count = self.base.parts.len().checked_add(usize::from(!self.existing_part)).ok_or_else(|| invalid("geometry part count overflow"))?;
        let grip_count = self.base.grips.len().checked_add(self.new_grips).ok_or_else(|| invalid("geometry grip count overflow"))?;
        if self.merged.parts.capacity() < part_count { return reserve(&mut self.merged.parts, part_count, effect); }
        if self.merged.grips.capacity() < grip_count { return reserve(&mut self.merged.grips, grip_count, effect); }
        if self.merged.parts.len() < part_count {
            let at = self.merged.parts.len();
            let row = self.base.parts.get_mut(at).unwrap_or(&mut self.incoming.parts[0]);
            return move_row(row, &mut self.merged.parts, effect);
        }
        if let Some(row) = self.base.grips.get_mut(self.merged.grips.len()) {
            return move_row(row, &mut self.merged.grips, effect);
        }
        if let Some(row) = self.incoming.grips.get_mut(self.incoming_grip) {
            let copy = size_of::<usize>();
            if !self.existing_grips[self.incoming_grip] {
                let progress = move_row_paid(row, &mut self.merged.grips, copy, effect)?;
                if progress.copied_items != 0 { self.incoming_grip += 1; }
                return Ok(progress);
            }
            if !pay(effect, copy, 1)? { return Ok(Default::default()); }
            self.incoming_grip += 1;
            return Ok(receipt(copy, 0));
        }

        let copy = 4 * size_of::<Vec<()>>() + size_of::<bool>();
        if !pay(effect, copy, 1)? { return Ok(Default::default()); }
        self.merged.fasteners = take(&mut self.base.fasteners);
        self.merged.ropes = take(&mut self.base.ropes);
        self.auxiliary_moved = true;
        Ok(receipt(copy, 0))
    }

    fn compare_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let copy = 3 * size_of::<usize>() + 2 * size_of::<bool>();
        if !pay(effect, copy, 1)? { return Ok(Default::default()); }
        let progress = receipt(copy, 0);
        let conflict = if self.row == 0 {
            self.base.parts.get(self.scan).map(|row| {
                let candidate = &self.incoming.parts[0];
                if row.id != candidate.id { return false; }
                let occupied = std::mem::replace(&mut self.existing_part, true);
                occupied || !same_part(row, candidate)
            })
        } else {
            self.base.grips.get(self.scan).map(|row| {
                let index = self.row - 1;
                let candidate = &self.incoming.grips[index];
                if row.id != candidate.id { return false; }
                let occupied = std::mem::replace(&mut self.existing_grips[index], true);
                if !occupied { self.new_grips -= 1; }
                occupied || row != candidate
            })
        };
        match conflict {
            Some(true) => {
                self.closed = true;
                Err(invalid("geometry catalog identity conflicts with the stored catalog").with_retained_progress(progress))
            }
            Some(false) => { self.scan += 1; Ok(progress) }
            None => { self.row += 1; self.scan = 0; Ok(progress) }
        }
    }

    /// 📤️ Transfers only a complete changed catalog. An identical result returns success with an empty slot.
    pub fn take(&mut self, output: &mut Option<Puzzle5dKindCatalogs>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if self.closed || output.is_some() { return Err(invalid("geometry merge output slot is closed or occupied")); }
        if !self.ready() { return Ok((false, Default::default())); }
        let copy = size_of::<Puzzle5dKindCatalogs>() + size_of::<Option<Puzzle5dKindCatalogs>>() + size_of::<bool>();
        if !pay(effect, copy, 1)? { return Ok((false, Default::default())); }
        if self.changed() { *output = Some(take(&mut self.merged)); }
        self.closed = true;
        Ok((true, receipt(copy, 0)))
    }
}

fn move_row<T: Default>(row: &mut T, output: &mut Vec<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
    move_row_paid(row, output, 0, effect)
}

fn move_row_paid<T: Default>(row: &mut T, output: &mut Vec<T>, extra: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
    let copy = 2 * size_of::<T>() + size_of::<usize>() + extra;
    if !pay(effect, copy, 1)? { return Ok(Default::default()); }
    output.push(take(row));
    Ok(receipt(copy, 0))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
