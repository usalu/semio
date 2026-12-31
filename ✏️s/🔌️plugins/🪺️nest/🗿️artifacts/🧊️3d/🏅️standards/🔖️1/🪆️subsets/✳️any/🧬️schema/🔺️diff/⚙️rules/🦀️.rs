//! ⚙️ Field-scoped rules transitions shared by mutations and cold diffs.

use crate::schema::snapshot::{Balance, Objective3d, Rules3d};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🎛️ Updates a single observed packing rule.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Rules3dEdit {
    Clearance { expected: f64, replacement: f64 },
    Objective { expected: Objective3d, replacement: Objective3d },
    ObjectiveWithTarget { expected_objective: Objective3d, replacement_objective: Objective3d, expected_volume: Option<f64>, replacement_volume: Option<f64> },
    MinSupportRatio { expected: f64, replacement: f64 },
    Gravity { expected: bool, replacement: bool },
    LifoUnload { expected: bool, replacement: bool },
    NoInterlocking { expected: bool, replacement: bool },
    CavityNesting { expected: bool, replacement: bool },
    WorkLimit { expected: Option<u64>, replacement: Option<u64> },
    Seed { expected: u64, replacement: u64 },
    TargetVolume { expected: Option<f64>, replacement: Option<f64> },
    SearchLanes { expected: Option<u32>, replacement: Option<u32> },
    StallRounds { expected: Option<u32>, replacement: Option<u32> },
    Balance { expected: Option<Balance>, replacement: Option<Balance> },
    BalanceX { expected: f64, replacement: f64 },
    BalanceY { expected: f64, replacement: f64 },
}

impl Rules3dEdit {
    /// 🧾️ Captures one inspector rule from the before and after records.
    pub fn for_field(before: &Rules3d, after: &Rules3d, field: &str) -> Option<Self> {
        let edit = match field {
            "clearance" => Self::Clearance { expected: before.clearance, replacement: after.clearance },
            "objective" if before.objective != after.objective && before.target_volume != after.target_volume => Self::ObjectiveWithTarget { expected_objective: before.objective, replacement_objective: after.objective, expected_volume: before.target_volume, replacement_volume: after.target_volume },
            "objective" => Self::Objective { expected: before.objective, replacement: after.objective },
            "minSupportRatio" => Self::MinSupportRatio { expected: before.min_support_ratio, replacement: after.min_support_ratio },
            "gravity" => Self::Gravity { expected: before.gravity, replacement: after.gravity },
            "lifoUnload" => Self::LifoUnload { expected: before.lifo_unload, replacement: after.lifo_unload },
            "noInterlocking" => Self::NoInterlocking { expected: before.no_interlocking, replacement: after.no_interlocking },
            "cavityNesting" => Self::CavityNesting { expected: before.cavity_nesting, replacement: after.cavity_nesting },
            "workLimit" => Self::WorkLimit { expected: before.work_limit, replacement: after.work_limit },
            "seed" => Self::Seed { expected: before.seed, replacement: after.seed },
            "targetVolume" => Self::TargetVolume { expected: before.target_volume, replacement: after.target_volume },
            "searchLanes" => Self::SearchLanes { expected: before.search_lanes, replacement: after.search_lanes },
            "stallRounds" => Self::StallRounds { expected: before.stall_rounds, replacement: after.stall_rounds },
            "balance" => Self::Balance { expected: before.balance, replacement: after.balance },
            "balanceX" => match (before.balance, after.balance) {
                (Some(before), Some(after)) => Self::BalanceX { expected: before.max_offset_x, replacement: after.max_offset_x },
                _ => Self::Balance { expected: before.balance, replacement: after.balance },
            },
            "balanceY" => match (before.balance, after.balance) {
                (Some(before), Some(after)) => Self::BalanceY { expected: before.max_offset_y, replacement: after.max_offset_y },
                _ => Self::Balance { expected: before.balance, replacement: after.balance },
            },
            _ => return None,
        };
        (edit != edit.inverse()).then_some(edit)
    }

    /// ↩️ Exchanges the observed and proposed values.
    pub fn inverse(self) -> Self {
        match self {
            Self::Clearance { expected, replacement } => Self::Clearance { expected: replacement, replacement: expected },
            Self::Objective { expected, replacement } => Self::Objective { expected: replacement, replacement: expected },
            Self::ObjectiveWithTarget { expected_objective, replacement_objective, expected_volume, replacement_volume } => Self::ObjectiveWithTarget { expected_objective: replacement_objective, replacement_objective: expected_objective, expected_volume: replacement_volume, replacement_volume: expected_volume },
            Self::MinSupportRatio { expected, replacement } => Self::MinSupportRatio { expected: replacement, replacement: expected },
            Self::Gravity { expected, replacement } => Self::Gravity { expected: replacement, replacement: expected },
            Self::LifoUnload { expected, replacement } => Self::LifoUnload { expected: replacement, replacement: expected },
            Self::NoInterlocking { expected, replacement } => Self::NoInterlocking { expected: replacement, replacement: expected },
            Self::CavityNesting { expected, replacement } => Self::CavityNesting { expected: replacement, replacement: expected },
            Self::WorkLimit { expected, replacement } => Self::WorkLimit { expected: replacement, replacement: expected },
            Self::Seed { expected, replacement } => Self::Seed { expected: replacement, replacement: expected },
            Self::TargetVolume { expected, replacement } => Self::TargetVolume { expected: replacement, replacement: expected },
            Self::SearchLanes { expected, replacement } => Self::SearchLanes { expected: replacement, replacement: expected },
            Self::StallRounds { expected, replacement } => Self::StallRounds { expected: replacement, replacement: expected },
            Self::Balance { expected, replacement } => Self::Balance { expected: replacement, replacement: expected },
            Self::BalanceX { expected, replacement } => Self::BalanceX { expected: replacement, replacement: expected },
            Self::BalanceY { expected, replacement } => Self::BalanceY { expected: replacement, replacement: expected },
        }
    }

    /// 🧷️ Applies this edit while its one observed value still matches.
    pub fn apply(self, rules: &mut Rules3d) -> bool {
        macro_rules! field {
            ($current:expr, $expected:expr, $replacement:expr) => {
                if $current != $expected { return false; }
                $current = $replacement;
            };
        }
        match self {
            Self::Clearance { expected, replacement } => { field!(rules.clearance, expected, replacement); }
            Self::Objective { expected, replacement } => { field!(rules.objective, expected, replacement); }
            Self::ObjectiveWithTarget { expected_objective, replacement_objective, expected_volume, replacement_volume } => {
                if rules.objective != expected_objective || rules.target_volume != expected_volume { return false; }
                rules.objective = replacement_objective;
                rules.target_volume = replacement_volume;
            }
            Self::MinSupportRatio { expected, replacement } => { field!(rules.min_support_ratio, expected, replacement); }
            Self::Gravity { expected, replacement } => { field!(rules.gravity, expected, replacement); }
            Self::LifoUnload { expected, replacement } => { field!(rules.lifo_unload, expected, replacement); }
            Self::NoInterlocking { expected, replacement } => { field!(rules.no_interlocking, expected, replacement); }
            Self::CavityNesting { expected, replacement } => { field!(rules.cavity_nesting, expected, replacement); }
            Self::WorkLimit { expected, replacement } => { field!(rules.work_limit, expected, replacement); }
            Self::Seed { expected, replacement } => { field!(rules.seed, expected, replacement); }
            Self::TargetVolume { expected, replacement } => { field!(rules.target_volume, expected, replacement); }
            Self::SearchLanes { expected, replacement } => { field!(rules.search_lanes, expected, replacement); }
            Self::StallRounds { expected, replacement } => { field!(rules.stall_rounds, expected, replacement); }
            Self::Balance { expected, replacement } => { field!(rules.balance, expected, replacement); }
            Self::BalanceX { expected, replacement } => {
                let Some(balance) = &mut rules.balance else { return false };
                field!(balance.max_offset_x, expected, replacement);
            }
            Self::BalanceY { expected, replacement } => {
                let Some(balance) = &mut rules.balance else { return false };
                field!(balance.max_offset_y, expected, replacement);
            }
        }
        true
    }
}

/// 🩹 Ordered rule edits that compose without replacing sibling fields.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Rules3dPatch {
    pub edits: Vec<Rules3dEdit>,
}

impl Rules3dPatch {
    /// 🗒️ Derives the rule changes between two valid document versions.
    pub fn between(before: &Rules3d, after: &Rules3d) -> Option<Self> {
        let fields = ["clearance", "objective", "minSupportRatio", "gravity", "lifoUnload", "noInterlocking",
            "cavityNesting", "workLimit", "seed", "targetVolume", "searchLanes", "stallRounds"];
        let mut edits: Vec<_> = fields.into_iter().filter(|field| *field != "targetVolume" || before.objective == after.objective).filter_map(|field| Rules3dEdit::for_field(before, after, field)).collect();
        let balance: &[&str] = if before.balance.is_some() && after.balance.is_some() { &["balanceX", "balanceY"] } else { &["balance"] };
        edits.extend(balance.iter().filter_map(|field| Rules3dEdit::for_field(before, after, field)));
        (!edits.is_empty()).then_some(Self { edits })
    }

    /// 🧩️ Projects all edits and validates the resulting rules atomically.
    pub fn apply(&self, before: &Rules3d) -> Result<Rules3d, protocol::MutationApplyError> {
        let mut next = before.clone();
        for edit in &self.edits {
            if !edit.apply(&mut next) {
                return Err(protocol::MutationApplyError::new("mutation.apply.order-mismatch", "packing rule changed"));
            }
        }
        next.validate().map_err(|reason| protocol::MutationApplyError::new("mutation.apply.invalid-rules", reason))?;
        Ok(next)
    }

    /// ↶ Reverses the rule edits in application order.
    pub fn inverse(&self) -> Self {
        Self { edits: self.edits.iter().rev().map(|edit| edit.inverse()).collect() }
    }
}
