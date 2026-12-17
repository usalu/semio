//! 👆️ The next capability-sized placement: its rule-judged verdict, the state-stamped ghost wireframe the scene paints, and the localized reason a blocked placement shows.

use semio_framework::DslValue;
use semio_s_artifact_process_process3d_inferences::{find_capability, measure_for_capability, point_at_pose, stock_extent, validation_context_for_stock};
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use semio_s_artifact_process_process3d_model::snapshot::{Capability, MeasureRecipe, Process3dSnapshot, ProcessMeasure, StockMaterial, WorkingSolid};
use semio_s_artifact_process_process3d_panels::preview::{assess, state_reason, CapabilityPreview, PreviewState};

pub const PLACE_CAPABILITY_UTILITY: &str = "placeCapability";

/// 🎛️ A window utility with pointer-based placement.
pub fn is_placement_utility(utility: &str) -> bool {
    utility == PLACE_CAPABILITY_UTILITY
}

static ASSESSMENTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 🔢️ How many placement assessments this process has run — the work counter latency laws bound per pointer move.
pub fn assessments_made() -> usize {
    ASSESSMENTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// 🧭️ A placement judged against the stock: the chosen capability, its measure positioned at the pointer, and the verdict of every rule evaluated with the placement's edge distance.
pub struct PlacementAssessment {
    pub machine_id: String,
    pub capability: Capability,
    pub measure: ProcessMeasure,
    pub preview: CapabilityPreview,
}

/// 🔍️ Resolves the capability a placement utility arms and judges it at `position`; `None` when nothing is armed, the chosen capability is gone, or a chosen capability meets a stock without extent.
pub fn assess_placement(snapshot: &Process3dSnapshot, utility: &str, chosen: Option<(&str, &str)>, position: [f64; 3]) -> Option<PlacementAssessment> {
    ASSESSMENTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if !is_placement_utility(utility) {
        return None;
    }
    let (machine_id, capability_id) = chosen?;
    let (machine, capability) = find_capability(&snapshot.workshop, machine_id, capability_id)?;
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber) { return None; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AirBend { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel) { return None; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ShearSheet { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel) { return None; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::VibrateConcrete { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete) { return None; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WetCure { .. }) && !snapshot.stock_payload.material.is_some_and(|material| material.is_concrete()) { return None; }
    if !annular_stock_matches(snapshot, &capability.recipe) { return None; }
    let measure = measure_for_capability(capability, Some(position));
    let stock = if matches!(measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::CncRouterSlotRoute { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::FloorSawCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::PalletizeLayer { .. }) { None } else {
        Some(validation_context_for_stock(&snapshot.stock_payload)?.with_world_placement(&snapshot.stock_pose, position))
    };
    let mut preview = assess(capability, stock.as_ref());
    if !semio_s_artifact_process_process3d_inferences::wet_cure_covers_stock(&snapshot.stock_payload, &measure) {
        use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
        preview.state = PreviewState::Blocked;
        preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome { rule_id: "wet-cure-coverage".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("The blanket must cover aligned concrete stock.", "Die Matte muss den ausgerichteten Beton vollständig abdecken.") });
    }
    Some(PlacementAssessment { machine_id: machine.id.clone(), preview, capability: capability.clone(), measure })
}

/// 🧱️ Checks that this installed head can make an edge-start pass on the declared stock.
pub fn profile_stock_matches(snapshot: &Process3dSnapshot, recipe: &MeasureRecipe) -> bool {
    let MeasureRecipe::ThroughProfile { process, edge_start, .. } = recipe else { return true; };
    let (Some(material), WorkingSolid::Box { height, .. }) = (snapshot.stock_payload.material, &snapshot.stock_payload.solid) else { return false; };
    *edge_start && snapshot.stock_pose.angle == 0.0 && semio_s_artifact_process_process3d_inferences::profile_stock_supported(*process, material, *height)
}

/// 🔥 Changes top-face picks into a durable nozzle-height path using installed standoff.
pub fn through_profile_measure(capability: &Capability, start: [f64; 3], end: [f64; 3]) -> Option<ProcessMeasure> {
    let mut measure = measure_for_capability(capability, Some(start));
    let ProcessMeasure::ThroughProfile { path, standoff, pose, .. } = &mut measure else { return None; };
    *path = [[0.0, 0.0], [end[0] - start[0], end[1] - start[1]]];
    pose.position[2] += *standoff;
    Some(measure)
}

fn annular_stock_matches(snapshot: &Process3dSnapshot, recipe: &MeasureRecipe) -> bool {
    let MeasureRecipe::AnnularDrill { required_material, .. } = recipe else { return true; };
    snapshot.stock_payload.material == Some(*required_material) && snapshot.stock_pose.angle == 0.0
        && matches!(snapshot.stock_payload.solid, WorkingSolid::Box { .. })
}

/// 🧲️ Validates an installed tool against stock before a pointer position is available.
pub fn can_arm_placement(snapshot: &Process3dSnapshot, machine_id: &str, capability_id: &str) -> bool {
    let Some((_, capability)) = find_capability(&snapshot.workshop, machine_id, capability_id) else { return false; };
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber) { return false; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AirBend { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel) { return false; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ShearSheet { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel) { return false; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::VibrateConcrete { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete) { return false; }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::VibrateConcrete { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. })
        && (!matches!(&snapshot.stock_payload.solid, WorkingSolid::Box { .. }) || snapshot.stock_pose.angle != 0.0) {
        return false;
    }
    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WetCure { .. }) && !snapshot.stock_payload.material.is_some_and(|material| material.is_concrete()) { return false; }
    if !annular_stock_matches(snapshot, &capability.recipe) || !profile_stock_matches(snapshot, &capability.recipe) { return false; }
    if matches!(capability.recipe, MeasureRecipe::SpotWeld { .. } | MeasureRecipe::BlindRivet { .. } | MeasureRecipe::NailGunContact { .. } | MeasureRecipe::RotaryHammerAnchorBore { .. } | MeasureRecipe::WallChaserTwinKerf { .. } | MeasureRecipe::BiscuitJoinerSlot { .. } | MeasureRecipe::CncRouterSlotRoute { .. } | MeasureRecipe::ScrewGunDrive { .. } | MeasureRecipe::HollowChiselMortise { .. } | MeasureRecipe::PillarCounterbore { .. } | MeasureRecipe::ForstnerBore { .. } | MeasureRecipe::TwistDrill { .. } | MeasureRecipe::DadoCut { .. } | MeasureRecipe::PlungeGroove { .. } | MeasureRecipe::HorizontalBandCrosscut { .. } | MeasureRecipe::ChainBarCrosscut { .. } | MeasureRecipe::DiamondWireCrosscut { .. } | MeasureRecipe::ColdSawCrosscut { .. } | MeasureRecipe::TableRip { .. } | MeasureRecipe::CircularCrosscut { .. } | MeasureRecipe::SlidingMiter { .. } | MeasureRecipe::ThicknesserPass { .. } | MeasureRecipe::JointerPass { .. } | MeasureRecipe::OrbitalSand { .. } | MeasureRecipe::PocketJigDrill { .. } | MeasureRecipe::DiamondPowerCrosscut { .. } | MeasureRecipe::CuringCompoundSpray { .. } | MeasureRecipe::FloorSawCrosscut { .. } | MeasureRecipe::AngleGrinderParting { .. } | MeasureRecipe::WallSawPanel { .. } | MeasureRecipe::PalletizeLayer { .. }) {
        return !semio_s_artifact_process_process3d_inferences::blocks(&assess(capability, None).outcomes)
            && valid_tool_dimensions(&measure_for_capability(capability, None));
    }
    let Some(stock) = validation_context_for_stock(&snapshot.stock_payload) else { return false; };
    let mut preview = assess(capability, Some(&stock));
    preview.outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");
    !semio_s_artifact_process_process3d_inferences::blocks(&preview.outcomes) && valid_tool_dimensions(&measure_for_capability(capability, None))
}

fn valid_tool_dimensions(measure: &ProcessMeasure) -> bool {
    let dimensions = match measure {
        ProcessMeasure::Cut { tool, .. } | ProcessMeasure::Attach { component: tool, .. } => stock_extent(tool),
        ProcessMeasure::Drill { radius, depth, .. } => Some([*radius, *radius, *depth]),
        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => Some([*wall_thickness, outer_radius - wall_thickness, *stroke_depth]),
        ProcessMeasure::PlaceMember { .. } | ProcessMeasure::MoveMember { .. } => None,
        ProcessMeasure::DadoCut { radius,width,exposure,.. } => Some([*radius,*width,*exposure]),
        ProcessMeasure::TableRip {radius,kerf,exposure,..} => [*radius,*kerf,*exposure].into_iter().all(|v|v.is_finite()&&v>0.0).then_some([*radius*2.0,*kerf,*exposure]),
        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,drive_housing,..} => [*wire_diameter,*wire_span,*max_section,*guide_offset,*return_offset,*approach_clearance,*exit_clearance,*guide_pitch_radius,*drive_pitch_radius,*guide_width,*drive_width,*side_clearance,*rail_half_width].into_iter().chain(*drive_housing).all(|v|v.is_finite()&&v>0.0).then_some([*wire_diameter,*wire_span,*max_section]),
        ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,arm_length,..} => Some([*blade_radius,*kerf,*arm_length]),
        ProcessMeasure::SlidingMiter {radius,kerf,slide_travel,..} => Some([*radius,*kerf,*slide_travel]),
        ProcessMeasure::PocketJigDrill {pocket_radius,stop_depth,..} => Some([*pocket_radius,*pocket_radius,*stop_depth]),
        ProcessMeasure::ThicknesserPass {radius,width,travel,..} | ProcessMeasure::JointerPass {radius,width,travel,..} => Some([*radius,*width,*travel]),
        ProcessMeasure::OrbitalSand {pad_radius,head_height,orbit_radius,..} => Some([2.0*pad_radius,2.0*orbit_radius,*head_height]),
        ProcessMeasure::CuringCompoundSpray {width,length,standoff,..} => Some([*width,*length,*standoff]),
        ProcessMeasure::FloorSawCrosscut {radius,kerf,feed_travel,..} => Some([*radius,*kerf,*feed_travel]),
        ProcessMeasure::AngleGrinderParting {wheel_radius,kerf,max_travel,..} => Some([*wheel_radius,*kerf,*max_travel]),
        ProcessMeasure::DiamondPowerCrosscut {radius,kerf,max_travel,..} => Some([*radius,*kerf,*max_travel]),
        ProcessMeasure::WallSawPanel { blade_radius, kerf, rail_length, .. } => Some([*blade_radius, *kerf, *rail_length]),
        ProcessMeasure::PalletizeLayer { workcell_width, workcell_depth, workcell_height, .. } => Some([*workcell_width, *workcell_depth, *workcell_height]),
        ProcessMeasure::CircularCrosscut {radius,kerf,travel,..} => Some([*radius,*kerf,*travel]),
        ProcessMeasure::ChainBarCrosscut {kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,..} => [*kerf,*bar_length,*max_cut_depth,*bar_width,*nose_radius,*upper_clearance,*lower_clearance].into_iter().chain(*housing).chain(*handle).all(|v|v.is_finite()&&v>0.0).then_some([*bar_length,*bar_width,*kerf]),
        ProcessMeasure::HorizontalBandCrosscut { kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,.. } => [*kerf,*blade_width,*throat_depth,*max_cut_height,*minimum_clamp_length,*minimum_offcut_length,*approach_clearance].into_iter().all(|v|v.is_finite()&&v>0.0).then_some([*kerf,*throat_depth,*max_cut_height]),
        ProcessMeasure::PlungeGroove { radius,kerf,depth,min_web,travel,.. } => [*radius,*kerf,*depth,*min_web,*travel].into_iter().all(|v| v.is_finite() && v > 0.0).then_some([*radius,*kerf,*depth]).filter(|_| *depth < *radius),
        ProcessMeasure::PillarCounterbore { diameter,depth,.. } => Some([*diameter,*diameter,*depth]),
        ProcessMeasure::WallChaserTwinKerf { radius,kerf,depth,.. } => (*radius > *depth).then_some([*radius,*kerf,*depth]),
        ProcessMeasure::HollowChiselMortise { width,length,depth,.. } => Some([*length,*width,*depth]),
        ProcessMeasure::NailGunContact { radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset,.. } => {
            let positive = [*radius,*length,*tip_length,*head_radius,*head_height,*nose_radius,*nose_opening_radius,*nose_height,*contact_travel,*approach,*minimum_edge,*minimum_bottom_web]
                .into_iter().chain(*body_size).chain(*handle_size).chain(*magazine_size).all(|value|value.is_finite()&&value>0.0);
            let offsets = body_offset.iter().chain(handle_offset).chain(magazine_offset).all(|value|value.is_finite());
            (positive && offsets && *tip_length<*length && *head_radius>*radius && *nose_opening_radius>*head_radius && *nose_radius>*nose_opening_radius && *nose_height>*contact_travel && *contact_travel<=*approach)
                .then_some([2.0**nose_radius,*nose_height,*length])
        },
        ProcessMeasure::RotaryHammerAnchorBore { radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset,.. } => {
            let positive=[*radius,*depth,*tip_length,*max_drill_depth,*usable_bit_length,*stop_depth,*approach,*minimum_web,*minimum_edge,*collar_radius,*collar_height,*guard_radius,*guard_height].into_iter().chain(*body_size).all(|value|value.is_finite()&&value>0.0);
            let valid=positive && body_offset.iter().all(|value|value.is_finite()) && *tip_length<*depth && *depth<=*max_drill_depth && *depth<=*usable_bit_length && (*stop_depth-*depth).abs()<1e-8 && *approach>=*depth && *collar_radius>*radius && *guard_radius>=*collar_radius && *guard_height>=*collar_height;
            valid.then_some([2.0**guard_radius,*guard_height,*depth])
        },
        ProcessMeasure::ScrewGunDrive { head_radius,length,.. } => Some([2.0**head_radius,2.0**head_radius,*length]),
        ProcessMeasure::BiscuitJoinerSlot { radius,thickness,depth,.. } => (*radius > *depth).then_some([*radius,*thickness,*depth]),
        ProcessMeasure::ForstnerBore { radius,flat_depth,spur_radius,spur_depth,.. } => (*radius > *spur_radius && *spur_radius > 0.0).then_some([*radius,*flat_depth,*spur_depth]),
        ProcessMeasure::TwistDrill { radius, point_angle, fluted_depth, stroke, .. } =>
            (0.0 < *point_angle && *point_angle < std::f64::consts::PI).then_some([*radius,*fluted_depth,*stroke]),
        ProcessMeasure::BlindRivet { shank_radius, mandrel_radius, body_length, nose_radius, .. } =>
            (*shank_radius > *mandrel_radius).then_some([*shank_radius, *body_length, *nose_radius]),
        ProcessMeasure::SpotWeld { electrode_radius, nugget_radius, lower_penetration, upper_penetration, stroke, max_stack, throat_reach, .. } =>
            [*electrode_radius, *nugget_radius, *lower_penetration, *upper_penetration, *stroke, *max_stack, *throat_reach]
                .into_iter().all(|value| value.is_finite() && value > 0.0).then_some([*electrode_radius, *stroke, *max_stack]).filter(|_| *nugget_radius <= *electrode_radius),
        ProcessMeasure::ThroughProfile { kerf, nozzle_diameter, max_thickness, standoff, max_standoff, max_length, .. } => if *standoff >= 0.0 && *standoff <= *max_standoff && *max_length > 0.0 { Some([*kerf, *nozzle_diameter, *max_thickness]) } else { None },
        ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => Some([*bore_radius, *top_radius, *depth]),
        ProcessMeasure::RoutedPass { diameter, depth, .. } => Some([*diameter, *diameter, *depth]),
        ProcessMeasure::CncRouterSlotRoute { width, length, depth, flute_length, stroke, .. } =>
            (*length > *width && *depth <= *flute_length && *depth <= *stroke).then_some([*length, *width, *depth]),
        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => Some([*duration_seconds, *blanket_width, *blanket_depth]),
        ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, .. } => if [*blade_width, *minimum_radius].into_iter().all(|value| value.is_finite() && value > 0.0) { Some([*kerf, *throat_depth, *max_cut_height]) } else { None },
        ProcessMeasure::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length, .. } => if [*bend_angle, *max_thickness, *table_length, *bend_radius].into_iter().all(|value| value.is_finite() && value > 0.0) { Some([*die_opening, *bend_length, *max_stroke]) } else { None },
        ProcessMeasure::ShearSheet { gap, length, max_thickness, rake, .. } => if rake.is_finite() && *rake >= 0.0 { Some([*gap, *length, *max_thickness]) } else { None },
        ProcessMeasure::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration_seconds, .. } => if *action_radius > 0.0 && *duration_seconds > 0.0 { Some([*needle_radius, *needle_length, *immersion_depth]) } else { None },
        ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, reach, .. } => if tool_index.fract() == 0.0 && *change_seconds > 0.0 && *reach > 0.0 { Some([*tool_index, *probe_radius, *flange_offset]) } else { None },
    };
    dimensions.is_some_and(|dimensions| dimensions.into_iter().all(|dimension| dimension.is_finite() && dimension > 0.0))
}

/// 🧰️ Builds the same positioned measure for the preview and the committed step; a blocked placement (a failed error rule or an out-of-range parameter) resolves to nothing, so it never commits.
pub fn resolve_placement<T>(snapshot: &Process3dSnapshot, utility: &str, chosen: Option<(&str, &str)>, position: [f64; 3], use_measure: impl FnOnce(&str, &Capability, ProcessMeasure) -> T) -> Option<T> {
    let assessment = assess_placement(snapshot, utility, chosen, position)?;
    if matches!(&assessment.measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::ThroughProfile { .. })
        || assessment.preview.state == PreviewState::Blocked || !valid_tool_dimensions(&assessment.measure) {
        return None;
    }
    Some(use_measure(&assessment.machine_id, &assessment.capability, assessment.measure))
}

/// 💬️ The localized reason a blocked (or warned) placement at `position` shows on the window's status line; `None` when the placement is fine or nothing is armed.
pub fn placement_notice(snapshot: &Process3dSnapshot, utility: &str, chosen: Option<(&str, &str)>, position: [f64; 3], labels: &Process3dLabels) -> Option<(PreviewState, String)> {
    notice_of(&assess_placement(snapshot, utility, chosen, position)?, labels)
}

/// 💬️ The status-line reason of an already judged placement.
pub fn notice_of(assessment: &PlacementAssessment, labels: &Process3dLabels) -> Option<(PreviewState, String)> {
    let state = assessment.preview.state;
    state_reason(state, &assessment.preview.outcomes, labels).map(|reason| (state, reason))
}

fn ghost_segments(solid: &WorkingSolid) -> Vec<([f64; 3], [f64; 3])> {
    let positive = |value: f64| value.is_finite() && value > 0.0;
    let mut segments = Vec::new();
    match *solid {
        WorkingSolid::Box { width, depth, height } if [width, depth, height].into_iter().all(positive) => {
            let half = [width / 2.0, depth / 2.0, height / 2.0];
            let corner = |bits: usize| std::array::from_fn(|axis| if bits & (1 << axis) == 0 { -half[axis] } else { half[axis] });
            for bits in 0..8 {
                for axis in 0..3 {
                    if bits & (1 << axis) == 0 {
                        segments.push((corner(bits), corner(bits | (1 << axis))));
                    }
                }
            }
        }
        WorkingSolid::Cylinder { radius, height } if positive(radius) && positive(height) => {
            let ring = |index: u32, z: f64| {
                let (sin, cos) = (std::f64::consts::TAU * f64::from(index) / 12.0).sin_cos();
                [radius * cos, radius * sin, z]
            };
            let half = height / 2.0;
            for index in 0..12 {
                for z in [-half, half] {
                    segments.push((ring(index, z), ring((index + 1) % 12, z)));
                }
                if index % 3 == 0 {
                    segments.push((ring(index, -half), ring(index, half)));
                }
            }
        }
        WorkingSolid::Frustum { bottom_radius, top_radius, height } if positive(bottom_radius) && positive(top_radius) && positive(height) => {
            let ring = |index: u32, radius: f64, z: f64| {
                let (sin, cos) = (std::f64::consts::TAU * f64::from(index) / 12.0).sin_cos();
                [radius * cos, radius * sin, z]
            };
            let half = height / 2.0;
            for index in 0..12 {
                for (radius, z) in [(bottom_radius, -half), (top_radius, half)] {
                    segments.push((ring(index, radius, z), ring((index + 1) % 12, radius, z)));
                }
                if index % 3 == 0 { segments.push((ring(index, bottom_radius, -half), ring(index, top_radius, half))); }
            }
        }
        WorkingSolid::Sphere { radius } if positive(radius) => {
            let circle = |index: u32, plane: usize| {
                let (sin, cos) = (std::f64::consts::TAU * f64::from(index) / 24.0).sin_cos();
                match plane {
                    0 => [radius * cos, radius * sin, 0.0],
                    1 => [radius * cos, 0.0, radius * sin],
                    _ => [0.0, radius * cos, radius * sin],
                }
            };
            for plane in 0..3 {
                for index in 0..24 {
                    segments.push((circle(index, plane), circle((index + 1) % 24, plane)));
                }
            }
        }
        _ => {}
    }
    segments
}

/// 🛤️ Resolves the selected stock route and draws the same kernel tool used by replay.
pub fn routed_ghost_json(snapshot: &Process3dSnapshot, chosen: Option<(&str, &str)>, anchor: [f64; 3], end: [f64; 3]) -> Option<String> {
    let (machine, capability) = chosen?;
    let (_, capability) = find_capability(&snapshot.workshop, machine, capability)?;
    let path = semio_s_artifact_process_process3d_inferences::routed_segment_path(anchor, end)?;
    let measure = semio_s_artifact_process_process3d_inferences::routed_measure_for_capability(capability, &snapshot.stock_id, &snapshot.stock_payload.solid, &snapshot.stock_pose, &snapshot.stock_id, anchor, &path).ok()?;
    let segments = semio_s_artifact_process_process3d_inferences::routed_pass_wire_segments(&measure).ok()?;
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("routedPass".into())), ("state".into(), DslValue::String("ok".into())), ("from".into(), point(from)), ("to".into(), point(to))])).collect::<Vec<_>>();
    (!items.is_empty()).then(|| semio_framework_pack_json::to_json_string(&DslValue::Array(items)))
}

/// ✂️ Draws the verified opposing blade edges and the moving blade stroke.
pub fn shear_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::shear::ShearPlan, state: &str) -> String {
    let mut end = plan.moving_edge;
    for point in &mut end { point[2] -= plan.stroke; }
    let segments = [(plan.fixed_edge[0], plan.fixed_edge[1]), (plan.moving_edge[0], plan.moving_edge[1]), (end[0], end[1]), (plan.moving_edge[0], end[0]), (plan.moving_edge[1], end[1])];
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("shearSheet".into())), ("state".into(), DslValue::String(state.into())), ("from".into(), point(from)), ("to".into(), point(to))])).collect::<Vec<_>>();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 📐️ Draws the verified bent sheet with sampled exact circular edges.
pub fn air_bend_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::press_brake::AirBendPlan, state: &str) -> String {
    let mut segments = Vec::new();
    let point = |x: f64, yz: [f64; 2]| [x, yz[0], yz[1]];
    for x in plan.span {
        for (a, b) in [(0, 1), (2, 3), (3, 4), (4, 5), (6, 7), (7, 0)] { segments.push((point(x, plan.outline[a]), point(x, plan.outline[b]))); }
        for radius in [plan.inside_radius + plan.thickness, plan.inside_radius] {
            let arc = |i: u32| { let angle = -std::f64::consts::FRAC_PI_2 + plan.angle * f64::from(i) / 32.0; [x, plan.arc_center[0] + radius * angle.cos(), plan.arc_center[1] + radius * angle.sin()] };
            for i in 0..32 { segments.push((arc(i), arc(i + 1))); }
        }
    }
    for yz in plan.outline { segments.push((point(plan.span[0], yz), point(plan.span[1], yz))); }
    let coord = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("airBend".into())), ("state".into(), DslValue::String(state.into())), ("from".into(), coord(from)), ("to".into(), coord(to))])).collect::<Vec<_>>();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 🔥 Draws the retained kerf walls, nozzle trajectory, and the final nozzle clearance.
pub fn through_profile_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::through_profile::ProfileLinePlan) -> String {
    let [start, end] = plan.line;
    let top = plan.levels[1];
    let mut segments = vec![(start, end), (end, [end[0], end[1], top])];
    for points in &plan.pieces {
        segments.extend(points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| ([a[0], a[1], top], [b[0], b[1], top])));
    }
    let ring = |index: u32| {
        let angle = std::f64::consts::TAU * f64::from(index) / 24.0;
        [end[0] + plan.nozzle_diameter * angle.cos() * 0.5, end[1] + plan.nozzle_diameter * angle.sin() * 0.5, end[2]]
    };
    segments.extend((0..24).map(|index| (ring(index), ring(index + 1))));
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String(plan.process.key().into())),
        ("state".into(), DslValue::String("ok".into())), ("from".into(), point(from)), ("to".into(), point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

fn selected_pair<'a>(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &'a [String]) -> Option<([&'a str; 2], usize)> {
    use semio_s_artifact_process_process3d_kit::piece_actions::{is_piece, target_object};
    use semio_s_artifact_process_process3d_model::snapshot::piece_producer;
    let mut pieces = selected.iter().map(|id| target_object(id)).filter(|id| is_piece(snapshot, id));
    let first = pieces.next()?;
    let second = pieces.find(|id| *id != first)?;
    if pieces.any(|id| id != first && id != second) { return None; }
    let inputs = [first, second];
    let producers = inputs.into_iter().filter_map(|input| {
        let (id, _) = piece_producer(input)?;
        snapshot.step_payloads.iter().position(|step| step.id == id).map(|index| index + 1)
    }).max().unwrap_or(0);
    let len = snapshot.step_payloads.len();
    Some((inputs, cursor.unwrap_or(len).min(len).max(producers)))
}

/// ⚡️ Resolves the selected weld pair at the same replay cursor in pointer preview and commit.
pub fn selected_spot_weld(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure)
    -> Option<(String, ProcessMeasure, semio_s_artifact_process_process3d_inferences::SpotJoint)> {
    let (inputs, cursor) = selected_pair(snapshot, cursor, selected)?;
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
    semio_s_artifact_process_process3d_inferences::preview_spot_weld_at(&scene, cursor, inputs, measure).ok()
}

/// 🔩️ Resolves the selected bores and persists their lower and upper revision order.
pub fn selected_blind_rivet<'a>(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &'a [String], mut measure: ProcessMeasure)
    -> Option<(String, ProcessMeasure, semio_s_artifact_process_process3d_inferences::blind_rivet::BlindRivetPlan<'a>)> {
    let (inputs, cursor) = selected_pair(snapshot, cursor, selected)?;
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
    let tool = semio_s_artifact_process_process3d_inferences::blind_rivet::tool_from_measure(&measure)?;
    let (plan, snapped) = semio_s_artifact_process_process3d_inferences::blind_rivet_preview_at(&scene, cursor, inputs, tool, measure.pose()?).ok()?;
    let ProcessMeasure::BlindRivet { lower_input, pose, .. } = &mut measure else { return None };
    *pose = snapped;
    *lower_input = plan.members[0].into();
    Some((plan.members[1].into(), measure, plan))
}

/// 🔵 Shows the hollow sleeve, both bearing heads and the one-sided setting nose.
pub fn blind_rivet_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::blind_rivet::BlindRivetPlan<'_>, state: &str) -> String {
    use semio_s_artifact_process_process3d_inferences::blind_rivet::RivetSection;
    let [x, y] = plan.center;
    let lumen = RivetSection { z: [plan.blind_upset.z[0], plan.factory_head.z[1]], radius: [plan.lumen_radius; 2] };
    let sections = [plan.blind_upset, plan.shank, plan.factory_head, lumen, plan.nose];
    let ring = |radius: f64, z: f64, index: u32| {
        let angle = std::f64::consts::TAU * f64::from(index) / 16.0;
        [x + radius * angle.cos(), y + radius * angle.sin(), z]
    };
    let mut segments = Vec::new();
    for section in sections {
        let [bottom, top] = section.z;
        let [r0, r1] = section.radius;
        for (z, radius) in [(bottom, r0), (top, r1)] {
            segments.extend((0..16).map(|i| (ring(radius, z, i), ring(radius, z, i + 1))));
        }
        segments.extend((0..16).step_by(4).map(|i| (ring(r0, bottom, i), ring(r1, top, i))));
    }
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("blindRivet".into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(from)), ("to".into(), point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🗜️ Shows the opposed electrodes, their throat and the bounded weld nugget.
pub fn spot_weld_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::SpotJoint, state: &str) -> String {
    let [lower, upper] = plan.electrode_centers;
    let [x, y] = plan.axis;
    let extension = plan.electrode_radius;
    let end = [lower[2] - extension, upper[2] + extension];
    let back = x - plan.throat_reach;
    let mut segments = vec![
        ([x, y, end[0]], [back, y, end[0]]),
        ([back, y, end[0]], [back, y, end[1]]),
        ([back, y, end[1]], [x, y, end[1]]),
        ([x, y, end[0]], lower),
        ([x, y, end[1]], upper),
        ([x, y, plan.nugget_span[0]], [x, y, plan.nugget_span[1]]),
    ];
    let ring = |radius: f64, z: f64, index: u32| {
        let angle = std::f64::consts::TAU * f64::from(index) / 24.0;
        [x + radius * angle.cos(), y + radius * angle.sin(), z]
    };
    for (radius, z) in [(plan.electrode_radius, lower[2]), (plan.electrode_radius, upper[2]),
        (plan.nugget_radius, plan.nugget_span[0]), (plan.nugget_radius, plan.nugget_span[1])] {
        segments.extend((0..24).map(|index| (ring(radius, z, index), ring(radius, z, index + 1))));
    }
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("spotWeld".into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(from)), ("to".into(), point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 🪚️ Fits the fence line to the chosen revision at the window's current replay cursor.
pub fn selected_dado(
    snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure, position: [f64;3],
) -> Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::dado::DadoPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene = process_working_scene_from_snapshot(snapshot);
    let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer = piece_producer(&input).and_then(|(id,_)| scene.steps.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
    let cursor = cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::dado_placement_at(&scene,cursor,&input,measure,position).ok()
}

#[path = "🪚️rip-preview/🦀️.rs"]
mod rip_preview;

/// 🪚️ Fits one table rip to the selected certified live member.
pub fn selected_table_rip(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::table_rip::RipPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::table_rip_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the blade, knife, guard and fence certified by the planner.
pub fn table_rip_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::table_rip::RipPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    let ProcessMeasure::TableRip {radius,kerf,..}=measure else{return None};
    let segments=rip_preview::rip_preview(plan,*radius,*kerf)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

#[path = "💎️wire-preview/🦀️.rs"]
mod wire_preview;

/// 💎️ Fits one full wire rig to the selected live concrete member.
pub fn selected_diamond_wire(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::diamond_wire::DiamondWirePlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::diamond_wire_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes tangent strands, sheaves, motor and physical clearance envelopes.
pub fn diamond_wire_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::diamond_wire::DiamondWirePlan,state:&str)->Option<String> {
    let segments=wire_preview::diamond_wire_preview_segments(plan.rig,plan)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

#[path = "🪚️cold-preview/🦀️.rs"]
mod cold_preview;

/// 🪚️ Fits the installed pivoting saw to the selected live bar.
pub fn selected_cold_saw(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::cold_saw::ColdSawPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::cold_saw_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the pivoting blade and separate safeguarded machine bounds.
pub fn cold_saw_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::cold_saw::ColdSawPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    let ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,..}=measure else{return None;};
    let segments=cold_preview::cold_saw_preview_segments(plan,*blade_radius,*kerf)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

#[path = "🪚️sliding-miter-preview/🦀️.rs"]
mod sliding_miter_preview;

/// 🪚️ Fits the selected live timber at the explicitly configured miter angle.
pub fn selected_sliding_miter(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3],angle:f64)->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::sliding_miter::MiterPlan)>{
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 semio_s_artifact_process_process3d_inferences::sliding_miter_placement_at(&scene,cursor,&input,measure,position,angle).ok()
}
/// 🖼️ Encodes blade stations and physical fixture motion bounds.
pub fn sliding_miter_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::sliding_miter::MiterPlan,measure:&ProcessMeasure,state:&str)->Option<String>{
 use semio_s_artifact_process_process3d_inferences::sliding_miter::{MiterCut,MiterTool};
 let ProcessMeasure::SlidingMiter {radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,clamp_size,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,station,fence,angle,feed}=measure else{return None};
 let tool=MiterTool{radius:*radius,kerf:*kerf,max_cut_depth:*max_cut_depth,max_cut_width:*max_cut_width,max_miter_angle:*max_miter_angle,slide_travel:*slide_travel,arm_length:*arm_length,pivot_height:*pivot_height,lower_angle:*lower_angle,raise_angle:*raise_angle,min_clamp:*min_clamp,min_offcut:*min_offcut,blade_clearance:*blade_clearance,guard_thickness:*guard_thickness,guard_clearance:*guard_clearance,fence_thickness:*fence_thickness,fence_height:*fence_height,clamp_size:*clamp_size,arm_width:*arm_width,bed_length:*bed_length,bed_width:*bed_width,slot_length:*slot_length,slot_width:*slot_width,slot_clearance:*slot_clearance,fence_opening:*fence_opening,feed_start:feed[0],feed_end:feed[1]};let cut=MiterCut{station:*station,fence:*fence,angle:*angle};
 let segments=sliding_miter_preview::miter_preview(plan,tool,cut)?;let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let objects=segments.into_iter().map(|segment|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to))])).collect();
 Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

#[path = "🪛️.rs"]
mod pocket_jig_preview;

/// 📍️ Fits the jig to the selected certified timber at the insertion prefix.
pub fn selected_pocket_jig(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure, position: [f64; 3]) -> Option<(ProcessMeasure, semio_s_artifact_process_process3d_inferences::pocket_jig::PocketJigPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, process_working_scene_from_snapshot};
    let scene = process_working_scene_from_snapshot(snapshot);
    let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected);
    let producer = piece_producer(&input).and_then(|(id, _)| scene.steps.iter().position(|step| step.id == id)).map_or(0, |i| i + 1);
    let cursor = cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::pocket_jig_placement_at(&scene, cursor, &input, measure, position).ok()
}

/// 🖼️ Encodes the certified stepped bit, guide, collar and pressure pads.
pub fn pocket_jig_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::pocket_jig::PocketJigPlan, state: &str) -> String {
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = pocket_jig_preview::pocket_jig_ghost_lines(plan).into_iter().map(|line| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String(line.role.into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(line.from)), ("to".into(), point(line.to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

#[path = "🛢️planer-preview/🦀️.rs"]
mod planer_preview;

/// 🪵️ Fits the installed planer to the selected timber face and retained replay prefix.
pub fn selected_drum_planer(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure, position: [f64; 3])
    -> Option<(ProcessMeasure, semio_s_artifact_process_process3d_inferences::planer::PlanerPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, process_working_scene_from_snapshot};
    let scene = process_working_scene_from_snapshot(snapshot);
    let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected);
    let producer = piece_producer(&input).and_then(|(id, _)| scene.steps.iter().position(|step| step.id == id)).map_or(0, |i| i + 1);
    let cursor = cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::drum_planer_placement_at(&scene, cursor, &input, measure, position).ok()
}

/// 🖼️ Encodes the cutter and the fitted planer support fixtures.
pub fn drum_planer_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::planer::PlanerPlan, measure: &ProcessMeasure, state: &str) -> Option<String> {
    let segments = planer_preview::drum_planer_preview_segments(plan, matches!(measure, ProcessMeasure::ThicknesserPass { .. }))?;
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = segments.into_iter().map(|segment| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String(segment.role.into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(segment.from)), ("to".into(), point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

#[path = "🪵️orbital-preview/🦀️.rs"]
mod orbital_preview;

/// 🪵️ Fits a hold-bearing candidate to the selected timber revision.
pub fn selected_orbital_sand(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::orbital::finish::PreparedSurface)> {
    if selected.len()!=1 {return None;}
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::orbital_sand_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes modeled coverage and orbital motion from the admitted normalized plan.
pub fn orbital_sand_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::orbital::finish::PreparedSurface,state:&str)->Option<String> {
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let segments=orbital_preview::orbital_preview(plan)?;let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

/// 🧱️ Fits only an explicitly authored panel fixture to the selected revision.
pub fn selected_wall_saw_panel(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::wall_saw::WallSawPlan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
 let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 semio_s_artifact_process_process3d_inferences::wall_saw_panel_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🖼️ Encodes conservative swept boxes and supports from the admitted panel plan.
pub fn wall_saw_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::wall_saw::WallSawPlan,state:&str)->String {
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 for (role,bounds) in [("blade",plan.wheel),("guard",plan.guard),("rail",plan.rail),("carriage",plan.carriage),("spindle",plan.spindle),("bracket",plan.brackets[0]),("bracket",plan.brackets[1]),("support",plan.supports[0]),("support",plan.supports[1])] {
  for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))]));}}}
 }
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 💎️ Resolves the selected certified concrete and explicitly authored supports at the replay cursor.
pub fn selected_diamond_power(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::diamond_power::DiamondPowerPlan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 semio_s_artifact_process_process3d_inferences::diamond_power_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🖼️ Encodes the admitted blade, guard, chassis and handle sweep bounds.
pub fn diamond_power_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::diamond_power::DiamondPowerPlan,state:&str)->String {
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 for (role,bounds) in [("blade",plan.blade_sweep),("guard",plan.guard_sweep),("head",plan.head_sweep),("handle",plan.handle_sweep)] {
  for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))]));}}}
 }
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

#[path = "📦️.rs"]
mod palletizer_preview;
/// 🧤️ Encodes admitted jaws, loaded route and destination.
pub fn palletizer_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::palletizer::PalletizerPlan,state:&str)->String{let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let objects=palletizer_preview::palletizer_gesture(plan).into_iter().map(|line|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(line.role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(line.from)),("to".into(),point(line.to))])).collect();semio_framework_pack_json::to_json_string(&DslValue::Array(objects))}

/// ⚙️ Resolves the selected steel piece at the live replay cursor.
pub fn selected_angle_grinder(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::angle_grinder::GrinderPlan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 semio_s_artifact_process_process3d_inferences::angle_grinder_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// ⚙️ Draws exact wheel circles and conservative swept guard, spindle, body, handle and virtual clamp.
pub fn angle_grinder_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::angle_grinder::GrinderPlan,radius:f64,state:&str)->String {
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|c:[f64;3],angle:f64|[c[0],c[1]+radius*angle.cos(),c[2]+radius*angle.sin()];
 for center in plan.centers {for i in 0..32 {let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment("wheel",circle(center,a),circle(center,b));}}
 for angle in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5] {segment("wheel",circle(plan.centers[0],angle),circle(plan.centers[1],angle));}
 for (role,bounds) in [("guard",plan.guard),("spindle",plan.spindle),("body",plan.body),("handle",plan.handle),("virtual-clamp",plan.clamp)] {for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🔩️ Resolves the selected live through-pilot and fixture at the insertion cursor.
pub fn selected_pillar_counterbore(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],mut measure:ProcessMeasure,position:[f64;3],fixture:&[[[f64;3];2];2])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::pillar_counterbore::Plan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 let ProcessMeasure::PillarCounterbore{table_min,table_max,clamp_min,clamp_max,..}=&mut measure else{return None};*table_min=fixture[0][0];*table_max=fixture[0][1];*clamp_min=fixture[1][0];*clamp_max=fixture[1][1];
 semio_s_artifact_process_process3d_inferences::pillar_counterbore_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🛠️ Draws the exact cutter and pilot radii, plus the conservative spindle and fixture envelopes.
pub fn pillar_counterbore_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::pillar_counterbore::Plan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::PillarCounterbore{diameter,pilot_radius,pilot_length,station,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|r:f64,z:f64,a:f64|[station[0]+r*a.cos(),station[1]+r*a.sin(),z];
 for (role,r,levels) in [("cutter",*diameter*0.5,[station[2],plan.floor]),("pilot",*pilot_radius,[plan.floor,plan.floor-*pilot_length])] {for z in levels {for i in 0..32 {let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment(role,circle(r,z,a),circle(r,z,b));}}for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5]{segment(role,circle(r,levels[0],a),circle(r,levels[1],a));}}
 for (role,bounds) in [("spindle",plan.head),("table",[*table_min,*table_max]),("clamp",[*clamp_min,*clamp_max])] {for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🪵️ Resolves the selected certified timber at the insertion cursor with explicit virtual fixtures.
pub fn selected_hollow_chisel_mortise(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],mut measure:ProcessMeasure,position:[f64;3],fixture:&[[[f64;3];2];3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::hollow_chisel_mortiser::MortisePlan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 let ProcessMeasure::HollowChiselMortise{table_min,table_max,fence_min,fence_max,clamp_min,clamp_max,..}=&mut measure else{return None};*table_min=fixture[0][0];*table_max=fixture[0][1];*fence_min=fixture[1][0];*fence_max=fixture[1][1];*clamp_min=fixture[2][0];*clamp_max=fixture[2][1];
 semio_s_artifact_process_process3d_inferences::hollow_chisel_mortise_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🛠️ Draws indexed hollow-chisel and auger geometry with virtual fixture and head bounds.
pub fn hollow_chisel_mortise_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::hollow_chisel_mortiser::MortisePlan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::HollowChiselMortise{chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,datum,table_min,table_max,fence_min,fence_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let first=plan.first_center;let last=first+plan.index_step*(plan.plunges-1) as f64;
 for x in [first,last] {for (role,size) in [("chisel-outer",*chisel_side),("chisel-inner",*chisel_inner)] {let r=size*0.5;for z in [datum[2],datum[2]+*chisel_length] {let p=[[x-r,datum[1]-r,z],[x+r,datum[1]-r,z],[x+r,datum[1]+r,z],[x-r,datum[1]+r,z]];for i in 0..4{segment(role,p[i],p[(i+1)%4]);}}for dx in [-r,r]{for dy in [-r,r]{segment(role,[x+dx,datum[1]+dy,datum[2]],[x+dx,datum[1]+dy,datum[2]+*chisel_length]);}}}let r=*auger_diameter*0.5;for z in [datum[2]+*pilot_inset+*tip_height,datum[2]+*pilot_inset+*auger_length] {for i in 0..24 {let a=std::f64::consts::TAU*(i as f64)/24.0;let b=std::f64::consts::TAU*((i+1) as f64)/24.0;segment("auger",[x+r*a.cos(),datum[1]+r*a.sin(),z],[x+r*b.cos(),datum[1]+r*b.sin(),z]);}}for i in 0..8{let a=std::f64::consts::TAU*(i as f64)/8.0;segment("auger-tip",[x,datum[1],datum[2]+*pilot_inset],[x+r*a.cos(),datum[1]+r*a.sin(),datum[2]+*pilot_inset+*tip_height]);}}
 for (role,bounds) in [("head-sweep",plan.head_sweep),("virtual-table",[*table_min,*table_max]),("virtual-fence",[*fence_min,*fence_max]),("virtual-clamp",[*clamp_min,*clamp_max])] {for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🪛️ Resolves the selected replay-certified blind pilot and authored virtual fixtures.
pub fn selected_wood_screw_gun(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],mut measure:ProcessMeasure,position:[f64;3],fixture:&[[[f64;3];2];2])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::wood_screw_gun::Plan)> {
 if selected.len()!=1{return None;}use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 let ProcessMeasure::ScrewGunDrive{table_min,table_max,clamp_min,clamp_max,..}=&mut measure else{return None};*table_min=fixture[0][0];*table_max=fixture[0][1];*clamp_min=fixture[1][0];*clamp_max=fixture[1][1];semio_s_artifact_process_process3d_inferences::wood_screw_gun_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🛠️ Draws the idealized screw/head/socket and conservative swept driver and virtual fixture bounds.
pub fn wood_screw_gun_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::wood_screw_gun::Plan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::ScrewGunDrive{shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,datum,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|r:f64,z:f64,a:f64|[datum[0]+r*a.cos(),datum[1]+r*a.sin(),z];let levels=[("head",*head_radius,datum[2]),("head",*shaft_radius,datum[2]-*head_depth),("shaft",*shaft_radius,datum[2]-*length+*tip_length),("socket",*socket_radius,datum[2]),("socket",*socket_radius,datum[2]-*socket_depth)];for(role,r,z)in levels{for i in 0..32{let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment(role,circle(r,z,a),circle(r,z,b));}}for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5]{segment("head",circle(*head_radius,datum[2],a),circle(*shaft_radius,datum[2]-*head_depth,a));segment("shaft",circle(*shaft_radius,datum[2]-*head_depth,a),circle(*shaft_radius,datum[2]-*length+*tip_length,a));segment("tip",circle(*shaft_radius,datum[2]-*length+*tip_length,a),[datum[0],datum[1],plan.tip_z]);segment("socket",circle(*socket_radius,datum[2],a),circle(*socket_radius,datum[2]-*socket_depth,a));}
 for(role,bounds)in[("driver-bit-sweep",plan.bit),("driver-nose-sweep",plan.nose),("driver-body-sweep",plan.body),("driver-handle-sweep",plan.handle),("virtual-table",[*table_min,*table_max]),("virtual-clamp",[*clamp_min,*clamp_max])]{for axis in 0..3{for a in 0..2{for b in 0..2{let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}


/// 🔨️ Shows the driven nail, tool swept bounds and declared virtual fixtures.
pub fn nail_gun_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::wood_nail_gun_contact::Plan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::NailGunContact {radius,length,tip_length,head_radius,head_height,datum,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|r:f64,z:f64,a:f64|[datum[0]+r*a.cos(),datum[1]+r*a.sin(),z];
 let shaft_bottom=datum[2]-length+tip_length;
 for (role,r,z) in [("nail-shaft",*radius,datum[2]),("nail-shaft",*radius,shaft_bottom),("nail-head",*head_radius,datum[2]),("nail-head",*head_radius,datum[2]+head_height)] {
  for i in 0..32 {let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment(role,circle(r,z,a),circle(r,z,b));}
 }
 for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5] {
  segment("nail-shaft",circle(*radius,datum[2],a),circle(*radius,shaft_bottom,a));
  segment("nail-tip",circle(*radius,shaft_bottom,a),[datum[0],datum[1],plan.tip]);
  segment("nail-head",circle(*head_radius,datum[2],a),circle(*head_radius,datum[2]+head_height,a));
 }
 for(role,bounds) in [("nose-sweep",plan.envelopes[0]),("body-sweep",plan.envelopes[1]),("handle-sweep",plan.envelopes[2]),("magazine-sweep",plan.envelopes[3]),("virtual-table",[*table_min,*table_max]),("virtual-clamp",[*clamp_min,*clamp_max])] {
  for axis in 0..3 {for a in 0..2 {for b in 0..2 {
   let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);
  }}}
 }
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}


/// 🧱️ Draws the depth-stopped bore and conservative percussion-tool and fixture envelopes.
pub fn rotary_hammer_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::rotary_hammer::Plan,measure:&ProcessMeasure,state:&str)->String{
 let ProcessMeasure::RotaryHammerAnchorBore{datum,radius,tip_length,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|z:f64,a:f64|[datum[0]+radius*a.cos(),datum[1]+radius*a.sin(),z];let shoulder=plan.tip+tip_length;
 for z in [datum[2],shoulder]{for i in 0..32{let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment("bore",circle(z,a),circle(z,b));}}
 for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5]{segment("bore",circle(datum[2],a),circle(shoulder,a));segment("bit-tip",circle(shoulder,a),[datum[0],datum[1],plan.tip]);}
 for(role,bounds) in [("bit-sweep",plan.envelopes[0]),("collar-sweep",plan.envelopes[1]),("guard-sweep",plan.envelopes[2]),("body-sweep",plan.envelopes[3]),("virtual-table",[*table_min,*table_max]),("virtual-clamp",[*clamp_min,*clamp_max])] {for axis in 0..3{for a in 0..2{for b in 0..2{let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

#[path = "🪚️circular-preview/🦀️.rs"]
mod circular_preview;

/// 🪚️ Fits the portable saw to the selected timber.
pub fn selected_circular(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::circular::CircularPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::circular_crosscut_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the tilted blade, shoe and modeled upper cover.
pub fn circular_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::circular::CircularPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    use semio_s_artifact_process_process3d_inferences::circular::CircularTool;
    let ProcessMeasure::CircularCrosscut {radius,kerf,exposure,tilt,travel,min_side,shoe_length,shoe_width,shoe_thickness,slot_length,slot_width,guard_thickness,guard_start_z,guard_half_width,motor_size,motor_offset,min_shoe_bearing,feed,..}=measure else{return None;};
    let tool=CircularTool {radius:*radius,kerf:*kerf,exposure:*exposure,tilt:*tilt,travel:*travel,min_side:*min_side,shoe_length:*shoe_length,shoe_width:*shoe_width,shoe_thickness:*shoe_thickness,slot_length:*slot_length,slot_width:*slot_width,guard_thickness:*guard_thickness,guard_start_z:*guard_start_z,guard_half_width:*guard_half_width,motor_size:*motor_size,motor_offset:*motor_offset,min_shoe_bearing:*min_shoe_bearing};
    let segments=circular_preview::circular_preview_segments(plan,tool,*feed)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

#[path = "⛓️chain-preview/🦀️.rs"]
mod chain_preview;

/// ⛓️ Fits the physical chain and housing against the selected live revision.
pub fn selected_chain_crosscut(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::chain_bar::ChainPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::chain_crosscut_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the actual guide, chassis and their clearance envelopes.
pub fn chain_crosscut_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::chain_bar::ChainPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    use semio_s_artifact_process_process3d_inferences::chain_bar::{ChainFamily,ChainTool};
    use semio_s_artifact_process_process3d_model::snapshot::ChainBarFamily;
    let ProcessMeasure::ChainBarCrosscut {family,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,station,feed}=measure else{return None;};
    let family=match family {ChainBarFamily::Timber=>ChainFamily::Timber,ChainBarFamily::DiamondConcrete=>ChainFamily::Diamond};
    let tool=ChainTool {family,kerf:*kerf,bar_length:*bar_length,max_cut_depth:*max_cut_depth,bar_width:*bar_width,nose_radius:*nose_radius,upper_clearance:*upper_clearance,lower_clearance:*lower_clearance,housing:*housing,handle:*handle};
    let segments=chain_preview::chain_saw_preview_segments(plan,tool,*station,*feed)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

/// 🪚️ Fits the selected live bar at the window replay cursor.
pub fn selected_horizontal_band(
    snapshot: &Process3dSnapshot,cursor: Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3],
) -> Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::horizontal_band::MetalBandsawPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::horizontal_band_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 📏️ Shows the descending band at approach and completion, and its swept slit.
pub fn horizontal_band_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::horizontal_band::MetalBandsawPlan,blade_width:f64,state:&str)->String {
    let [min,max]=plan.swept_bounds;
    let blade=|z:f64| [[min[0],min[1],z],[max[0],min[1],z],[max[0],max[1],z],[min[0],max[1],z]];
    let mut segments=Vec::new();
    for z in [max[2]-blade_width,max[2],min[2],min[2]+blade_width] {
        let corners=blade(z);
        for i in 0..4 {segments.push((corners[i],corners[(i+1)%4]));}
    }
    for i in 0..4 {
        let lo=blade(min[2])[i]; let hi=blade(max[2])[i];segments.push((lo,hi));
    }
    for piece in plan.pieces {
        let [lo,hi]=piece;
        let x=if hi[0]==min[0] {hi[0]} else {lo[0]};
        let corners=[[x,lo[1],lo[2]],[x,hi[1],lo[2]],[x,hi[1],hi[2]],[x,lo[1],hi[2]]];
        for i in 0..4 {segments.push((corners[i],corners[(i+1)%4]));}
    }
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|(from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("horizontalBandCrosscut".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🪚️ Shows both blade stations, the swept silhouette and its stopped surface opening.
pub fn plunge_groove_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::plunge_groove::PlungePlan, tool: semio_s_artifact_process_process3d_inferences::plunge_groove::PlungeTool, state: &str) -> String {
    let [start,end]=plan.centers;
    let dx=end[0]-start[0]; let dy=end[1]-start[1]; let length=dx.hypot(dy);
    let tangent=[dx/length,dy/length]; let normal=[-tangent[1],tangent[0]];
    let wheel=|center:[f64;3],side:f64,phase:u32| {
        let angle=std::f64::consts::TAU*f64::from(phase)/24.0;
        [center[0]+tangent[0]*tool.radius*angle.cos()+normal[0]*side,
         center[1]+tangent[1]*tool.radius*angle.cos()+normal[1]*side,center[2]+tool.radius*angle.sin()]
    };
    let mut segments=Vec::new();
    for center in [start,end] {
        for side in [-tool.kerf/2.0,tool.kerf/2.0] {
            segments.extend((0..24).map(|i|(wheel(center,side,i),wheel(center,side,i+1))));
        }
        for i in (0..24).step_by(6) { segments.push((wheel(center,-tool.kerf/2.0,i),wheel(center,tool.kerf/2.0,i))); }
    }
    for side in [-tool.kerf/2.0,tool.kerf/2.0] {
        for phase in [6,18] { segments.push((wheel(start,side,phase),wheel(end,side,phase))); }
    }
    let top=start[2]-tool.radius+tool.depth;
    for i in 0..4 {
        let a=plan.footprint[i]; let b=plan.footprint[(i+1)%4];
        segments.push(([a[0],a[1],top],[b[0],b[1],top]));
    }
    let point=|p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|(from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("plungeGroove".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🛤️ Shows the circular cutter at both ends of its motion and the resulting underside groove.
pub fn dado_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::dado::DadoPlan, radius: f64, state: &str) -> String {
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let segment = |from,to| DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("dadoStack".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ]);
    let [min,max] = plan.groove;
    let wheel = |center:[f64;3],side:f64,phase:u32| {
        let angle = std::f64::consts::TAU * f64::from(phase)/24.0;
        [center[0]+radius*angle.cos(),side,center[2]+radius*angle.sin()]
    };
    let mut objects = Vec::new();
    for center in plan.blade_centers {
        for side in [min[1],max[1]] {
            objects.extend((0..24).map(|phase|segment(wheel(center,side,phase),wheel(center,side,phase+1))));
        }
    }
    for y in [min[1],max[1]] {
        for z in [min[2],max[2]] { objects.push(segment([min[0],y,z],[max[0],y,z])); }
    }
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🧱️ Shows both disc rims at both feed endpoints and the conservative housing sweeps.
pub fn wall_chaser_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::wall_chaser::ChaserPlan,length:f64,radius:f64,kerf:f64,state:&str)->String {
 let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let mut segments=Vec::new();
 for [x,y,z] in plan.wheel_centers {for end in [0.0,length] {for face in [-kerf*0.5,kerf*0.5] {let ring=|i:u32|{let a=std::f64::consts::TAU*f64::from(i)/24.0;[x+end+radius*a.cos(),y+face,z+radius*a.sin()]};segments.extend((0..24).map(|i|("chaserDisc",ring(i),ring(i+1))));}}}
 let edges=[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];
 for (role,[min,max]) in [("chaserShoeSweep",plan.shoes[0]),("chaserShoeSweep",plan.shoes[1]),("chaserGuardSweep",plan.guard),("chaserMotorSweep",plan.motor),("chaserDustSweep",plan.dust)] {let corner=|at:usize|std::array::from_fn(|axis|if at&(1<<axis)==0{min[axis]}else{max[axis]});segments.extend(edges.map(|(a,b)|(role,corner(a),corner(b))));}
 let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))])).collect();semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
/// 🌫️ Shows the nozzle's metered fan at both endpoints, footprint and swept head.
pub fn curing_compound_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::curing_compound::SprayPlan,state:&str)->String {
 let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let mut segments=Vec::new();let [[x0,y0],[x1,y1]]=plan.footprint;let z=plan.stock[1][2];let corners=[[x0,y0,z],[x1,y0,z],[x1,y1,z],[x0,y1,z]];
 for i in 0..4 {segments.push(("sprayFootprint",corners[i],corners[(i+1)%4]));}for (head,low,high) in [(plan.start,corners[0],corners[1]),(plan.finish,corners[3],corners[2])] {segments.push(("sprayFan",head,low));segments.push(("sprayFan",head,high));}segments.push(("sprayFeed",plan.start,plan.finish));
 let [min,max]=plan.equipment_envelope;let edges=[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];let corner=|at:usize|std::array::from_fn(|axis|if at&(1<<axis)==0{min[axis]}else{max[axis]});segments.extend(edges.map(|(a,b)|("sprayHeadSweep",corner(a),corner(b))));
 let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))])).collect();semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
#[path = "🌀️cnc.rs"]
mod cnc_slot_preview;
pub use cnc_slot_preview::cnc_router_slot_ghost_json;
/// 🛞️ Displays the blade and conservative wheeled, guarded motor sweeps.
pub fn floor_saw_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::floor_saw::FloorSawPlan,radius:f64,wheel_radius:f64,state:&str)->String{let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let mut segments=Vec::new();let by=(plan.blade[0][1]+plan.blade[1][1])*0.5;let bz=plan.blade[0][2]+radius;for x in plan.feed {let ring=|i:u32|{let a=std::f64::consts::TAU*f64::from(i)/24.0;[x+radius*a.cos(),by,bz+radius*a.sin()]};segments.extend((0..24).map(|i|("floorBlade",ring(i),ring(i+1))));}for [min,max] in plan.wheels {let y=(min[1]+max[1])*0.5;let z=min[2]+wheel_radius;for x in [min[0]+wheel_radius,max[0]-wheel_radius]{let ring=|i:u32|{let a=std::f64::consts::TAU*f64::from(i)/24.0;[x+wheel_radius*a.cos(),y,z+wheel_radius*a.sin()]};segments.extend((0..24).map(|i|("floorWheel",ring(i),ring(i+1))));}}let edges=[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];for (role,[min,max]) in [("floorBladeSweep",plan.blade),("floorGuardSweep",plan.guard),("floorAxleSweep",plan.axle),("floorMotorSweep",plan.motor),("floorWheelSweep",plan.wheels[0]),("floorWheelSweep",plan.wheels[1]),("floorWheelSweep",plan.wheels[2]),("floorWheelSweep",plan.wheels[3])]{let corner=|at:usize|std::array::from_fn(|axis|if at&(1<<axis)==0{min[axis]}else{max[axis]});segments.extend(edges.map(|(a,b)|(role,corner(a),corner(b))));}let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))])).collect();semio_framework_pack_json::to_json_string(&DslValue::Array(objects))}
/// 🌙️ Shows both wheel limits, the admitted crescent chord, the fence and the drive guard.
pub fn biscuit_joiner_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::biscuit_joiner::Plan, state: &str) -> String {
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let mut segments = Vec::new();
    let radius = (plan.wheel[1][0]-plan.wheel[0][0])*0.5;
    for center in [plan.retract,plan.cut] {
        let ring = |i:u32,z| {
            let angle = std::f64::consts::TAU * f64::from(i) / 24.0;
            [center[0]+radius*angle.cos(),center[1]+radius*angle.sin(),z]
        };
        for z in [plan.wheel[0][2],plan.wheel[1][2]] {
            segments.extend((0..24).map(|i|("biscuitWheel",ring(i,z),ring(i+1,z))));
        }
    }
    let edges = [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];
    for (role,[min,max]) in [("biscuitGuard",plan.guard),("biscuitFence",plan.fence)] {
        let corner=|at:usize| std::array::from_fn(|axis| if at&(1<<axis)==0{min[axis]}else{max[axis]});
        segments.extend(edges.map(|(a,b)|(role,corner(a),corner(b))));
    }
    segments.push(("biscuitFeed",plan.retract,plan.cut));
    let y=plan.guard[1][1];
    let [a,b]=plan.chord;
    segments.push(("biscuitChord",[a,y,plan.cut[2]],[b,y,plan.cut[2]]));
    let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 💠 Shows the Forstner rim, center spur and chuck at the admitted depth stop.
pub fn forstner_bore_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::forstner_bore::Plan, state: &str) -> String {
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let mut segments = Vec::new();
    for (role, part) in [("forstnerRim",plan.bore), ("forstnerSpur",plan.spur), ("forstnerChuck",plan.chuck)] {
        let ring = |i:u32,z| {
            let angle = std::f64::consts::TAU * f64::from(i) / 24.0;
            [part.axis[0]+part.radius*angle.cos(),part.axis[1]+part.radius*angle.sin(),z]
        };
        segments.extend((0..24).map(|i|(role, ring(i,part.top),ring(i+1,part.top))));
        if role=="forstnerSpur" {
            segments.extend((0..24).step_by(6).map(|i|(role,ring(i,part.top),[part.axis[0],part.axis[1],part.bottom])));
        } else {
            segments.extend((0..24).map(|i|(role,ring(i,part.bottom),ring(i+1,part.bottom))));
            segments.extend((0..24).step_by(6).map(|i|(role,ring(i,part.top),ring(i,part.bottom))));
        }
    }
    let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🌀️ Shows the full-diameter shaft and its conical tip at the accepted feed.
pub fn twist_drill_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::twist_drill::TwistDrillPlan, state: &str) -> String {
    let [x,y,_] = plan.entry;
    let ring = |i:u32,z| {
        let angle = std::f64::consts::TAU * f64::from(i) / 24.0;
        [x+plan.radius*angle.cos(),y+plan.radius*angle.sin(),z]
    };
    let mut segments = Vec::new();
    for level in [plan.shoulder_z,plan.flute_top_z] {
        segments.extend((0..24).map(|i|(ring(i,level),ring(i+1,level))));
    }
    for i in (0..24).step_by(6) {
        let shoulder = ring(i,plan.shoulder_z);
        segments.push((ring(i,plan.flute_top_z),shoulder));
        segments.push((shoulder,[x,y,plan.tip_z]));
    }
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = segments.into_iter().map(|(from,to)| DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("twistDrill".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🕳️ Displays the hollow cutter walls and their verified through-stock travel.
pub fn annular_drill_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::annular_drilling::AnnularDrillPlan, state: &str) -> String {
    let levels = [plan.stock[0][2], plan.stock[1][2]];
    let at = |radius: f64, index: u32, z| {
        let angle = std::f64::consts::TAU * f64::from(index) / 32.0;
        [plan.center[0] + radius * angle.cos(), plan.center[1] + radius * angle.sin(), z]
    };
    let mut segments = Vec::new();
    for radius in [plan.inner_radius, plan.outer_radius] {
        for z in levels {
            segments.extend((0..32).map(|index| (at(radius, index, z), at(radius, index + 1, z))));
        }
        segments.extend((0..32).step_by(8).map(|index| (at(radius, index, levels[0]), at(radius, index, levels[1]))));
    }
    for z in levels {
        segments.extend((0..32).step_by(8).map(|index| (at(plan.inner_radius, index, z), at(plan.outer_radius, index, z))));
    }
    let coord = |point: [f64; 3]| DslValue::Array(point.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("annularDrill".into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), coord(from)), ("to".into(), coord(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 🪚️ Renders both circular kerf edges and the upright band at its current contact.
pub fn band_saw_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::band_saw::BandSawPlan, state: &str) -> String {
    let mut segments = Vec::new();
    let arc = &plan.arc;
    let point = |radius: f64, angle: f64, z: f64| [arc.center[0] + radius * angle.cos(), arc.center[1] + radius * angle.sin(), z];
    for profile in &plan.pieces {
        let origin = profile.outline[profile.arc_index];
        let start = (origin[1] - arc.center[1]).atan2(origin[0] - arc.center[0]);
        for z in plan.levels {
            for i in 0..48 { let a = start + profile.sweep_angle * f64::from(i) / 48.0; let b = start + profile.sweep_angle * f64::from(i+1) / 48.0; segments.push((point(profile.radius,a,z), point(profile.radius,b,z))); }
        }
        for angle in [start,start+profile.sweep_angle] { segments.push((point(profile.radius,angle,plan.levels[0]),point(profile.radius,angle,plan.levels[1]))); }
    }
    let end = arc.start_angle + arc.sweep_angle;
    let tip = point(arc.radius,end,plan.levels[1]);
    let tangent = [-end.sin() * arc.sweep_angle.signum(), end.cos() * arc.sweep_angle.signum()];
    let rear = [tip[0] - tangent[0] * plan.blade_width, tip[1] - tangent[1] * plan.blade_width, tip[2]];
    segments.push((tip,rear));
    segments.push(([tip[0],tip[1],plan.levels[0]],[tip[0],tip[1],plan.levels[1]]));
    segments.push(([rear[0],rear[1],plan.levels[0]],[rear[0],rear[1],plan.levels[1]]));
    let coord = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from,to)| DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("bandSawCurve".into())),("state".into(),DslValue::String(state.into())),("from".into(),coord(from)),("to".into(),coord(to))])).collect::<Vec<_>>();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 📐️ The ghost of the upcoming measure without evaluating a Boolean: the tool's own wireframe (box, cylinder, slot box, sphere), every segment stamped with the placement's `state` (`ok`, `warning`, `blocked`) the scene paints by.
pub fn preview_json(snapshot: &Process3dSnapshot, utility: &str, chosen: Option<(&str, &str)>, position: [f64; 3]) -> Option<String> {
    ghost_json(snapshot, assess_placement(snapshot, utility, chosen, position)?)
}

/// 📐️ The state-stamped ghost of an already judged placement.
pub fn ghost_json(snapshot: &Process3dSnapshot, assessment: PlacementAssessment) -> Option<String> {
    if matches!(snapshot.stock_payload.solid, WorkingSolid::ImportedMesh { .. }) {
        return None;
    }
    let state = assessment.preview.state.slug();
    let role = assessment.measure.kind_slug();
    let (segments, pose) = match assessment.measure {
        ProcessMeasure::Cut { tool, pose } => (ghost_segments(&tool), pose),
        ProcessMeasure::Attach { component, pose } => (ghost_segments(&component), pose),
        ProcessMeasure::Drill { radius, depth, pose } => (ghost_segments(&WorkingSolid::Cylinder { radius, height: depth }), pose),
        ProcessMeasure::Countersink { bore_radius, top_radius, depth, mut pose } => {
            pose.position[2] -= depth / 2.0;
            (ghost_segments(&WorkingSolid::Frustum { bottom_radius: bore_radius, top_radius, height: depth }), pose)
        }
        ProcessMeasure::RoutedPass { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } | ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::CncRouterSlotRoute { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::FloorSawCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } => return None,
        ProcessMeasure::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration_seconds, pose } => {
            let z = needle_length / 2.0 - immersion_depth;
            let mut segments: Vec<_> = ghost_segments(&WorkingSolid::Cylinder { radius: needle_radius, height: needle_length }).into_iter().map(|(mut a, mut b)| { a[2] += z; b[2] += z; (a, b) }).collect();
            if let WorkingSolid::Box { width, depth, height } = &snapshot.stock_payload.solid {
                let center = snapshot.stock_pose.position;
                let half = [width / 2.0, depth / 2.0, height / 2.0];
                let stock = [std::array::from_fn(|i| center[i] - half[i]), std::array::from_fn(|i| center[i] + half[i])];
                let needle = semio_s_artifact_process_process3d_inferences::vibration::VibrationNeedle { radius: needle_radius, length: needle_length, immersion_depth, action_radius, duration_seconds };
                if snapshot.stock_pose.angle == 0.0 && semio_s_artifact_process_process3d_inferences::vibration::resolve_vibration(needle, &pose, stock, snapshot.stock_payload.material == Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete)).is_some() {
                    let clip = |(a, b): ([f64; 3], [f64; 3])| {
                        let (mut lo, mut hi): (f64, f64) = (0.0, 1.0);
                        for axis in 0..2 {
                            let min = stock[0][axis] - pose.position[axis];
                            let max = stock[1][axis] - pose.position[axis];
                            let delta = b[axis] - a[axis];
                            if delta == 0.0 { if a[axis] < min || a[axis] > max { return None; } }
                            else {
                                let x = (min - a[axis]) / delta;
                                let y = (max - a[axis]) / delta;
                                lo = lo.max(x.min(y)); hi = hi.min(x.max(y));
                                if lo > hi { return None; }
                            }
                        }
                        Some((
                            std::array::from_fn(|i| a[i] + lo * (b[i] - a[i])),
                            std::array::from_fn(|i| a[i] + hi * (b[i] - a[i])),
                        ))
                    };
                    segments.extend(ghost_segments(&WorkingSolid::Cylinder { radius: action_radius, height: immersion_depth }).into_iter().map(|(mut a, mut b)| { a[2] -= immersion_depth / 2.0; b[2] -= immersion_depth / 2.0; (a, b) }).filter_map(clip));
                }
            }
            (segments, pose)
        }
        ProcessMeasure::ToolChange { probe_radius, flange_offset, pose, .. } => {
            let mut segments: Vec<_> = ghost_segments(&WorkingSolid::Sphere { radius: probe_radius }).into_iter().map(|(mut a, mut b)| { a[2] += probe_radius; b[2] += probe_radius; (a, b) }).collect();
            segments.push(([0.0, 0.0, probe_radius], [0.0, 0.0, probe_radius + flange_offset]));
            (segments, pose)
        }
        ProcessMeasure::WetCure { blanket_width, blanket_depth, pose, .. } => {
            let (x, y) = (blanket_width / 2.0, blanket_depth / 2.0);
            let corners = [[-x, -y, 0.0], [x, -y, 0.0], [x, y, 0.0], [-x, y, 0.0]];
            ((0..4).map(|i| (corners[i], corners[(i + 1) % 4])).collect(), pose)
        }
    };
    let point = |value: [f64; 3]| DslValue::Array(value.into_iter().map(DslValue::float).collect());
    let items: Vec<DslValue> = segments
        .into_iter()
        .map(|(from, to)| (point_at_pose(from, &pose), point_at_pose(to, &pose)))
        .filter(|(from, to)| from.iter().chain(to.iter()).all(|coordinate| coordinate.is_finite()))
        .map(|(from, to)| {
            DslValue::object([
                ("kind".into(), DslValue::String("segment".into())),
                ("role".into(), DslValue::String(role.into())),
                ("state".into(), DslValue::String(state.into())),
                ("from".into(), point(from)),
                ("to".into(), point(to)),
            ])
        })
        .collect();
    (!items.is_empty()).then(|| semio_framework_pack_json::to_json_string(&DslValue::Array(items)))
}

#[cfg(test)]
mod nail_dimensions_tests {
    use super::*;

    #[test]
    fn guarded_nail_dimensions_match_the_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/wood-nail-gun-contact.json")).unwrap();
        let nail=&fixture["nail"];
        let machine=&fixture["machine"];
        let mut measure=ProcessMeasure::NailGunContact {
            radius:nail["radius"].as_f64().unwrap(),
            length:nail["length"].as_f64().unwrap(),
            tip_length:nail["tipLength"].as_f64().unwrap(),
            head_radius:nail["headRadius"].as_f64().unwrap(),
            head_height:nail["headHeight"].as_f64().unwrap(),
            nose_radius:machine["noseRadius"].as_f64().unwrap(),
            nose_opening_radius:machine["noseOpeningRadius"].as_f64().unwrap(),
            nose_height:machine["noseHeight"].as_f64().unwrap(),
            contact_travel:machine["contactTravel"].as_f64().unwrap(),
            approach:machine["approach"].as_f64().unwrap(),
            minimum_edge:machine["minimumEdge"].as_f64().unwrap(),
            minimum_bottom_web:machine["minimumBottomWeb"].as_f64().unwrap(),
            body_size:std::array::from_fn(|i| machine["bodySize"][i].as_f64().unwrap()),
            body_offset:std::array::from_fn(|i| machine["bodyOffset"][i].as_f64().unwrap()),
            handle_size:std::array::from_fn(|i| machine["handleSize"][i].as_f64().unwrap()),
            handle_offset:std::array::from_fn(|i| machine["handleOffset"][i].as_f64().unwrap()),
            magazine_size:std::array::from_fn(|i| machine["magazineSize"][i].as_f64().unwrap()),
            magazine_offset:std::array::from_fn(|i| machine["magazineOffset"][i].as_f64().unwrap()),
            backing_input:String::new(),datum:[0.0;3],table_min:[0.0;3],table_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3],contact_depressed:false,trigger_intent:false,
        };
        assert!(valid_tool_dimensions(&measure));
        if let ProcessMeasure::NailGunContact{head_radius,nose_opening_radius,..}=&mut measure {*nose_opening_radius=*head_radius;}
        assert!(!valid_tool_dimensions(&measure));
        if let ProcessMeasure::NailGunContact{nose_opening_radius,head_radius,..}=&mut measure {*nose_opening_radius=*head_radius*2.0;}
        if let ProcessMeasure::NailGunContact{tip_length,length,..}=&mut measure {*tip_length=*length;}
        assert!(!valid_tool_dimensions(&measure));
    }
}
