//! 🧊️ 3D nesting engine: packs boxes and meshes into containers under physical constraints.

#[path = "../../🔁️search/🦀️.rs"]
mod search;
#[path = "../../🎛️nester/🦀️.rs"]
mod nester;
#[path = "../../💾️codec/🦀️.rs"]
mod codec;
#[path = "../../📍️place/🦀️.rs"]
mod place;
#[path = "../../🔍️verify/🦀️.rs"]
pub mod verify;
#[path = "../../🫧️squeeze/🦀️.rs"]
mod squeeze;
#[path = "../../🧮️rules/🦀️.rs"]
mod rules;
#[path = "../../🧲️snap/🦀️.rs"]
mod snap;
#[path = "../../🧺️load/🦀️.rs"]
mod load;

pub use semio_s_plugin_nest_solid::{boxes, math, model, problem, shape, voxels};
pub use nester::{inspect_layout, report, verify, SpatialModelPreparation, SpatialNester, SpatialNesterPreparation, SpatialPlacement, SpatialPose, SpatialPreparedModel, LANES, QUANTUM};
pub use problem::{Balance, ContainerShape, LoadingSide, Obstacle, OrientationPolicy, SpatialContainer, SpatialObjective, SpatialPart, SpatialProblem, SpatialRules, SpatialShape};
pub use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, Improvement, InstanceId, Layout, LiveLayout, NestMetrics, NestPhase, NestRefusal, ProblemMapping, StockId, Violation, ViolationKind, HISTORY_LIMIT};
pub use snap::nearest_valid;
pub use verify::{CargoReport, SpatialReport, SupportReport};

#[cfg(test)]
#[path = "../../🧪️tests/🔬️private/🦀️.rs"]
mod tests;

#[path = "../../🔢️subset-sum/🦀️.rs"]
mod subset_sum;

#[path = "../../🔢️subset-sum/📦️box-intersection.rs"]
mod box_intersection;
pub use box_intersection::{box_inside_box_volume, box_inside_cylinder_volume, box_inside_cylinder_bounds, box_inside_cylinder_bounds_controlled, CylinderIntersectionBounds, CYLINDER_INTERSECTION_MAX_CELLS};
