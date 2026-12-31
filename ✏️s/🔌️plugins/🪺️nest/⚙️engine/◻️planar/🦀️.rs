//! ◻️ Planar nesting: irregular parts with holes on irregular sheets with defects, solved in small
//! resumable steps that accept user edits while running. Deterministic for a problem, seed, edit
//! sequence and amount of work. Lengths are millimetres, angles radians.

use semio_s_plugin_nest_foundation::checkpoint;
#[path = "🏗️construct/🦀️.rs"]
mod construct;
#[path = "✂️cuts/🦀️.rs"]
mod cuts;
#[path = "🪚️guillotine/🦀️.rs"]
mod guillotine;
#[path = "🧾️layout/🦀️.rs"]
mod layout;
#[path = "🪺️nester/🦀️.rs"]
mod nester;
#[path = "🧠️search/🦀️.rs"]
mod search;
#[path = "🧲️snap/🦀️.rs"]
mod snap;
#[path = "✅️verify/🦀️.rs"]
mod verify;
#[path = "🌍️world/🦀️.rs"]
mod world;

use semio_s_plugin_nest_geometry::problem;
pub use semio_s_plugin_nest_geometry::{collision, compiled, shape};
pub use cuts::{cut_plan, remnants, CutPlan, Remnant};
pub use layout::{PlanarPlacement, PlanarPose};
pub use nester::{PlanarNester, PlanarNesterPreparation, PlanarNesterPreparationWorldRetirement, PlanarNesterWorldRetirement, PlanarPreparedReplacement, PlanarPreparedReplacementRetirement, PlanarReplacementPreparation, PlanarReplacementReplay, PlanarReplacementRetirement, PlanarReplacementWorldPreparation, PlanarReplacementWorldRetirement, PlanarWorldPreparedReplacement, SolverModelRetirementStatus, StalePlanarReplacement, StalePlanarWorldReplacement};
pub use problem::{Contour, Corner, Edge, Margins, Objective, PlanarPart, PlanarProblem, PlanarRules, PlanarStock, Point, Rotation, Zone};
pub use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, Improvement, InstanceId, Layout, LiveLayout, NestMetrics, NestPhase, NestRefusal, ProblemMapping, StockId, Violation, ViolationKind};
pub use snap::nearest_valid;
pub use verify::{verify, AuditBounds, AuditConflictCursor, AuditConflictResult, AuditGuillotineCursor, AuditGuillotineRetirement, AuditPairPreparation, AuditPairRetirement, AuditPreparation, AuditPreparationRetirement, AuditPrepared, AuditPreparedRetirement, AuditRegion, AuditSweepCursor, AuditSweepRetirement, Auditor, AuditorPreparation, AuditorPreparationRetirement};
