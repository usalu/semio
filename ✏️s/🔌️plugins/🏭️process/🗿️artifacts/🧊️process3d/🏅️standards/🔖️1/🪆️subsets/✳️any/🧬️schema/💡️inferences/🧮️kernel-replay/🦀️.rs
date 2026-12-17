//! 🧮️ Process3d kernel replay — the B-Rep kernel evaluation of a [`ProcessWorkingScene`] into its derivation tree, memoized per piece
//! signature (`🧠️evaluation/`), the piece-tree types (`🌳tree/`) and the kernel solid builders every replayed step shares. Owned below
//! `inferences`, which re-exports it, so the inference owners and preview queries stay in the smaller crate.

use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as framework_schema;

//#region 🧩️Modules
pub use semio_s_artifact_process_process3d_machine_planning::curing;
pub use semio_s_artifact_process_process3d_machine_planning::vibration;
pub use semio_s_artifact_process_process3d_machine_planning::palletizer;
pub use semio_s_artifact_process_process3d_machine_planning::shear;
pub use semio_s_artifact_process_process3d_machine_planning::press_brake;
pub use semio_s_artifact_process_process3d_machine_planning::band_saw;
pub use semio_s_artifact_process_process3d_machine_planning::annular_drilling;
pub use semio_s_artifact_process_process3d_machine_planning::through_profile;
pub use semio_s_artifact_process_process3d_machine_planning::assembly_members;
pub use semio_s_artifact_process_process3d_machine_planning::spot_weld;
pub use semio_s_artifact_process_process3d_machine_planning::blind_rivet;
pub use semio_s_artifact_process_process3d_machine_planning::move_member;
pub use semio_s_artifact_process_process3d_machine_planning::{wood_nail_gun_contact,wood_screw_gun,floor_saw,curing_compound,rotary_hammer,cnc_router_slot,hollow_chisel_mortiser,wall_chaser,pillar_counterbore,biscuit_joiner,angle_grinder,forstner_bore,chain_bar,planer,circular,diamond_power,orbital,sliding_miter,wall_saw,cold_saw,dado,diamond_wire,horizontal_band,plunge_groove,table_rip};
pub use semio_s_artifact_process_process3d_machine_planning::pocket_jig;
#[path = "../🌀️twist-drill-planning/🦀️.rs"]
pub mod twist_drill;
pub use process3d_capability_rules::bounds;
#[path = "."]
pub mod tree {
    #[path = "../🌳tree/🦀️.rs"]
    mod component;
    pub use component::*;
}
#[path = "🧠️evaluation/🦀️.rs"]
pub mod evaluation;
pub use evaluation::*;
//#endregion 🧩️Modules

pub use semio_s_artifact_process_process3d_model::snapshot::{measure_for_capability, parameter_of, parameter_value};
pub use process3d_capability_rules::{find_capability, PlacementContext, ValidationContext, dado_rule_context, plunge_rule_context, horizontal_band_rule_context, chain_crosscut_rule_context, diamond_wire_rule_context, cold_saw_rule_context, table_rip_rule_context, circular_crosscut_rule_context, sliding_miter_rule_context, drum_planer_rule_context, orbital_sand_rule_context, pocket_jig_rule_context, wall_saw_panel_rule_context, wall_chaser_rule_context, curing_compound_rule_context, floor_saw_rule_context, biscuit_joiner_rule_context, pillar_counterbore_rule_context, hollow_chisel_mortise_rule_context, wood_screw_gun_rule_context, forstner_bore_rule_context, diamond_power_rule_context, angle_grinder_rule_context, RuleOutcome, evaluate_capability, parameter_range_outcomes, blocks, format_unit_value, outcome_reason, edge_distance};
use semio_s_artifact_process_process3d_model::snapshot::{Capability, MeasureRecipe, Pose, Process3dSnapshot, ProcessMeasure, ProcessWorkingScene, Stock, WorkingSolid};
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_3d_brep_engine::{Brep, BrepError, BrepKernel, GeometryHandle};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};

/// 🧠️ Kernel replay memo capacity (prefix signatures kept per session).
pub const PROCESS3D_KERNEL_MEMO_CAP: usize = 128;

/// 📦️ Builds a posed kernel solid for a spec via `*_prim_sync` → centre → `rotate_sync` → `translate_sync`.
///
/// 🧭️ A `Pose.position` is the solid's CENTRE and its rotation turns the solid about that centre —
/// the convention every authored document speaks (the timber default rests its 0.3 m stock on the
/// ground at `z = 0.15`, the plate example drills at `x = −0.45` of a 1.2 m plate). The kernel's
/// primitives are anchored elsewhere (`box_prim` spans `[0,w]×[0,d]×[0,h]` from its corner,
/// `cylinder_prim` runs `z ∈ [0,h]`, `sphere_prim` is already centred), so each is first shifted
/// by minus its own half extents ([`primitive_centre_offset`]). Left corner-anchored, the crosscut
/// and lap-joint tools of the default document sat flush on the stock's own faces and the replay
/// answered the unit-box fallback in the workpiece window (ticket 26/09/15/DEV-PROCESS-REACT-E2E).
/// 🚫️ `kernel: &mut Brep` (not `&mut dyn BrepKernel`): `Brep` is the only `BrepKernel` implementor this
/// crate ever constructs (`ProcessKernelReplay::kernel_mut`, the sole caller path below) — R11's
/// "exactly one impl ⇒ delete the trait object, use the concrete type" — and `BrepKernel` is declared
/// in `🗄️stdio`, a crate outside this packet's path scope, so it could not be `#[dyn_enum]`-closed here
/// even if a second implementor existed.
pub fn solid_for_spec(kernel: &mut Brep, spec: &WorkingSolid, pose: &Pose) -> Result<GeometryHandle, BrepError> {
    let anchored = match spec {
        WorkingSolid::Box { width, depth, height } => kernel.box_prim(*width, *depth, *height)?,
        WorkingSolid::Cylinder { radius, height } => kernel.cylinder_prim(*radius, *height)?,
        WorkingSolid::Frustum { bottom_radius, top_radius, height } => kernel.frustum_prim_sync(*bottom_radius, *top_radius, *height)?,
        WorkingSolid::Sphere { radius } => kernel.sphere_prim(*radius)?,
        WorkingSolid::ImportedSolid { brep_pack } => semio_s_artifact_process_process3d_model::snapshot::restore_imported_brep(kernel, brep_pack)
            .ok_or_else(|| BrepError::InvalidInput("imported Process3d solid cannot be restored".into()))?,
        WorkingSolid::Reference { reference_id } => semio_s_artifact_process_process3d_model::snapshot::reference_solid(reference_id)
            .and_then(|reference| reference.import(kernel))
            .ok_or_else(|| BrepError::InvalidInput(format!("process reference {reference_id} cannot be resolved")))?,
        WorkingSolid::ImportedMesh { .. } => return Err(BrepError::InvalidInput("process replay requires solid geometry".into())),
    };
    let base = match primitive_centre_offset(spec) {
        Some(offset) => kernel.translate(&anchored, offset)?,
        None => anchored,
    };
    let rotated = if pose.angle != 0.0 { kernel.rotate(&base, pose.axis, pose.angle)? } else { base };
    if pose.position != [0.0, 0.0, 0.0] {
        kernel.translate(&rotated, pose.position)
    } else {
        Ok(rotated)
    }
}

/// 🧭️ The shift that moves a freshly built kernel primitive's own anchor onto its centre — `None`
/// when the primitive is already centred or is not a kernel primitive at all.
pub fn primitive_centre_offset(spec: &WorkingSolid) -> Option<[f64; 3]> {
    match spec {
        WorkingSolid::Box { width, depth, height } => Some([-width / 2.0, -depth / 2.0, -height / 2.0]),
        WorkingSolid::Cylinder { height, .. } => Some([0.0, 0.0, -height / 2.0]),
        WorkingSolid::Frustum { .. } | WorkingSolid::Sphere { .. } | WorkingSolid::ImportedSolid { .. } | WorkingSolid::ImportedMesh { .. } | WorkingSolid::Reference { .. } => None,
    }
}

/// 🛤️ Sweeps a vertical, flat-ended cutter along a planar polyline at the stock top.
pub fn routed_pass_tool(kernel: &mut Brep, diameter: f64, depth: f64, path: &[[f64; 2]], pose: &Pose) -> Result<GeometryHandle, BrepError> {
    let path: &[[f64; 2]; 2] = path.try_into().map_err(|_| BrepError::InvalidInput("route requires two points".into()))?;
    semio_s_artifact_process_process3d_model::snapshot::routed_pass_bounds(diameter, depth, path, pose).ok_or_else(|| BrepError::InvalidInput("invalid routed pass".into()))?;
    let dx = path[1][0] - path[0][0];
    let dy = path[1][1] - path[0][1];
    let length = dx.hypot(dy);
    let solid = kernel.capsule_prism_sync(length, diameter / 2.0, depth)?;
    let angle = dy.atan2(dx);
    let rotated = if angle != 0.0 { kernel.rotate(&solid, [0.0, 0.0, 1.0], angle)? } else { solid };
    kernel.translate(&rotated, [pose.position[0] + path[0][0], pose.position[1] + path[0][1], pose.position[2] - depth])
}

pub fn tool_solid_for_measure(kernel: &mut Brep, measure: &ProcessMeasure) -> Result<GeometryHandle, BrepError> {
    match measure {
        ProcessMeasure::RoutedPass { diameter, depth, path, pose } => routed_pass_tool(kernel, *diameter, *depth, path, pose),
        ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } => {
            let mut center = pose.clone();
            center.position[2] -= depth / 2.0;
            solid_for_spec(kernel, &WorkingSolid::Frustum { bottom_radius: *bore_radius, top_radius: *top_radius, height: *depth }, &center)
        }
        ProcessMeasure::Cut { tool, pose } => solid_for_spec(kernel, tool, pose),
        ProcessMeasure::Drill { radius, depth, pose } => solid_for_spec(kernel, &WorkingSolid::Cylinder { radius: *radius, height: *depth }, pose),
        ProcessMeasure::Attach { component, pose } => solid_for_spec(kernel, component, pose),
        ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::CncRouterSlotRoute { .. } | ProcessMeasure::FloorSawCrosscut { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } =>
            Err(BrepError::Operation("operation requires a stock-dependent cutter plan".into())),
        ProcessMeasure::WetCure { .. } | ProcessMeasure::ToolChange { .. } | ProcessMeasure::VibrateConcrete { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } => Err(BrepError::Operation("operation has no material tool solid".into())),
    }
}

/// 🧮️ Hashes typed semantic values directly, preserving numeric variants and IEEE words.
pub fn hash_intrinsic(value: &semio_framework_value::DslValue, hasher: &mut impl Hasher) {
    use semio_framework_value::{DslValue, Number};
    std::mem::discriminant(value).hash(hasher);
    match value {
        DslValue::Null => {},
        DslValue::Bool(value) => value.hash(hasher),
        DslValue::Number(value) => {
            std::mem::discriminant(value).hash(hasher);
            match value { Number::UInt(value) => value.hash(hasher), Number::Int(value) => value.hash(hasher), Number::Float(value) => value.to_bits().hash(hasher) }
        },
        DslValue::String(value) => value.hash(hasher),
        DslValue::Bytes(value) => value.hash(hasher),
        DslValue::Array(values) => { values.len().hash(hasher); for value in values { hash_intrinsic(value, hasher); } },
        DslValue::Object(values) => { values.len().hash(hasher); for (key, value) in values { key.hash(hasher); hash_intrinsic(value, hasher); } },
    }
}

pub fn hash_value<T: ToValue>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    let value = semio_framework_value::DecodedValue::new(value.to_value(), <semio_framework_value::DslValue as FromValue>::retire_decoded);
    hash_intrinsic(value.get(), &mut hasher);
    hasher.finish()
}

