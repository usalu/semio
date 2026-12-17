//! 🌊️ Ticket-stage scoped-source flood experiment; no product integration.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits, retirement::{RetireOwned, arc_custody::ArcLease}};
use semio_framework_value_control_contract::allocation::backing::allocate_exact_vector;
use std::{mem::size_of, sync::Arc};

pub trait FrameReader: RetireOwned + Sync {
    fn dimensions(&self) -> [u32; 2];
    fn pixels(&self) -> &[u8];
}

#[derive(semio_framework_value::RetireOwned)]
pub struct BorrowedFlood<S: FrameReader> {
    source: ArcLease<S>,
    width: usize,
    count: usize,
    seed: usize,
    target: [u8; 4],
    tolerance: u8,
    mask: Vec<u8>,
    seen: Vec<u8>,
    queue: Vec<u32>,
    head: usize,
    bound_start: usize,
    bound_end: usize,
    phase: u8,
    work: usize,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

impl<S: FrameReader> BorrowedFlood<S> {
    pub fn admit(source: &Arc<S>, width: u32, height: u32, seed: [u32; 2], tolerance: u8, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 { return Ok(None); }
        let count = (width as usize).checked_mul(height as usize).filter(|count| *count > 0 && *count <= 16_777_216).ok_or_else(|| invalid("invalid flood extent"))?;
        if seed[0] >= width || seed[1] >= height || source.dimensions() != [width, height] || source.pixels().len() != count * 4 { return Err(invalid("invalid flood source")); }
        let index = seed[1] as usize * width as usize + seed[0] as usize;
        let target = source.pixels()[index * 4..index * 4 + 4].try_into().map_err(|_| invalid("invalid flood seed"))?;
        if !effect.performed(1)? { return Ok(None); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(Some((Self { source: ArcLease::new(source.clone()), width: width as usize, count, seed: index, target, tolerance, mask: Vec::new(), seen: Vec::new(), queue: Vec::new(), head: 0, bound_start: count, bound_end: 0, phase: 0, work: 0 }, progress)))
    }

    pub fn last_work_units(&self) -> usize { self.work }
    pub fn result(&self) -> Result<&[u8], ValueError> { if self.phase == 5 { Ok(&self.mask) } else { Err(invalid("flood incomplete")) } }
    pub fn result_bounds(&self) -> Result<Option<std::ops::Range<usize>>, ValueError> { self.result()?; Ok((self.bound_end > self.bound_start).then_some(self.bound_start..self.bound_end)) }

    pub fn advance(&mut self, source: &Arc<S>, selection: Option<&[u8]>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.work = 0;
        if !self.source.0.as_ref().is_some_and(|held| Arc::ptr_eq(held, source)) || source.dimensions() != [self.width as u32, (self.count / self.width) as u32] || source.pixels().len() != self.count * 4 { return Err(invalid("flood source authority changed")); }
        if selection.is_some_and(|value| value.len() != self.count) { return Err(invalid("flood selection extent changed")); }
        if self.phase == 5 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let grant = effect.grant();
        if self.phase < 3 {
            let bytes = if self.phase == 2 { self.count * size_of::<u32>() } else { self.count };
            let demand = RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), capacity_bytes: bytes, depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if effect.actual().is_some() { return Err(ValueError::invariant("flood allocation marker occupied")); }
            *effect.actual() = Some(0);
            if self.phase == 2 { self.queue = allocate_exact_vector::<u32>(self.count)?; }
            else if self.phase == 1 { self.seen = allocate_exact_vector::<u8>(self.count)?; }
            else { self.mask = allocate_exact_vector::<u8>(self.count)?; }
            *effect.actual() = Some(bytes);
            self.phase += 1;
            self.work = 1;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: bytes, ..Default::default() }));
        }
        if self.phase == 3 {
            let available = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
            let count = (self.count - self.mask.len()).min(available).min(grant.maximum_copy_bytes / 2);
            if count == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || !effect.performed(count as u64)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.mask.resize(self.mask.len() + count, 0);
            self.seen.resize(self.seen.len() + count, 0);
            self.work = count;
            if self.mask.len() == self.count { self.phase = 4; }
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: count * 2, ..Default::default() }));
        }
        if self.queue.is_empty() {
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < 5 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.queue.push(self.seed as u32); self.seen[self.seed] = 1; self.work = 1;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 5, ..Default::default() }));
        }
        let demand = RetirementDemand { copy_bytes: 21 + 3 * size_of::<usize>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let available = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
        let limit = ((grant.maximum_copy_bytes - 3 * size_of::<usize>()) / 21).min(1024).min(available);
        let mut copied = size_of::<usize>();
        let (mut bound_start, mut bound_end) = (self.bound_start, self.bound_end);
        for _ in 0..limit {
            if self.head == self.queue.len() { break; }
            let index = self.queue[self.head] as usize; self.head += 1; self.work += 1;
            let coverage = selection.map_or(255, |mask| mask[index]);
            let matches = source.pixels()[index * 4..index * 4 + 4].iter().zip(self.target).all(|(a, b)| a.abs_diff(b) <= self.tolerance);
            if coverage != 0 && matches {
                self.mask[index] = coverage; copied += 1;
                bound_start = bound_start.min(index); bound_end = bound_end.max(index + 1);
                let x = index % self.width;
                for (next, inside) in [(index.wrapping_sub(1), x > 0), (index + 1, x + 1 < self.width), (index.wrapping_sub(self.width), index >= self.width), (index + self.width, index + self.width < self.count)] {
                    if inside && self.seen[next] == 0 { self.seen[next] = 1; self.queue.push(next as u32); copied += 5; }
                }
            }
        }
        if self.work == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(self.work as u64)? { return Err(ValueError::invariant("flood batch exceeded its original work")); }
        if (bound_start, bound_end) != (self.bound_start, self.bound_end) {
            self.bound_start = bound_start; self.bound_end = bound_end; copied += 2 * size_of::<usize>();
        }
        if self.head == self.queue.len() { self.phase = 5; }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };
        Ok(if self.phase == 5 { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }
}
