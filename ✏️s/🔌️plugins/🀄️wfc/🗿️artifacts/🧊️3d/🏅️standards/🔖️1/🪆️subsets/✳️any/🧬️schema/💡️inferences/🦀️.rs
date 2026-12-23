//! 💡️ Resumable inference results for Wfc3d. Completed jobs publish derived answers; pure fields expose cheap authored metrics.
use crate::schema::snapshot::Wfc3dSnapshot;
use std::collections::BTreeMap;

//#region 📦️RetainedPayload



//#endregion 📦️RetainedPayload

//#region 🔖️Compile











/// 🧮️ The compatibility table is `relations × tiles²` bits, so the tile and relation universes are
/// the two admissions that actually bound compile work; slots/edges/rules only bound linear passes.
pub const MAX_WFC3D_TILES: usize = 256;
pub(crate) const MAX_WFC3D_RELATIONS: usize = 32;
pub(crate) const MAX_WFC3D_SLOTS: usize = 65_536;
pub(crate) const MAX_WFC3D_EDGES: usize = 262_144;
pub(crate) const MAX_WFC3D_RULES: usize = 262_144;
pub(crate) const MAX_WFC3D_ID_BYTES: usize = 1_024;
pub(crate) const MAX_WFC3D_OUTPUT_BYTES: usize = 1 << 23;
/// ⛽️ The headless drive's budget, shared with the sibling `grid3d`. Assembly's inherited
/// `fuel_per_step: 1` buys ONE work unit per session round trip, so a solve spends its wall time in
/// session bookkeeping rather than in the solver; the fuel is raised so one step does as much work as
/// its wall budget admits.
///
/// 📄️ Raising the fuel is only sound because every stage that admits a payload page ENDS its step —
/// see `encode_one`. A `StepContext` grants ONE page per step, and a stage that loops over pages
/// inside a multi-unit step is refused, then cannot even admit its own fault detail, so the job dies
/// as a `StepOutcome::Fault` carrying an empty page.
///
/// ⏱️ The wall budget is deliberately far above `semio_framework_trace`'s shared
/// `INTERACTIVE_STEP_CEILING_US` (8 ms), against which every step is measured whatever budget its
/// config asked for; four consecutive over-ceiling steps quarantine the session. That is safe here
/// because a step is bounded by the preview cadence and by the one-page-per-step encode, not by this
/// deadline — the deadline only stops a solve that would otherwise spin.
pub(crate) const HEADLESS_FUEL_PER_STEP: u64 = 1 << 16;
pub(crate) const HEADLESS_STEP_BUDGET_US: u64 = 250_000;

/// 📏️ The lifetime a headless solve of one document may spend, from its slots times its tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wfc3dHeadlessBudget {
    pub fuel: u64,
    pub items: usize,
    pub bytes: usize,
    pub microseconds: u64,
}

impl Wfc3dHeadlessBudget {
    pub fn of(slots: usize, tiles: usize) -> Self {
        let cells = slots.max(1).saturating_mul(tiles.max(1));
        Self {
            fuel: 100_000_000 + 256 * cells as u64,
            items: 16_000_000 + 64 * cells,
            bytes: (1usize << 30).max(cells.saturating_mul(256)),
            microseconds: 60_000_000 + 16 * cells as u64,
        }
    }
}
pub(crate) const PARENT_PREVIEW_UNIT_INTERVAL: u64 = 16;
pub(crate) const PARENT_PREVIEW_TIME_INTERVAL_MS: u64 = 16;





#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dInferenceCommit {
    pub assignments: BTreeMap<String, String>,
}

























//#endregion 🔖️Compile

//#region 🔖️Solve







//#endregion 🔖️Solve

//#region 🔖️Contradiction



//#endregion 🔖️Contradiction

//#region 🔖️Entropy
/// 🎲 Per-slot Shannon entropy of the tile WEIGHT distribution — `0.0` for a pinned slot (fully
/// determined), else the prior entropy over the weights of the tiles its restriction admits. SCOPE, honestly stated: this is the
/// PRIOR entropy before arc-consistency propagation narrows any slot's domain — a real WFC heuristic
/// (the same weighted-distribution math `engine::weights::WeightTable` encodes), but not the
/// POST-propagation entropy a live "which slot should I collapse next" UI would want.
pub struct Wfc3dEntropy;



pub fn shannon_entropy_over_tiles(snapshot: &Wfc3dSnapshot, restricted_tile_ids: &[String]) -> f64 {
    let weights: Vec<f64> = snapshot.tiles.iter().filter(|tile| restricted_tile_ids.is_empty() || restricted_tile_ids.contains(&tile.id)).map(|tile| tile.weight).collect();
    let total: f64 = weights.iter().sum();
    if weights.is_empty() || total <= 0.0 {
        return 0.0;
    }
    -weights.iter().map(|w| w / total).filter(|p| *p > 0.0).map(|p| p * p.ln()).sum::<f64>()
}
//#endregion 🔖️Entropy

//#region 🧪️Tests

//#endregion 🧪️Tests
