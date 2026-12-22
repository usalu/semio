//! 💡️ Process3d inference schema — the fourth schema family alongside snapshot/diff/mutations
//! (ticket 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory
//! shape mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the
//! slug dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `📦bounds/`).
//!
//! 🌉️ Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 4: `stock`/`steps` compose real
//! `s.stdio.semio.brep`/`s.stdio.semio.flow` CHILD HANDLES on `Process3dSnapshot` now, not inline
//! content — `Process3dInference::infer(&Process3dSnapshot)` can only see the stock's `stock_pose`
//! (real, no resolver needed) and cannot recover `stock_bounds`'s full extent or `step_count`
//! without resolving those children, which no `LinkResolver` seam exists to do yet (checked directly
//! against `🔌️plugin/🦀️.rs`, W1-owned — see `ProcessWorkingScene`'s own doc comment in the
//! artifact root file). `stock_bounds` degrades to the honest single-point-at-`stock_pose.position`
//! bound (real, not fabricated); `step_count` degrades to 0 with the gap documented on the field.
//! The KERNEL REPLAY pipeline (`ProcessKernelReplay`/`replay_process`/`processed_mesh`/
//! `processed_volume`) still does real, unmodified CSG work — it now reads a `ProcessWorkingScene`
//! (the ephemeral, real-content bridge type) instead of `Process3dSnapshot` directly, exactly the
//! "one accessor every render/export/inference call site funnels through" pattern the migration
//! recipe's §3 prescribes.

extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as framework_schema;

//#region 🧩️Modules
pub use process3d_capability_rules::bounds;
pub use process3d_capability_rules::bounds::*;
pub use semio_s_artifact_process_process3d_kernel_replay::*;
#[path = "🌳tree/🧮️evaluation/🦀️.rs"]
pub mod tree_evaluation;
#[path = "👁️preview/🦀️.rs"]
pub mod preview;
pub use tree_evaluation::*;
pub use process3d_capability_rules::*;
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod component {
                        #[path = "."]
                        pub mod binary {
                            #[path = "../../🚪️io/💾️binary/💡️inferences/🦀️.rs"]
                            pub mod inferences;
                        }
                        #[path = "."]
                        pub mod text {
                            #[path = "../../🚪️io/📝️text/💡️inferences/🦀️.rs"]
                            pub mod inferences;
                        }
                    }
                    pub use component::*;
                }
            }
        }
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_process_process3d_model::{snapshot::parameter_value, snapshot::Capability, snapshot::MachineCatalog, snapshot::MeasureKind, snapshot::MeasureRecipe, snapshot::Pose, snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::Stock, snapshot::WorkingSolid, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use protocol::Inference;
use semio_framework_3d_brep_engine::{Brep, BrepError};

//#region 🔖️Inference
/// 💡️ Everything inferable from a process3d snapshot. One field per named inference under
/// `💡️inferences/` (currently: `stockBounds`/`stepCount`, backed by the `📦bounds/` slug dir).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.process.process3d.inference")]
pub struct Process3dInference {
    #[derived]
    pub stock_bounds: BoundingBox,
    /// 🔢️ The measures of the composed `steps` flow child, one node per step; `0` where only the parent is at hand.
    #[derived]
    pub step_count: u64,
}

impl Inference<Process3dSnapshot> for Process3dInference {
    fn infer(snapshot: &Process3dSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        Ok({
        Self { stock_bounds: BoundingBox { min: snapshot.stock_pose.position, max: snapshot.stock_pose.position }, step_count: 0 }
    
        })
    }
}

/// 🌉️ Hand impl (not derived): a naive `#[derive(Default)]` would give `stock_bounds` an
/// all-zero box, which disagrees with `infer(&Process3dSnapshot::default())`. Defining default as
/// "infer the default snapshot" makes the two definitionally equal.
impl Default for Process3dInference {
    fn default() -> Self {
        let snapshot = &Process3dSnapshot::default();

        Self { stock_bounds: BoundingBox { min: snapshot.stock_pose.position, max: snapshot.stock_pose.position }, step_count: 0 }
    }
}

impl protocol::InferenceSpec<Process3dSnapshot> for Process3dInference {
    fn inference_schema_id() -> &'static str {
        "s.process.process3d.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.process.process3d.inference.bounds.stockBounds", reads: &["stockPose"] }, protocol::InferenceFieldSpec { id: "s.process.process3d.inference.bounds.stepCount", reads: &["steps"] }]
    }
    fn infer_composed(snapshot: &Process3dSnapshot, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        let steps: semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot = protocol::inference_child(children, "steps", &snapshot.steps.child_id)?;
        let mut inferred = <Self as Inference<Process3dSnapshot>>::infer_checkpointed(snapshot, checkpoint)?;
        inferred.step_count = steps.nodes.len() as u64;
        Ok(inferred)
    }
}
//#endregion 🔖️Inference

//#region 🔖️CapabilityValidation
fn solid_volume(solid: &WorkingSolid) -> f64 {
    match solid {
        WorkingSolid::Box { width, depth, height } => width * depth * height,
        WorkingSolid::Cylinder { radius, height } => std::f64::consts::PI * radius * radius * height,
        WorkingSolid::Frustum { bottom_radius, top_radius, height } => std::f64::consts::PI * height * (bottom_radius * bottom_radius + bottom_radius * top_radius + top_radius * top_radius) / 3.0,
        WorkingSolid::Sphere { radius } => 4.0 / 3.0 * std::f64::consts::PI * radius.powi(3),
        other => stock_extent(other).map_or(0.0, |extent| extent.iter().product()),
    }
}

/// 🧊️ The volume of the tool a measure sweeps, in cubic meters.
pub fn tool_volume(measure: &ProcessMeasure) -> f64 {
    match measure {
        ProcessMeasure::Cut { tool, .. } => solid_volume(tool),
        ProcessMeasure::RoutedPass { diameter, depth, path, pose } => {
            if semio_s_artifact_process_process3d_model::snapshot::routed_pass_bounds(*diameter, *depth, path, pose).is_none() { return 0.0; }
            let length = (path[1][0] - path[0][0]).hypot(path[1][1] - path[0][1]);
            (diameter * length + std::f64::consts::PI * diameter * diameter / 4.0) * depth
        }
        ProcessMeasure::Drill { radius, depth, .. } => std::f64::consts::PI * radius * radius * depth,
        ProcessMeasure::TwistDrill { radius, bore_depth, stroke, through, .. } => {
            std::f64::consts::PI * radius * radius * if *through { *stroke } else { *bore_depth }
        },
        ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => std::f64::consts::PI * depth * (top_radius * top_radius + top_radius * bore_radius - 2.0 * bore_radius * bore_radius) / 3.0,
        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => {
            if [*outer_radius, *wall_thickness, *stroke_depth].into_iter().all(|value| value.is_finite() && value > 0.0)
                && wall_thickness < outer_radius {
                std::f64::consts::PI * wall_thickness * (2.0 * outer_radius - wall_thickness) * stroke_depth
            } else { 0.0 }
        }
        ProcessMeasure::BandSawCurve { path, pose, kerf, max_cut_height, .. } => {
            if [*kerf, *max_cut_height].into_iter().all(|value| value.is_finite() && value > 0.0) {
                band_saw::band_saw_arc(path, pose).map_or(0.0, |arc| arc.radius * arc.sweep_angle.abs() * kerf * max_cut_height)
            } else { 0.0 }
        }
        ProcessMeasure::ThroughProfile { path: [[x0, y0], [x1, y1]], kerf, max_thickness, max_length, .. } => {
            let length = (x1 - x0).hypot(y1 - y0);
            if [length, *kerf, *max_thickness, *max_length].into_iter().all(|value| value.is_finite() && value > 0.0)
                && length <= *max_length {
                length * kerf * max_thickness
            } else { 0.0 }
        }
        ProcessMeasure::Attach { component, .. } => solid_volume(component),
        ProcessMeasure::DadoCut { width, exposure, feed: [start,end], .. } => width * exposure * (end-start).max(0.0),
        ProcessMeasure::CncRouterSlotRoute { width, length, depth, .. } => {
            if ![width,length,depth].into_iter().all(|n|n.is_finite()&&*n>0.0)||length<=width {return 0.0;}
            depth*(width*(length-width)+std::f64::consts::PI*(width*0.5).powi(2))
        },
        ProcessMeasure::NailGunContact { radius, length, tip_length, head_radius, head_height, .. } => {
            if ![radius,length,tip_length,head_radius,head_height].into_iter().all(|n|n.is_finite()&&*n>0.0)||tip_length>=length {return 0.0;}
            std::f64::consts::PI*(radius.powi(2)*(length-tip_length+tip_length/3.0)+head_radius.powi(2)*head_height)
        },
        ProcessMeasure::RotaryHammerAnchorBore { radius,depth,tip_length,.. } => {
            if ![radius,depth,tip_length].into_iter().all(|n|n.is_finite()&&*n>0.0)||tip_length>=depth {return 0.0;}
            std::f64::consts::PI*radius.powi(2)*(depth-tip_length+tip_length/3.0)
        },
        ProcessMeasure::MoveMember { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::FloorSawCrosscut { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::WetCure { .. } | ProcessMeasure::ToolChange { .. } | ProcessMeasure::VibrateConcrete { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } => 0.0,
    }
}

/// ⏱️ The capability's step duration estimate: setup plus the per-cubic-meter rate times the tool volume.
pub fn estimate_duration_seconds(capability: &Capability, measure: &ProcessMeasure) -> f64 {
    capability.duration.setup_seconds + match measure { ProcessMeasure::WetCure { duration_seconds, .. } => *duration_seconds, ProcessMeasure::ToolChange { change_seconds, .. } => *change_seconds, ProcessMeasure::VibrateConcrete { duration_seconds, .. } => *duration_seconds, _ => capability.duration.seconds_per_cubic_meter * tool_volume(measure) }
}

/// 📐️ Conservatively requires the aligned blanket to cover the authored stock footprint.
pub fn wet_cure_covers_stock(stock: &semio_s_artifact_process_process3d_model::snapshot::Stock, measure: &ProcessMeasure) -> bool {
    let ProcessMeasure::WetCure { blanket_width, blanket_depth, pose, .. } = measure else { return true; };
    let Some(extent) = stock_extent(&stock.solid) else { return false; };
    stock.pose.angle == 0.0 && pose.angle == 0.0 && crate::curing::covers_aligned_footprint(
        [stock.pose.position[0], stock.pose.position[1]], [extent[0], extent[1]],
        [pose.position[0], pose.position[1]], [*blanket_width, *blanket_depth],
    )
}

/// 🔎️ First workshop capability producing `kind`, falling back to the generic catalog's machines so click-to-place utilities never dead-end.
pub fn capability_for_measure_kind(workshop: &Workshop, kind: MeasureKind) -> Option<(WorkshopMachine, Capability)> {
    let generic = semio_s_artifact_process_process3d_model::GenericCatalog.machines();
    workshop.machines.iter().chain(generic.iter()).find_map(|machine| machine.capabilities.iter().find(|capability| capability.recipe.measure_kind() == kind).map(|capability| (machine.clone(), capability.clone())))
}

/// 📐️ Returns local stock dimensions for capability checks.
pub fn stock_extent(solid: &WorkingSolid) -> Option<[f64; 3]> {
    Some(match solid {
        WorkingSolid::Box { width, depth, height } => [*width, *depth, *height],
        WorkingSolid::Cylinder { radius, height } => [*radius * 2.0, *radius * 2.0, *height],
        WorkingSolid::Sphere { radius } => [*radius * 2.0, *radius * 2.0, *radius * 2.0],
        WorkingSolid::Frustum { bottom_radius, top_radius, height } => [bottom_radius.max(*top_radius) * 2.0, bottom_radius.max(*top_radius) * 2.0, *height],
        WorkingSolid::Reference { reference_id } => semio_s_artifact_process_process3d_model::snapshot::reference_solid(reference_id)?.extent,
        WorkingSolid::ImportedSolid { brep_pack } => imported_stock_extent(brep_pack)?,
        WorkingSolid::ImportedMesh { .. } => return None,
    })
}

fn imported_stock_extent(brep_pack: &str) -> Option<[f64; 3]> {
    use std::sync::Mutex;
    static EXTENT: Mutex<Option<(String, Option<[f64; 3]>)>> = Mutex::new(None);
    if let Some((pack, extent)) = EXTENT.lock().ok().as_deref().and_then(Option::as_ref) {
        if pack == brep_pack {
            return *extent;
        }
    }
    let mut kernel = Brep::new();
    let solid = semio_s_artifact_process_process3d_model::snapshot::restore_imported_brep(&mut kernel, brep_pack)?;
    let bounds = kernel.bounds_sync(&solid).ok()?;
    let dimensions = std::array::from_fn(|axis| bounds.max[axis] - bounds.min[axis]);
    let extent = dimensions.iter().all(|dimension| dimension.is_finite() && *dimension > 0.0).then_some(dimensions);
    if let Ok(mut cached) = EXTENT.lock() {
        *cached = Some((brep_pack.into(), extent));
    }
    extent
}

pub fn validation_context_for_stock(stock: &Stock) -> Option<ValidationContext> {
    let [width, depth, height] = stock_extent(&stock.solid)?;
    Some(ValidationContext { stock_width: width, stock_depth: depth, stock_height: height, placement: None })
}


/// 🪚️ Builds the process tool geometry from the capability's bound dimensions.
/// Run `parameter_range_outcomes` before committing a step.
/// 🛤️ Converts two coplanar world hits to the two offsets shared by route preview and commit.
pub fn routed_segment_path(anchor: [f64; 3], end: [f64; 3]) -> Option<[[f64; 2]; 2]> {
    if !anchor.iter().chain(end.iter()).all(|value| value.is_finite()) { return None; }
    let scale = anchor[2].abs().max(end[2].abs()).max(1.0);
    let tolerance = 16.0 * f64::EPSILON * scale;
    if (end[2] - anchor[2]).abs() > tolerance { return None; }
    let delta = [end[0] - anchor[0], end[1] - anchor[1]];
    let length = delta[0].hypot(delta[1]);
    (length.is_finite() && length > 0.0).then_some([[0.0, 0.0], delta])
}

/// 🛤️ Resolves and validates the same machine-owned route for preview and committed replay. The bed is centered on the world origin in XY, the stock is aligned with it, and `position` is on its top face; path coordinates are offsets from that position.
pub fn routed_measure_for_capability(capability: &Capability, stock_id: &str, solid: &WorkingSolid, stock_pose: &Pose, input: &str, position: [f64; 3], path: &[[f64; 2]]) -> Result<ProcessMeasure, &'static str> {
    let MeasureRecipe::RoutedPass { diameter, depth } = &capability.recipe else { return Err("capability is not a routed pass"); };
    let diameter = parameter_value(capability, diameter).ok_or("missing diameter")?;
    let depth = parameter_value(capability, depth).ok_or("missing depth")?;
    let bed_width = parameter_value(capability, "bedWidth").ok_or("missing bed width")?;
    let bed_depth = parameter_value(capability, "bedDepth").ok_or("missing bed depth")?;
    let WorkingSolid::Box { width, depth: stock_depth, height } = solid else { return Err("routed stock must be rectangular"); };
    let center = stock_pose.position;
    let stock_min = [center[0] - width / 2.0, center[1] - stock_depth / 2.0, center[2] - height / 2.0];
    let stock_max = [center[0] + width / 2.0, center[1] + stock_depth / 2.0, center[2] + height / 2.0];
    let bed_min = [-bed_width / 2.0, -bed_depth / 2.0, stock_min[2]];
    let bed_max = [bed_width / 2.0, bed_depth / 2.0, stock_max[2]];
    let pose = Pose { position, ..Pose::default() };
    let path: [[f64; 2]; 2] = path.try_into().map_err(|_| "route requires two points")?;
    validate_routed_pass(diameter, depth, &path, &pose, stock_min, stock_max, bed_min, bed_max)?;
    let measure = ProcessMeasure::RoutedPass { diameter, depth, path, pose };
    semio_s_artifact_process_process3d_model::snapshot::validate_routed_step(stock_id, solid, stock_pose, input, &measure)?;
    let context = ValidationContext { stock_width: *width, stock_depth: *stock_depth, stock_height: *height, placement: None };
    if blocks(&parameter_range_outcomes(capability)) { return Err("invalid capability parameters"); }
    for point in path {
        let vertex = [position[0] + point[0], position[1] + point[1], position[2]];
        if blocks(&evaluate_capability(capability, &context.with_world_placement(stock_pose, vertex))) { return Err("capability rule failed"); }
    }
    Ok(measure)
}


/// 📏️ Applies workshop edge rules to the complete capsule footprint.
pub fn cnc_router_slot_rule_context(plan: &cnc_router_slot::SlotPlan) -> ValidationContext {
    let [minimum,maximum]=plan.stock;
    ValidationContext {
        stock_width: maximum[0]-minimum[0],
        stock_depth: maximum[1]-minimum[1],
        stock_height: maximum[2]-minimum[2],
        placement: Some(PlacementContext {edge_distance:plan.minimum_edge}),
    }
}
/// 📏️ Applies workshop edge and stock rules to the certified percussion bore.
pub fn rotary_hammer_rule_context(plan:&rotary_hammer::Plan)->ValidationContext{
    let [minimum,maximum]=plan.stock;
    ValidationContext{
        stock_width:maximum[0]-minimum[0],
        stock_depth:maximum[1]-minimum[1],
        stock_height:maximum[2]-minimum[2],
        placement:Some(PlacementContext{edge_distance:plan.edge_clearance}),
    }
}

/// 📏️ Checks the model-owned swept bounds against axis-aligned stock and machine bed bounds.
pub fn validate_routed_pass(diameter: f64, depth: f64, path: &[[f64; 2]], pose: &Pose, stock_min: [f64; 3], stock_max: [f64; 3], bed_min: [f64; 3], bed_max: [f64; 3]) -> Result<(), &'static str> {
    let path: &[[f64; 2]; 2] = path.try_into().map_err(|_| "route requires two points")?;
    let (min, max) = semio_s_artifact_process_process3d_model::snapshot::routed_pass_bounds(diameter, depth, path, pose).ok_or("invalid routed pass")?;
    if !(0..3).all(|axis| stock_min[axis].is_finite() && stock_max[axis].is_finite() && bed_min[axis].is_finite() && bed_max[axis].is_finite() && stock_min[axis] < stock_max[axis] && bed_min[axis] < bed_max[axis]) { return Err("invalid bounds"); }
    let tolerance = 16.0 * f64::EPSILON * stock_max[2].abs().max(stock_max[2] - stock_min[2]);
    if (pose.position[2] - stock_max[2]).abs() > tolerance || min[2] < stock_min[2] - tolerance || max[2] > stock_max[2] + tolerance || min[2] < bed_min[2] - tolerance || max[2] > bed_max[2] + tolerance || (0..2).any(|axis| min[axis] < stock_min[axis] || max[axis] > stock_max[axis] || min[axis] < bed_min[axis] || max[axis] > bed_max[axis]) { return Err("routed footprint outside stock or bed"); }
    Ok(())
}

/// 🖼️ Bounded analytic wire for the same two-point flat-end sweep used by replay.
pub fn routed_pass_wire_segments(measure: &ProcessMeasure) -> Result<Vec<([f64; 3], [f64; 3])>, BrepError> {
    let ProcessMeasure::RoutedPass { diameter, depth, path, pose } = measure else { return Err(BrepError::InvalidInput("expected routed pass".into())); };
    if path.len() != 2 || !diameter.is_finite() || *diameter <= 0.0 || !depth.is_finite() || *depth <= 0.0 || pose.angle != 0.0 || !pose.position.iter().chain(path.iter().flatten()).all(|v| v.is_finite()) { return Err(BrepError::InvalidInput("invalid routed pass".into())); }
    let dx = path[1][0] - path[0][0];
    let dy = path[1][1] - path[0][1];
    let length = dx.hypot(dy);
    if !length.is_finite() || length <= 0.0 { return Err(BrepError::InvalidInput("invalid routed segment".into())); }
    let tangent = [dx / length, dy / length];
    let normal = [-tangent[1], tangent[0]];
    let radius = diameter / 2.0;
    let at = |i: usize, side: f64, z: f64| [pose.position[0] + path[i][0] + side * radius * normal[0], pose.position[1] + path[i][1] + side * radius * normal[1], z];
    let mut segments = Vec::with_capacity(56);
    for z in [pose.position[2], pose.position[2] - depth] {
        for side in [-1.0, 1.0] { segments.push((at(0, side, z), at(1, side, z))); }
        for end in 0..2 {
            let arc = |i: usize| {
                let angle = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * i as f64 / 12.0;
                let direction = if end == 0 { -1.0 } else { 1.0 };
                [pose.position[0] + path[end][0] + radius * (direction * tangent[0] * angle.cos() + normal[0] * angle.sin()), pose.position[1] + path[end][1] + radius * (direction * tangent[1] * angle.cos() + normal[1] * angle.sin()), z]
            };
            for i in 0..12 { segments.push((arc(i), arc(i + 1))); }
        }
    }
    for end in 0..2 { for side in [-1.0, 1.0] { segments.push((at(end, side, pose.position[2]), at(end, side, pose.position[2] - depth))); } }
    Ok(segments)
}

//#endregion 🔖️CapabilityValidation

//#region 🔖️Descriptor
/// 💡️ Registers `s.process.process3d.inference`'s facet leaves into the OS-wide inference catalog
/// — call once at plugin init, alongside `process3d_artifact_schema_descriptor`'s registration.
pub fn process3d_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.process.process3d.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor
