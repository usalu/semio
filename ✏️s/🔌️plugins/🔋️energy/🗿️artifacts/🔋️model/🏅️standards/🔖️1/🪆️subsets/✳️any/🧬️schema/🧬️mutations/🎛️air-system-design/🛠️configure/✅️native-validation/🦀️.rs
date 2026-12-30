//! ✅️ Bounded native validation of a complete authored central-air design.
use crate::{model::{AirSystemDesign, SetpointManagerKind}, snapshot::state::EnergyModelView};
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, retained_clone_grant_admits}};

/// 🧮️ Keeps only scalar cursors while resolving references and checking each terminal.
#[derive(Default)]
pub struct AirDesignValidation {
    phase: u8, cursor: usize, lane: u8, terminal: usize, loop_rank: usize, loop_terminal_count: usize,
    multiplier: u32, total: f64, design_flow: f64, manager_schedule: Option<u32>,
    outdoor_count: u8, economizer_enabled: bool,
}

/// ⚖️ Compares complete designs without scanning their terminal vectors in one turn.
#[derive(Default)]
pub struct AirDesignEquality { phase: u8, index: usize, result: Option<bool> }
impl AirDesignEquality {
    /// 📏️ Quotes the fixed source fields and at most one terminal comparison.
    pub fn demand(&self) -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + 2 * std::mem::size_of::<crate::model::AirTerminalDesign>(), depth: 1, ..Default::default() } }
    /// ✅️ The completed equality finding, once both terminal vectors have been traversed.
    pub fn result(&self) -> Option<bool> { self.result }
    /// 🧵️ Performs one fixed comparison or one terminal comparison within the caller's grant.
    pub fn step(&mut self, left: &AirSystemDesign, right: &AirSystemDesign, grant: RetainedCloneGrant, maximum_work_units: u64) -> RetainedCloneProgress {
        let demand = self.demand();
        if self.result.is_some() || maximum_work_units < 32 || !retained_clone_grant_admits(grant, demand) { return RetainedCloneProgress::default(); }
        if self.phase == 0 {
            let equal = left.same_fixed_bits(right) && left.terminals.len() == right.terminals.len();
            if !equal { self.result = Some(false); } else { self.phase = 1; }
        } else if self.index == left.terminals.len() { self.result = Some(true); }
        else if !left.terminals[self.index].same_bits(&right.terminals[self.index]) { self.result = Some(false); }
        else { self.index += 1; }
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
    }
}

impl AirDesignValidation {
    /// 📏️ Quotes the next single original row observation before it is read.
    pub fn demand(&self, view: &EnergyModelView<'_>) -> Result<RetirementDemand, ValueError> {
        let mut demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<EnergyModelView<'_>>(), depth: 1, ..Default::default() };
        let row = match self.phase {
            1 if self.cursor < view.air_loops.len() => Some(view.air_loops.rank_observation_demand(self.cursor)?),
            2 if self.cursor < view.setpoint_managers.len() => Some(view.setpoint_managers.rank_observation_demand(self.cursor)?),
            3 | 4 => match self.lane {
                0 if self.cursor < view.schedules.constants.len() => Some(view.schedules.constants.rank_observation_demand(self.cursor)?),
                1 if self.cursor < view.schedules.daily.len() => Some(view.schedules.daily.rank_observation_demand(self.cursor)?),
                2 if self.cursor < view.schedules.weekly.len() => Some(view.schedules.weekly.rank_observation_demand(self.cursor)?),
                3 if self.cursor < view.schedules.annual.len() => Some(view.schedules.annual.rank_observation_demand(self.cursor)?),
                4 if self.cursor < view.schedules.time_series.len() => Some(view.schedules.time_series.rank_observation_demand(self.cursor)?),
                _ => None,
            },
            5 if self.cursor < view.zones.len() => Some(view.zones.rank_observation_demand(self.cursor)?),
            6 => Some(view.air_loops.rank_observation_demand(self.loop_rank)?),
            8 if self.cursor < view.outdoor_air_systems.len() => Some(view.outdoor_air_systems.rank_observation_demand(self.cursor)?),
            _ => None,
        };
        if let Some(row) = row {
            demand.copy_bytes = demand.copy_bytes.checked_add(row.copy_bytes).ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, "Air design validation quote overflow"))?;
            demand.depth = demand.depth.max(row.depth);
        }
        Ok(demand)
    }

    /// ⛽️ Bounds the actual original page traversal and fixed component checks for the next turn.
    pub fn work_demand(&self, view: &EnergyModelView<'_>) -> Result<u64, ValueError> {
        let row = match self.phase {
            1 if self.cursor < view.air_loops.len() => view.air_loops.rank_observation_work_demand(self.cursor)?,
            2 if self.cursor < view.setpoint_managers.len() => view.setpoint_managers.rank_observation_work_demand(self.cursor)?,
            3 | 4 => match self.lane {
                0 if self.cursor < view.schedules.constants.len() => view.schedules.constants.rank_observation_work_demand(self.cursor)?,
                1 if self.cursor < view.schedules.daily.len() => view.schedules.daily.rank_observation_work_demand(self.cursor)?,
                2 if self.cursor < view.schedules.weekly.len() => view.schedules.weekly.rank_observation_work_demand(self.cursor)?,
                3 if self.cursor < view.schedules.annual.len() => view.schedules.annual.rank_observation_work_demand(self.cursor)?,
                4 if self.cursor < view.schedules.time_series.len() => view.schedules.time_series.rank_observation_work_demand(self.cursor)?,
                _ => 0,
            },
            5 if self.cursor < view.zones.len() => view.zones.rank_observation_work_demand(self.cursor)?,
            6 => view.air_loops.rank_observation_work_demand(self.loop_rank)?,
            8 if self.cursor < view.outdoor_air_systems.len() => view.outdoor_air_systems.rank_observation_work_demand(self.cursor)?,
            _ => 0,
        };
        row.checked_add(64).ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, "Air design validation work overflow"))
    }

    /// 🧵️ Checks at most one original row, one terminal member, or one fixed component per turn.
    pub fn step(&mut self, design: &AirSystemDesign, view: &EnergyModelView<'_>, grant: RetainedCloneGrant, maximum_work_units: u64) -> Result<(bool, RetainedCloneProgress), &'static str> {
        let demand = self.demand(view).map_err(|_| "air-design-work")?;
        if self.work_demand(view).map_err(|_| "air-design-work")? > maximum_work_units || !retained_clone_grant_admits(grant, demand) { return Ok((false, RetainedCloneProgress::default())); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.phase {
            0 => { design.validate_components()?; self.phase = 1; }
            1 => {
                let row = view.air_loops.get(self.cursor).ok_or("air-design-loop")?;
                if row.id == design.air_loop_id { self.loop_rank = self.cursor; self.loop_terminal_count = row.terminal_zone_ids.get().len(); self.design_flow = row.design_supply_air_flow_m3_s; self.cursor = 0; self.phase = 2; } else { self.cursor += 1; }
            }
            2 => {
                let row = view.setpoint_managers.get(self.cursor).ok_or("air-design-setpoint-manager")?;
                if row.id == design.setpoint_manager_id {
                    match *row.kind.get() {
                        SetpointManagerKind::Scheduled => self.manager_schedule = Some(row.schedule_id.get().ok_or("air-design-setpoint-manager")?.0),
                        SetpointManagerKind::OutdoorAirReset { low_outdoor_c, high_outdoor_c, low_setpoint_c, high_setpoint_c } if !low_outdoor_c.is_finite() || !high_outdoor_c.is_finite() || low_outdoor_c >= high_outdoor_c || !low_setpoint_c.is_finite() || !high_setpoint_c.is_finite() => return Err("air-design-setpoint-manager"),
                        _ => {}
                    }
                    self.cursor = 0; self.phase = 3;
                } else { self.cursor += 1; }
            }
            3 | 4 => {
                let target = if self.phase == 3 { design.availability_schedule_id.0 } else { self.manager_schedule.ok_or("air-design-setpoint-manager")? };
                let candidate = match self.lane {
                    0 => view.schedules.constants.get(self.cursor).map(|row| row.id.0),
                    1 => view.schedules.daily.get(self.cursor).map(|row| row.id.0),
                    2 => view.schedules.weekly.get(self.cursor).map(|row| row.id.0),
                    3 => view.schedules.annual.get(self.cursor).map(|row| row.id.0),
                    4 => view.schedules.time_series.get(self.cursor).map(|row| row.id.0),
                    _ => return Err(if self.phase == 3 { "air-design-availability" } else { "air-design-setpoint-manager" }),
                };
                match candidate {
                    Some(id) if id == target => { self.cursor = 0; self.lane = 0; self.phase = if self.phase == 3 && self.manager_schedule.is_some() { 4 } else { 5 }; }
                    Some(_) => self.cursor += 1,
                    None => { self.cursor = 0; self.lane += 1; }
                }
            }
            5 => {
                let Some(terminal) = design.terminals.get(self.terminal) else {
                    if design.terminals.len() != self.loop_terminal_count { return Err("air-design-terminals"); }
                    if !(self.design_flow.is_finite() && self.design_flow > 0.0 && (self.total - self.design_flow).abs() <= 1.0e-6 * self.design_flow) { return Err("air-design-flow"); }
                    self.cursor = 0; self.phase = 8; return Ok((false, progress));
                };
                if !(terminal.supply_flow_m3_s.is_finite() && terminal.supply_flow_m3_s > 0.0) { return Err("air-design-terminals"); }
                if terminal.reheat.is_some_and(|coil| !coil.is_valid()) { return Err("air-design-coil"); }
                let zone = view.zones.get(self.cursor).ok_or("air-design-terminals")?;
                if zone.id == terminal.zone_id { self.multiplier = zone.multiplier.max(1); self.cursor = 0; self.phase = 6; } else { self.cursor += 1; }
            }
            6 => {
                let terminal = &design.terminals[self.terminal];
                let air_loop = view.air_loops.get(self.loop_rank).ok_or("air-design-loop")?;
                let zone = air_loop.terminal_zone_ids.get().get(self.cursor).ok_or("air-design-terminals")?;
                if *zone == terminal.zone_id { self.cursor = 0; self.phase = 7; } else { self.cursor += 1; }
            }
            7 => {
                let terminal = &design.terminals[self.terminal];
                if self.cursor < self.terminal { if design.terminals[self.cursor].zone_id == terminal.zone_id { return Err("air-design-terminals"); } self.cursor += 1; }
                else { self.total += terminal.supply_flow_m3_s * f64::from(self.multiplier); self.terminal += 1; self.cursor = 0; self.phase = 5; }
            }
            8 => {
                if let Some(row) = view.outdoor_air_systems.get(self.cursor) {
                    if row.air_loop_id == design.air_loop_id {
                        self.outdoor_count = self.outdoor_count.saturating_add(1);
                        if self.outdoor_count > 1 || !(row.min_oa_flow_m3_s.is_finite() && row.min_oa_flow_m3_s >= 0.0 && row.min_oa_flow_m3_s <= self.design_flow) { return Err("air-design-outdoor-air"); }
                        self.economizer_enabled = row.economizer_enabled;
                    }
                    self.cursor += 1;
                } else { self.phase = 9; }
            }
            9 => {
                if design.economizer.is_some() != self.economizer_enabled { return Err("air-design-economizer"); }
                if design.heat_recovery_effectiveness.is_some() && self.outdoor_count == 0 { return Err("air-design-heat-recovery"); }
                self.phase = 10;
            }
            _ => return Ok((true, progress)),
        }
        Ok((self.phase == 10, progress))
    }
}
