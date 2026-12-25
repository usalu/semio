//! 🚰️ Coverage of water use: flow, schedule and booster pump are computed.

use super::*;

pub const ROW: CollectionCoverage = row("water_systems", Honoured, &["peak_flow_l_s", "schedule_id", "pumping_head_pa", "pump_efficiency"], &[], &[]);
