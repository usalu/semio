//! 🧱️ Exact boundary recipes for supported solid combinations.

use semio_framework_value::{ValueError, ValueRefusalKind};

/// 🔀 Boolean combination kind for the certified recipes and the exact boolean pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BooleanOp {
    Unite,
    Cut,
    Intersect,
}

semio_framework_value::artifact_retire_leaf!(BooleanOp);

#[path = "🧱️orthogonal-boundary/🦀️.rs"]
mod orthogonal_boundary;
pub use orthogonal_boundary::{OrthogonalBoundary, OrthogonalCells, OrthogonalFaceRole, MAX_ORTHOGONAL_ENTITIES};

#[path = "🕳️bore-boundary/🦀️.rs"]
mod bore_boundary;
pub use bore_boundary::BoreBoundary;

#[path = "🕳️multi-bore-boundary/🦀️.rs"]
mod multi_bore_boundary;
pub use multi_bore_boundary::{MultiBoreBoundary, MAX_THROUGH_BORES};

#[path = "🥫️coaxial-cylinders/🦀️.rs"]
mod coaxial_cylinders;
pub use coaxial_cylinders::{coaxial_cylinder_bore,coaxial_cylinder_step,coaxial_cylinders};

pub fn empty_result() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "original Boolean result is empty")
}

pub fn unsupported() -> ValueError {
    ValueError::literal(ValueRefusalKind::UnsupportedOwner, "original Boolean requires a certified result topology")
}
