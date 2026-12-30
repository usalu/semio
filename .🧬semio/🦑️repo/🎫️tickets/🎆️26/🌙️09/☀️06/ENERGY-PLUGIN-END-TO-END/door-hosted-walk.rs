//! 🔁️ Bounded window-then-door traversal for mixed-opening proof banks.
use super::*;

/// 🪪️ A selected row retains its native family, rank, bay and optional payload rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OpeningIndex {
    pub door: bool,
    pub rank: usize,
    pub bay: usize,
    pub selected: Option<usize>,
}

/// 🚶️ One fixed-size cursor visits hosted rows and optionally resolves one payload identity per turn.
pub(super) struct HostedWalk {
    door: bool,
    rank: usize,
    bay: usize,
    scan: usize,
    id: u32,
    selected: Option<usize>,
    resolve: bool,
    phase: u8,
}
impl HostedWalk {
    /// 🌱️ Starts at the first original window.
    pub fn new(resolve: bool) -> Self { Self { door: false, rank: 0, bay: 0, scan: 0, id: 0, selected: None, resolve, phase: 0 } }
    /// ↪️ Starts immediately after an already admitted opening.
    pub fn after(row: OpeningIndex, resolve: bool) -> Result<Self, ValueError> {
        Ok(Self { door: row.door, rank: row.rank.checked_add(1).ok_or_else(invalid)?, bay: row.bay.checked_add(1).ok_or_else(invalid)?, scan: 0, id: 0, selected: None, resolve, phase: 0 })
    }
    /// 🚦️ Reports a row waiting for its paid transfer.
    pub fn ready(&self) -> bool { self.phase == 2 }
    /// 🏁️ Reports that both original families were exhausted.
    pub fn done(&self) -> bool { self.phase == 3 }
    /// 📏️ Prices one row observation, one payload identity observation or one scalar transition.
    pub fn quote<I: CompoundGeometryInput>(&self, input: RetainedCloneRef<'_, I>, original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> Result<Quote, ValueError> {
        if self.phase >= 2 { return Err(invalid()); }
        let source = if self.phase == 0 { row_work(original.get(), self.door, self.rank)? } else if self.scan < input.get().aperture_count() { input.get().aperture_work(self.scan)?.checked_mul(2).ok_or_else(invalid)? } else { 1 };
        Ok((scalar(2 * size_of::<Self>() + 2 * size_of::<OpeningIndex>() + 1), source.checked_add(8).ok_or_else(invalid)?))
    }
    /// 🪡️ Inspects one row or one typed payload identity after the owner funds `quote`.
    pub fn step<I: CompoundGeometryInput>(&mut self, input: &I, original: &EnergyModelSnapshot) -> Result<(), ValueError> {
        match self.phase {
            0 => {
                if self.rank == rows_len(original, self.door) {
                    if self.door { self.phase = 3; } else { self.door = true; self.rank = 0; }
                } else {
                    let current = row(original, self.door, self.rank)?;
                    if current.host != input.host_id() { self.rank = self.rank.checked_add(1).ok_or_else(invalid)?; }
                    else { self.id = current.id; self.scan = 0; self.selected = None; self.phase = if self.resolve { 1 } else { 2 }; }
                }
            }
            1 => {
                if self.scan == input.aperture_count() { self.phase = 2; }
                else if input.aperture_is_door(self.scan) == self.door && input.aperture_id(self.scan) == self.id { self.selected = Some(self.scan); self.phase = 2; }
                else { self.scan = self.scan.checked_add(1).ok_or_else(invalid)?; }
            }
            _ => return Err(invalid()),
        }
        Ok(())
    }
    /// 📏️ Prices one ready-row transfer.
    pub fn take_quote(&self) -> Result<Quote, ValueError> {
        if !self.ready() { return Err(invalid()); }
        Ok((scalar(2 * size_of::<Self>() + 2 * size_of::<OpeningIndex>() + 1), 1))
    }
    /// 📦️ Transfers the current row only after the fixed-state move is paid.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(OpeningIndex, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = self.take_quote()?;
        if effect.remaining_work_units()? < work || !retained_mutation_demand_fits(demand, effect.grant()) { return Ok(None); }
        let next_rank = self.rank.checked_add(1).ok_or_else(invalid)?;
        let next_bay = self.bay.checked_add(1).ok_or_else(invalid)?;
        if !effect.performed(1)? { return Err(invalid()); }
        let index = OpeningIndex { door: self.door, rank: self.rank, bay: self.bay, selected: self.selected };
        self.rank = next_rank; self.bay = next_bay; self.phase = 0;
        Ok(Some((index, receipt(demand))))
    }
}
