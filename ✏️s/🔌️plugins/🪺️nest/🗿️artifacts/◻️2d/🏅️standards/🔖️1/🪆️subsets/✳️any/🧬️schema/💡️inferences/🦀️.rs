//! 💡️ The result types of the `s.nest.nest2d.solve` inference. A result is derived from the snapshot and never persisted.

use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dPlacement};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪪️ The inference id of the nesting solve.
pub const NEST_2D_SOLVE_INFERENCE: &str = "s.nest.nest2d.solve";

/// 🚨️ What a layout violates; mirrors the engine's violation kinds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
pub enum Nest2dViolationKind {
    #[default]
    Overlap,
    Spacing,
    OutsideStock,
    Defect,
    QualityZone,
    Rotation,
    Mirroring,
    Grain,
    Material,
    StockNotAllowed,
    Group,
    Guillotine,
    Duplicate,
    UnknownInstance,
    UnknownStock,
}

/// 🚨️ One violation and the copies it involves.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dViolation {
    pub kind: Nest2dViolationKind,
    pub instances: Vec<Nest2dInstanceKey>,
}

/// 📊️ The figures of one layout; lengths in millimetres, utilisation in `0..=1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dMetrics {
    pub utilisation: f64,
    pub used_stock_count: u32,
    pub used_length: f64,
    pub placed_count: u32,
    pub unplaced_count: u32,
    pub cut_length: f64,
    pub pierce_count: u32,
}

/// 🏁️ The result of one solve.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dSolveResult {
    pub placements: Vec<Nest2dPlacement>,
    pub unplaced: Vec<Nest2dInstanceKey>,
    pub metrics: Nest2dMetrics,
    pub violations: Vec<Nest2dViolation>,
}
