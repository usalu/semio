//! 🧮️ Tree evaluation — derives the [`ProcessTree`] of a [`ProcessWorkingScene`] through the B-Rep kernel and memoizes it per piece
//! signature. A piece signature is the hash of its parent piece signature, the step that yielded it and its output index (the stock
//! signature at the root), so editing one branch re-evaluates only that branch's descendants: sibling branches, and everything before the
//! edit, are served from the memo. Schema: [`../../🌳tree/🔣️.json`](../../🌳tree/🔣️.json); design: ticket `26/12/10/PROCESS-ARTIFACT-STEP-TREE`.

use p3d_slot_boundaries::kernel_shapes::{annular_drill_tolerance,ProcessKernel,matches_open_bore,convex_prism_outline_admitted};
use super::*;
use crate::assembly_members::{horizontal_contact_height, member_placement_bounds};
use crate::blind_rivet::{BlindRivetPlan, BlindRivetTool, RivetSheet, installed_sleeve, resolve_blind_rivet, rivet_access, tool_from_measure};
use crate::spot_weld::{ContactWitness, SheetWitness, SpotWeldSettings, ThroatApproach, resolve_spot_weld};
use crate::bounds::point_in_pose;
use crate::tree::{BoundingBox, AttachmentNode, PieceNode, PieceState, ProcessTree, StepNode, StepState, TreeMeasureKind};
use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_id, piece_producer, ProfileProcess, StockMaterial};
use std::sync::Arc;
use crate::through_profile::{resolve_profile_line, ProfileLinePlan, ProfileSettings};
use crate::annular_drilling::{resolve_annular_drill, AnnularDrillPlan, AnnularDrillSettings};
use crate::band_saw::{resolve_band_saw, BandSawPlan, BandSawSettings};
use crate::press_brake::{resolve_air_bend, AirBendPlan, AirBendSettings};
use crate::shear::{resolve_shear, ShearPlan, ShearSettings};
use crate::move_member::translated_member_bounds;
use crate::dado::{dado_shape, dado_travel_is_clear};



use crate::wall_saw::{WallSawTool,WallSawPass,WallSawPlan,plan_wall_saw_panel};
use crate::sliding_miter::{MiterPlan,sliding_miter_remainders};


#[path = "../../🌳tree/🪛️pocket-jig-boundary/🦀️.rs"]
mod pocket_jig_boundary;

use crate::circular::{CircularPlan, circular_crosscut_remainders};


use crate::plunge_groove::{plunge_shape, plunge_travel_is_clear};
use semio_s_artifact_process_process3d_machine_planning::cnc_router_boundary::{certified_cnc_slot,cut_cnc_slot};
use semio_s_artifact_process_process3d_machine_planning::rotary_hammer_boundary::{certified_rotary_hammer,cut_rotary_hammer};
use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::{certified_floor_saw, certified_hollow_chisel_mortise, certified_wall_chaser, certified_pillar_counterbore, certified_angle_grinder, certified_forstner_bore, certified_biscuit_slot, certified_sliding_miter, certified_drum_planer, certified_pocket_jig, certified_orbital, certified_diamond_power, diamond_power_supports_live, certified_circular_crosscut, certified_diamond_wire, certified_table_rip, certified_chain_crosscut, certified_cold_saw, certified_horizontal_band, certified_plunge, certified_dado};
use crate::twist_drill::{DrillStop, TwistDrillPlan, TwistDrillTool, resolve_twist_drill, twist_drill_clear};
use crate::vibration::{advance_vibration, resolve_vibration, VibrationNeedle, VibrationProgress};

//#region 🔖️Memo
/// 🪪️ A witness derived only from a successfully constructed closed blind drill in certified timber.
#[derive(Clone, Copy, Debug)]
pub struct BlindPilotWitness { pub stock:[[f64;3];2],pub center:[f64;2],pub radius:f64,pub depth:f64,pub tip_depth:f64 }

/// 🧱️ One solid of the evaluation with the quantities every tree node reports.
#[derive(Clone)]
pub struct PieceRecord {
    pub membrane_coats: Vec<crate::curing_compound::MembraneCoat>,
    pub orbital_coverage: Vec<OrbitalCoverage>,
    pub handle: GeometryHandle,
    pub volume: f64,
    pub bounds: BoundingBox,
    pub curing: Option<crate::curing::ConcreteCuringState>,
    pub material: Option<StockMaterial>,
    pub certified_stock: Option<StockMaterial>,
    pub vibration: Option<VibrationProgress>,
    pub bore: Option<p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate>,
    pub blind_pilot: Option<BlindPilotWitness>,
}

/// 🪜️ What a step did to its input piece: its output pieces in order, the component an attach fused on, or why the kernel refused it.
pub struct StepResult {
    pub outputs: Vec<PieceRecord>,
    pub component: Option<PieceRecord>,
    pub failure: Option<BrepError>,
}

/// 🧠️ Recent step results by the signature of the piece they consumed combined with the step, least recently used evicted first once more
/// than `capacity` are kept. `capacity` is [`PROCESS3D_KERNEL_MEMO_CAP`], or one result per step of the scene being replayed when that is larger,
/// so a long timeline never evicts the results of its own tree.
pub struct StepMemo {
    pub results: HashMap<u64, Arc<StepResult>>,
    pub order: VecDeque<u64>,
    pub capacity: usize,
}

impl Default for StepMemo {
    fn default() -> Self {
        Self { results: HashMap::new(), order: VecDeque::new(), capacity: PROCESS3D_KERNEL_MEMO_CAP }
    }
}

impl StepMemo {
    pub fn get(&mut self, signature: u64) -> Option<Arc<StepResult>> {
        let result = Arc::clone(self.results.get(&signature)?);
        if let Some(position) = self.order.iter().position(|recent| *recent == signature) {
            self.order.remove(position);
            self.order.push_back(signature);
        }
        Some(result)
    }

    pub fn insert(&mut self, signature: u64, result: Arc<StepResult>) {
        if self.results.insert(signature, result).is_none() {
            self.order.push_back(signature);
            while self.results.len() > self.capacity {
                let oldest = self.order.pop_front().expect("every entry has a queue position");
                self.results.remove(&oldest);
            }
        }
    }

    pub fn live(&self) -> HashSet<String> {
        let records = self.results.values().flat_map(|result| result.outputs.iter().chain(result.component.iter()));
        records.map(|record| record.handle.as_str().to_owned()).collect()
    }
}

/// 🧠️ Owns the kernel and memoizes every step result per piece signature.
/// Exact export codecs can borrow the kernel and the live handles of a [`ProcessTreeReplay`] for the span of an export.
pub struct ProcessKernelReplay {
    pub kernel: Brep,
    pub tables: StepMemo,
    pub stock_signature: u64,
    pub probe_faces: Option<(u64, Vec<ProbeFace>)>,
}

impl Default for ProcessKernelReplay {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessKernelReplay {
    pub fn new() -> Self {
        Self { kernel: Brep::new(), tables: StepMemo::default(), stock_signature: 0, probe_faces: None }
    }

    /// 🔩 Immutable kernel access — `tessellate`/`volume`/`kind` take `&self`.
    pub fn kernel(&self) -> &Brep {
        &self.kernel
    }

    /// 🔩 Mutable kernel access — every CSG-producing `BrepKernel` method takes `&mut self`.
    pub fn kernel_mut(&mut self) -> &mut Brep {
        &mut self.kernel
    }

    /// 🧹️ Drops every kernel handle no memoized step result references any more.
    pub fn retire_unreferenced(&mut self) {
        let mut live = self.tables.live();
        if let Some((_, faces)) = &self.probe_faces {
            for face in faces {
                live.insert(face.handle.as_str().to_owned());
                live.extend(face.edges.iter().map(|edge| edge.as_str().to_owned()));
            }
        }
        if self.kernel.registry_len() > live.len() {
            self.kernel.retain(&live);
        }
    }
}

pub fn combine(left: u64, right: u64) -> u64 {
    let mut hasher = DefaultHasher::new();
    left.hash(&mut hasher);
    right.hash(&mut hasher);
    hasher.finish()
}

/// 🔑️ The signature of the `index`-th output of the step with signature `step_signature`.
pub fn output_signature(step_signature: u64, index: usize) -> u64 {
    combine(step_signature, index as u64)
}

/// 🔑️ The signature of the component an attach step with signature `step_signature` fuses on.
pub fn component_signature(step_signature: u64) -> u64 {
    combine(step_signature, u64::MAX)
}

/// 🧱️ Checks the material and minimum gauge of the installed cutting process.
pub fn profile_stock_supported(process: ProfileProcess, material: StockMaterial, thickness: f64) -> bool {
    match process {
        ProfileProcess::Plasma => material == StockMaterial::MildSteel,
        ProfileProcess::FiberLaser => material == StockMaterial::MildSteel && thickness >= 0.0005,
        ProfileProcess::OxyFuel => material == StockMaterial::MildSteel && thickness >= 0.005,
        ProfileProcess::AbrasiveWaterjet => matches!(material, StockMaterial::MildSteel | StockMaterial::Concrete | StockMaterial::Timber),
    }
}

pub fn certified_through_profile(stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure) -> Result<ProfileLinePlan, BrepError> {
    let ProcessMeasure::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length, path, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a through-profile pass".into()));
    };
    let (material, bounds) = stock.ok_or_else(|| BrepError::Operation("through-profile cutting requires certified aligned stock of a declared material".into()))?;
    let supported = profile_stock_supported(*process, material, bounds[1][2] - bounds[0][2]);
    let [[ox, oy], [dx, dy]] = *path;
    if [ox, oy] != [0.0; 2] { return Err(BrepError::InvalidInput("through-profile path must start at its declared pose".into())); }
    let [x, y, z] = pose.position;
    let settings = ProfileSettings { process: *process, edge_start: *edge_start, kerf: *kerf, nozzle_diameter: *nozzle_diameter,
        standoff: *standoff, max_standoff: *max_standoff, max_thickness: *max_thickness, max_length: *max_length };
    resolve_profile_line(settings, pose, [x + dx, y + dy, z], bounds, true, supported)
        .filter(|plan| plan.pieces.iter().all(|points| convex_prism_outline_admitted(points, plan.levels)))
        .ok_or_else(|| BrepError::Operation("profile exceeds nozzle, material or travel limits, or leaves an unsupported edge".into()))
}

pub fn certified_annular_drill(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<AnnularDrillPlan, BrepError> {
    let ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, required_material, pose } = measure else {
        return Err(BrepError::InvalidInput("expected an annular drill".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("annular drilling requires an aligned rectangular blank of the mounted machine's declared material".into()))?;
    let settings = AnnularDrillSettings { outer_radius: *outer_radius, wall_thickness: *wall_thickness, stroke_depth: *stroke_depth, material: *required_material };
    resolve_annular_drill(settings, pose, Some(bounds), Some(*required_material))
        .ok_or_else(|| BrepError::Operation("annular cutter cannot cross the full stock thickness with a retained core and clear stock edges".into()))
}

pub fn certified_band_saw(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<BandSawPlan, BrepError> {
    let ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, path, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a band saw contour".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("band sawing requires a certified aligned timber blank".into()))?;
    let settings = BandSawSettings { kerf: *kerf, blade_width: *blade_width, minimum_radius: *minimum_radius,
        throat_depth: *throat_depth, max_cut_height: *max_cut_height };
    resolve_band_saw(settings, path, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("contour requires adjacent stock edges, a supported blade radius, and frame clearance".into()))
}

pub fn certified_air_bend(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<AirBendPlan, BrepError> {
    let ProcessMeasure::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length, pose } = measure else {
        return Err(BrepError::InvalidInput("expected an air bend".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("air bending requires a certified aligned mild steel sheet".into()))?;
    let settings = AirBendSettings { die_opening: *die_opening, bend_length: *bend_length, max_stroke: *max_stroke,
        bend_radius: *bend_radius, bend_angle: *bend_angle, max_thickness: *max_thickness, table_length: *table_length };
    resolve_air_bend(settings, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("sheet, die shoulders, or stroke are outside the press-brake limits".into()))
}

pub fn certified_shear(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<ShearPlan, BrepError> {
    let ProcessMeasure::ShearSheet { gap, length, max_thickness, rake, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a sheet shear".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("shearing requires a certified aligned mild steel sheet".into()))?;
    let settings = ShearSettings { gap: *gap, length: *length, max_thickness: *max_thickness, rake: *rake };
    resolve_shear(settings, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("sheet or blade position is outside the shear limits".into()))
}

pub fn vibration_progress(bounds: Option<[[f64; 3]; 2]>, previous: Option<VibrationProgress>, measure: &ProcessMeasure) -> Result<VibrationProgress, BrepError> {
    let ProcessMeasure::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration_seconds, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a concrete vibration operation".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("vibration requires an intact aligned fresh concrete box".into()))?;
    let needle = VibrationNeedle { radius: *needle_radius, length: *needle_length, immersion_depth: *immersion_depth, action_radius: *action_radius, duration_seconds: *duration_seconds };
    let region = resolve_vibration(needle, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("vibrator needle does not fit the fresh layer".into()))?;
    advance_vibration(previous, region).ok_or_else(|| BrepError::Operation("vibration insertion does not overlap the previous zone".into()))
}

/// 🪵️ Modeled top-face coverage, carried with the corresponding physical member.
#[derive(Clone, Debug)]
pub struct OrbitalCoverage {pub covered_xy:[[f64;2];2],pub top_z:f64,pub grit:f64,pub orbit_radius:f64,pub orbit_hz:f64,pub depth_allowance:f64}

pub fn record_of(kernel: &Brep, handle: GeometryHandle, material: Option<StockMaterial>) -> Result<PieceRecord, BrepError> {
    let volume = kernel.volume(&handle)?;
    record_of_with_volume(kernel, handle, material, volume)
}

pub fn record_of_with_volume(kernel: &Brep, handle: GeometryHandle, material: Option<StockMaterial>, volume: f64) -> Result<PieceRecord, BrepError> {
    let bounds = kernel.bounds_sync(&handle)?;
    Ok(PieceRecord { handle, volume, bounds: BoundingBox { min: bounds.min, max: bounds.max }, material, curing: None, certified_stock: None, vibration: None, bore: None, blind_pilot: None, orbital_coverage: Vec::new(), membrane_coats: Vec::new() })
}

/// 🔧️ The tool installed in a changer after a verified probe contact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InstalledTool {
    pub index: u32,
    pub radius: f64,
    pub calibrated_length: f64,
}

pub struct ProbeFace {
    pub handle: GeometryHandle,
    pub edges: Vec<GeometryHandle>,
}

pub fn probe_faces(kernel: &mut Brep, input: &GeometryHandle) -> Result<Vec<ProbeFace>, BrepError> {
    let topology = kernel.deconstruct(input)?;
    if topology.faces.len() > 256 || topology.edges.len() > 1024 { return Err(BrepError::Operation("workpiece exceeds probe topology limit".into())); }
    let mut faces = Vec::new();
    for face in topology.faces {
        let rows = kernel.face_table_sync(&face, 1e-8)?;
        let Some(row) = rows.first() else { continue };
        if !matches!(row.surface_kind.to_value(), semio_framework_value::DslValue::String(ref name) if name == "plane") || !row.normal.is_some_and(|normal| normal[0].abs() < 1e-8 && normal[1].abs() < 1e-8 && (normal[2] - 1.0).abs() < 1e-8) { continue; }
        let edges = kernel.deconstruct(&face)?.edges;
        if edges.len() + faces.iter().map(|face: &ProbeFace| face.edges.len()).sum::<usize>() > 4096 { return Err(BrepError::Operation("workpiece exceeds probe boundary limit".into())); }
        if !edges.is_empty() { faces.push(ProbeFace { handle: face, edges }); }
    }
    Ok(faces)
}

pub fn calibrated_tool(kernel: &mut Brep, input: &GeometryHandle, measure: &ProcessMeasure) -> Result<InstalledTool, BrepError> {
    let faces = probe_faces(kernel, input)?;
    calibrated_tool_on_faces(kernel, &faces, measure)
}

pub fn selected_rack_tool(index: f64) -> Result<(u32, f64), BrepError> {
    [(1_u32, 0.04), (2, 0.08), (3, 0.12)].into_iter().find(|(candidate, _)| f64::from(*candidate) == index).ok_or_else(|| BrepError::Operation("unknown rack tool".into()))
}

pub fn calibrated_tool_on_faces(kernel: &Brep, faces: &[ProbeFace], measure: &ProcessMeasure) -> Result<InstalledTool, BrepError> {
    let ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, reach, pose } = measure else { return Err(BrepError::Operation("expected a tool change".into())); };
    let invalid = || BrepError::Operation("invalid tool-change measurement".into());
    if ![*tool_index, *probe_radius, *flange_offset, *change_seconds, *reach, pose.angle].into_iter().chain(pose.position).all(f64::is_finite)
        || *probe_radius <= 0.0 || *flange_offset <= 0.0 || *change_seconds <= 0.0 || *reach <= 0.0 || pose.angle != 0.0 || tool_index.fract() != 0.0 {
        return Err(invalid());
    }
    let (index, radius) = selected_rack_tool(*tool_index)?;
    if *change_seconds > 30.0 { return Err(BrepError::Operation("changer timed out".into())); }
    let center = [pose.position[0], pose.position[1], pose.position[2] + probe_radius];
    let flange = [center[0], center[1], center[2] + flange_offset];
    if flange.into_iter().map(|value| value * value).sum::<f64>() > reach * reach { return Err(BrepError::Operation("changer contact is beyond reach".into())); }
    let target = [center[0], center[1], center[2] - probe_radius];
    for face in faces {
        let nearest = kernel.closest_point(&face.handle, center)?;
        if (nearest.distance - probe_radius).abs() > 1e-8 || nearest.point.into_iter().zip(target).any(|(a, b)| (a - b).abs() > 1e-8) { continue; }
        let mut supported = true;
        for edge in &face.edges {
            if kernel.closest_point(edge, target)?.distance + 1e-8 < *probe_radius { supported = false; break; }
        }
        if supported { return Ok(InstalledTool { index, radius, calibrated_length: flange_offset + probe_radius }); }
    }
    Err(BrepError::Operation("probe does not contact a supported planar workpiece face".into()))
}

pub fn certify_countersink(bore: Option<&p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate>, measure: &ProcessMeasure) -> Result<(), BrepError> {
    let ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } = measure else { return Err(BrepError::InvalidInput("expected countersink".into())); };
    if !top_radius.is_finite() || *top_radius <= *bore_radius || !pose.axis.iter().all(|value| value.is_finite()) || !pose.angle.is_finite() || pose.angle != 0.0
        || !bore.is_some_and(|bore| matches_open_bore(bore, pose.position, [0.0, 0.0, 1.0], *bore_radius, *top_radius, *depth)) {
        return Err(BrepError::Operation("countersink requires a matching certified through-bore".into()));
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct SpotJoint {
    pub step_id: String,
    pub lower_member: Arc<str>,
    pub upper_member: Arc<str>,
    pub axis: [f64; 2],
    pub nugget_radius: f64,
    pub nugget_span: [f64; 2],
    pub verified: bool,
    pub electrode_radius: f64,
    pub electrode_centers: [[f64; 3]; 2],
    pub throat_reach: f64,
    pub lower_bounds: [[f64; 3]; 2],
    pub upper_bounds: [[f64; 3]; 2],
}

pub type WeldMember<'a> = (&'a Arc<str>, StockMaterial, [[f64; 3]; 2]);

pub fn spot_joint(step_id: &str, measure: &ProcessMeasure, lower: WeldMember<'_>, upper: WeldMember<'_>) -> Result<SpotJoint, &'static str> {
    let ProcessMeasure::SpotWeld { electrode_radius, nugget_radius, lower_penetration, upper_penetration, stroke, max_stack, throat_reach, pose, .. } = measure else {
        return Err("expected a resistance spot weld");
    };
    let (lower_id, lower_material, lower_bounds) = lower;
    let (upper_id, upper_material, upper_bounds) = upper;
    let height = horizontal_contact_height(lower_bounds, upper_bounds).ok_or("sheets require an exact common face")?;
    let low = SheetWitness { id: lower_id, material: lower_material, bounds: lower_bounds };
    let high = SheetWitness { id: upper_id, material: upper_material, bounds: upper_bounds };
    let contact = ContactWitness { lower_id, upper_id, height };
    let settings = SpotWeldSettings { electrode_radius: *electrode_radius, nugget_radius: *nugget_radius,
        lower_penetration: *lower_penetration, upper_penetration: *upper_penetration, stroke: *stroke,
        max_stack: *max_stack, throat_reach: *throat_reach, approach: ThroatApproach::NegativeX };
    let plan = resolve_spot_weld(Some(low), Some(high), Some(contact), settings, pose)
        .ok_or("sheet material, contact, electrode or machine capacity prevents this weld")?;
    Ok(SpotJoint {
        step_id: step_id.into(), lower_member: Arc::clone(lower_id), upper_member: Arc::clone(upper_id),
        axis: plan.axis, nugget_radius: plan.nugget_radius, nugget_span: plan.nugget_span, verified: true,
        electrode_radius: *electrode_radius, electrode_centers: plan.electrode_centers, throat_reach: *throat_reach,
        lower_bounds, upper_bounds,
    })
}

/// 🔗️ Derives the relationship between the retained sheets and the formed sleeve.
#[derive(Clone, Debug)]
pub struct RivetJoint {
    pub step_id: String,
    pub lower_member: Arc<str>,
    pub upper_member: Arc<str>,
    pub sleeve_member: String,
    pub axis: [f64; 2],
    pub grip: f64,
}


pub fn certified_nail_gun(
    board: &PieceRecord, backing: &PieceRecord, distinct: bool,
    measure: &ProcessMeasure, occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> Result<(crate::wood_nail_gun_contact::Plan, crate::wood_nail_gun_contact::Nail), &'static str> {
    certified_nail_gun_bounds([board.bounds.min,board.bounds.max], [backing.bounds.min,backing.bounds.max], board.certified_stock==Some(StockMaterial::Timber) && backing.certified_stock==Some(StockMaterial::Timber), distinct, measure, occupied)
}

pub fn certified_nail_gun_bounds(
    board_bounds:[[f64;3];2], backing_bounds:[[f64;3];2], timber:bool, distinct:bool,
    measure:&ProcessMeasure, occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<(crate::wood_nail_gun_contact::Plan,crate::wood_nail_gun_contact::Nail),&'static str>{
    use crate::wood_nail_gun_contact::{self as nailer,Nail,Tool,Hold};
    let ProcessMeasure::NailGunContact { radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset,datum,table_min,table_max,clamp_min,clamp_max,contact_depressed,trigger_intent,..}=measure else{return Err("expected a nail gun contact operation")};
    let nail=Nail {radius:*radius,length:*length,tip_length:*tip_length,head_radius:*head_radius,head_height:*head_height};
    let tool=Tool {nose_radius:*nose_radius,nose_opening_radius:*nose_opening_radius,nose_height:*nose_height,
        contact_travel:*contact_travel,approach:*approach,minimum_edge:*minimum_edge,minimum_bottom_web:*minimum_bottom_web,
        body_size:*body_size,body_offset:*body_offset,handle_size:*handle_size,handle_offset:*handle_offset,
        magazine_size:*magazine_size,magazine_offset:*magazine_offset};
    let hold=Hold {table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max],
        contact_depressed:*contact_depressed,trigger_intent:*trigger_intent};
    let occupied=occupied.into_iter().collect::<Vec<_>>();
    let plan=nailer::plan(board_bounds,backing_bounds,timber,distinct,*datum,nail,tool,hold,&occupied)
        .map_err(|_|"nail contact, timber, support or tool clearance is invalid")?;
    Ok((plan,nail))
}

pub fn nail_gun_result(
    kernel:&mut Brep, board:&PieceRecord, backing:&PieceRecord, measure:&ProcessMeasure,
    plan:&crate::wood_nail_gun_contact::Plan, nail:crate::wood_nail_gun_contact::Nail,
) -> Result<StepResult,BrepError> {
    let ProcessMeasure::NailGunContact { datum,.. }=measure else {
        return Err(BrepError::InvalidInput("expected a nail gun operation".into()));
    };
    let (a,b,c)=semio_s_artifact_process_process3d_machine_planning::cut_shapes::ideal_nail_displacement(
        kernel,&board.handle,&backing.handle,[board.bounds.min,board.bounds.max],
        [backing.bounds.min,backing.bounds.max],*datum,nail,plan)?;
    let result=(|| {
        let board_out=record_of(kernel,a.clone(),board.material)?;
        let backing_out=record_of(kernel,b.clone(),backing.material)?;
        let mut nail_out=record_of(kernel,c.clone(),None)?;
        nail_out.volume=plan.nail_volume;
        Ok(StepResult {outputs:vec![board_out,backing_out,nail_out],component:None,failure:None})
    })();
    if result.is_err() {kernel.dispose_sync(&a);kernel.dispose_sync(&b);kernel.dispose_sync(&c);}
    result
}

pub fn rivet_result(kernel: &mut Brep, input: &PieceRecord, plan: &BlindRivetPlan<'_>) -> Result<StepResult, BrepError> {
    let handle = installed_sleeve(kernel, plan)?;
    if let Err(issues) = kernel.validate_gate_sync(&handle) {
        kernel.dispose_sync(&handle);
        return Err(BrepError::Operation(format!("rivet sleeve boundary failed validation: {issues:?}")));
    }
    match record_of(kernel, handle.clone(), None) {
        Ok(sleeve) => Ok(StepResult { outputs: vec![input.clone(), sleeve], component: None, failure: None }),
        Err(error) => {
            kernel.dispose_sync(&handle);
            Err(error)
        }
    }
}

pub fn certified_twist_drill(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
) -> Result<TwistDrillPlan, &'static str> {
    let ProcessMeasure::TwistDrill { radius, point_angle, fluted_depth, stroke, bore_depth, remaining_web, clearance, through, required_material, pose } = measure else {
        return Err("expected a twist drill");
    };
    let (material,bounds) = stock.ok_or("twist drilling requires an aligned rectangular blank with declared material")?;
    let tool = TwistDrillTool { radius:*radius, point_angle:*point_angle, fluted_depth:*fluted_depth, stroke:*stroke, required_material:*required_material };
    let stop = if *through { DrillStop::Through { clearance:*clearance } }
        else { DrillStop::Blind { bore_depth:*bore_depth, remaining_web:*remaining_web } };
    resolve_twist_drill(bounds,Some(material),tool,stop,pose)
        .ok_or("drill entry, material, flute, stroke or remaining web is outside the installed limits")
}

pub fn member_bounds(
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<Option<[[f64; 3]; 2]>, &'static str> {
    let ProcessMeasure::PlaceMember { width, depth, height, pose, .. } = measure else {
        return Ok(None);
    };
    if pose.angle != 0.0 || !pose.axis.iter().all(|value| value.is_finite()) {
        return Err("assembly blank must be axis aligned");
    }
    member_placement_bounds(pose.position, [*width, *depth, *height], occupied)
        .map(Some)
        .ok_or("blank dimensions or occupied space prevent placement")
}


pub fn certified_wall_saw_panel(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<WallSawPlan,&'static str>{
 let (StockMaterial::Concrete,bounds)=stock.ok_or("wall saw requires certified aligned concrete")? else{return Err("wall saw requires declared hardened concrete")};
 let ProcessMeasure::WallSawPanel { blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height,front,station,feed,rail,anchors,left_support_min,left_support_max,right_support_min,right_support_max }=measure else{return Err("expected a wall saw panel")};
 let tool=WallSawTool{blade_radius:*blade_radius,kerf:*kerf,max_cut_depth:*max_cut_depth,exposure:*exposure,rail_length:*rail_length,rail_offset:*rail_offset,rail_width:*rail_width,rail_stand_off:*rail_stand_off,carriage_width:*carriage_width,carriage_depth:*carriage_depth,carriage_height:*carriage_height,guard_width:*guard_width,guard_clearance:*guard_clearance,guard_thickness:*guard_thickness,spindle_radius:*spindle_radius,minimum_side:*minimum_side,bracket_offset:*bracket_offset,bracket_width:*bracket_width,bracket_height:*bracket_height,minimum_support_width:*minimum_support_width,minimum_support_height:*minimum_support_height};
 let pass=WallSawPass{front:*front,station:*station,feed:*feed,rail:*rail};
 let supports=[[*left_support_min,*left_support_max],[*right_support_min,*right_support_max]];
 let occupied:Vec<_>=occupied.into_iter().collect();
 plan_wall_saw_panel(bounds,true,tool,pass,anchors,&supports,&occupied,annular_drill_tolerance()).ok_or("wall saw panel sweep, rail, supports or clearance is invalid")
}

pub fn certified_palletizer(source:[[f64;3];2],pickup:[[f64;3];2],pallet:[[f64;3];2],measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::palletizer::PalletizerPlan,&'static str>{
 let ProcessMeasure::PalletizeLayer {workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance,payload_mass,lift_z,station,workcell_origin,..}=measure else{return Err("expected a palletizer layer")};
 if !minimum_lift.is_finite()||*minimum_lift<=0.0||*lift_z<source[0][2].max(pallet[1][2])+*minimum_lift{return Err("palletizer lift clearance is insufficient")};
 let reach=[*workcell_origin,[workcell_origin[0]+workcell_width,workcell_origin[1]+workcell_depth,workcell_origin[2]+workcell_height]];
 let machine=crate::palletizer::Palletizer {reach,lift_z:*lift_z,max_opening:*maximum_opening,jaw_thickness:*jaw_thickness,jaw_length:*jaw_length,jaw_elevation:*jaw_elevation,jaw_height:*jaw_height,release_gap:*release_gap,head_half:[*head_half_width,*head_half_depth],head_height:*head_height,head_clearance:*head_clearance,maximum_mass:*maximum_mass,maximum_stack:*maximum_stack,clearance:*clearance};
 crate::palletizer::plan_palletizing_layer(machine,source,pickup,pallet,*station,*payload_mass,occupied).map_err(|_|"the palletizer reach, mass, support or full route is invalid")
}

pub fn movable_member(material: Option<StockMaterial>, certified: bool, bored: bool) -> bool {
    matches!(material, Some(StockMaterial::MildSteel | StockMaterial::Timber)) && (certified || bored)
}

pub fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint]) -> bool {
    spot.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref())
        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)
}

pub fn moved_member(kernel: &mut Brep, input: &PieceRecord, offset: [f64; 3]) -> Result<PieceRecord, BrepError> {
    let output = kernel.translate_sync(&input.handle, offset)?;
    let result = (|| {
        kernel.validate_gate_sync(&output)
            .map_err(|issues| BrepError::Operation(format!("translated member boundary: {issues:?}")))?;
        let mut moved = record_of(kernel, output.clone(), input.material)?;
        let tolerance = annular_drill_tolerance();
        let same = |a: f64, b: f64| (a - b).abs() <= tolerance;
        for (actual, old) in [(moved.bounds.min, input.bounds.min), (moved.bounds.max, input.bounds.max)] {
            if !actual.into_iter().zip(old.into_iter().zip(offset)).all(|(a, (b, d))| same(a, b + d)) {
                return Err(BrepError::Operation("translated member bounds differ from the requested offset".into()));
            }
        }
        if let Some(before) = input.bore {
            let after = kernel.topological_open_bore(output.as_str())
                .filter(|after| {
                    after.origin.into_iter().zip(before.origin.into_iter().zip(offset)).all(|(a,(b,d))| same(a, b + d))
                        && after.center.into_iter().zip(before.center.into_iter().zip(offset)).all(|(a,(b,d))| same(a, b + d))
                        && after.dimensions.into_iter().zip(before.dimensions).all(|(a,b)| same(a,b))
                        && same(after.radius,before.radius)
                }).ok_or_else(|| BrepError::Operation("translated member lost its live through-bore certificate".into()))?;
            moved.bore = Some(after);
        }
        moved.orbital_coverage = input.orbital_coverage.iter().cloned().map(|mut c| {for p in &mut c.covered_xy {p[0]+=offset[0];p[1]+=offset[1];}c.top_z+=offset[2];c}).collect();
        moved.membrane_coats = input.membrane_coats.iter().map(|coat| coat.translated(offset)).collect();
        moved.curing = input.curing;
        moved.volume = input.volume;
        moved.certified_stock = input.certified_stock;
        Ok(moved)
    })();
    if result.is_err() { kernel.dispose_sync(&output); }
    result
}

pub fn certified_box_outputs(
    kernel: &mut Brep, input: &PieceRecord, pieces: impl IntoIterator<Item = [[f64;3];2]>,
) -> Result<StepResult, BrepError> {
    let mut outputs = Vec::new();
    let result = (|| {
        for [min,max] in pieces {
            let pose = Pose { position: std::array::from_fn(|axis| min[axis] + (max[axis] - min[axis]) * 0.5), ..Pose::default() };
            let solid = WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] };
            let handle = solid_for_spec(kernel, &solid, &pose)?;
            match record_of(kernel, handle.clone(), input.material) {
                Ok(mut record) => {
                    record.certified_stock = input.certified_stock;
                    outputs.push(record);
                }
                Err(error) => {
                    kernel.dispose_sync(&handle);
                    return Err(error);
                }
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        for record in outputs { kernel.dispose_sync(&record.handle); }
        return Err(error);
    }
    Ok(StepResult { outputs, component: None, failure: None })
}

pub fn circular_crosscut_outputs(
    kernel: &mut Brep, input: &PieceRecord, plan: &CircularPlan,
) -> Result<StepResult, BrepError> {
    let [[_, near, _], [_, far, _]] = plan.stock_bounds();
    if plan.blade_axis[2] == 0.0 {
        let boxes = plan.sections.map(|section| {
            [[section[0][0], near, section[0][1]], [section[2][0], far, section[2][1]]]
        });
        return certified_box_outputs(kernel, input, boxes);
    }
    let handles = circular_crosscut_remainders(kernel, plan, [near, far])?;
    let result = (|| {
        let outputs = handles.iter().map(|handle| record_of(kernel, handle.clone(), input.material))
            .collect::<Result<Vec<_>, _>>()?;
        let expected = input.volume - plan.removed_volume;
        let actual: f64 = outputs.iter().map(|piece| piece.volume).sum();
        if (actual - expected).abs() > 1e-8 * input.volume.max(1.0) {
            return Err(BrepError::Operation("the bevel remainder volume differs from the certified sections".into()));
        }
        Ok(StepResult { outputs, component: None, failure: None })
    })();
    if result.is_err() {
        for handle in handles { kernel.dispose_sync(&handle); }
    }
    result
}

pub fn sliding_miter_outputs(kernel:&mut Brep,input:&PieceRecord,plan:&MiterPlan)->Result<StepResult,BrepError>{
 let handles=sliding_miter_remainders(kernel,plan)?;
 let result=(||{let outputs=handles.iter().map(|h|record_of(kernel,h.clone(),input.material)).collect::<Result<Vec<_>,_>>()?;
  for (piece,expected) in outputs.iter().zip(plan.volumes) {if (piece.volume-expected).abs()>1e-12_f64.max(expected.abs()*1e-7){return Err(BrepError::Operation("miter piece volume differs from certified section".into()))}}
  Ok(StepResult {outputs,component:None,failure:None})
 })();
 if result.is_err(){for handle in handles{kernel.dispose_sync(&handle);}}result
}

pub fn run_step(kernel: &mut Brep, input: &PieceRecord, stock_pose: &Pose, measure: &ProcessMeasure, origin: Option<&semio_s_artifact_process_process3d_model::snapshot::StepOrigin>) -> Result<StepResult, BrepError> {
    if matches!(measure, ProcessMeasure::PocketJigDrill { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_pocket_jig(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let (handle, volume) = pocket_jig_boundary::pocket_jig_remainder(kernel, &input.handle, &plan)?;
        let result = (|| {
            let remainder = record_of_with_volume(kernel, handle.clone(), input.material, volume)?;
            if !(0.0 < remainder.volume && remainder.volume < input.volume)
                || (0..3).any(|axis| (remainder.bounds.min[axis] - input.bounds.min[axis]).abs() > 1e-8
                    || (remainder.bounds.max[axis] - input.bounds.max[axis]).abs() > 1e-8)
            {
                return Err(BrepError::Operation("the pocket bore changed the timber exterior or left no valid cut".into()));
            }
            Ok(StepResult { outputs: vec![remainder], component: None, failure: None })
        })();
        if result.is_err() { kernel.dispose_sync(&handle); }
        return result;
    }
    if matches!(measure,ProcessMeasure::WallSawPanel { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_wall_saw_panel(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure,ProcessMeasure::SlidingMiter { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_sliding_miter(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        return sliding_miter_outputs(kernel,input,&plan);
    }
    if matches!(measure, ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_drum_planer(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel, input, [plan.remainder]);
    }
    if matches!(measure, ProcessMeasure::OrbitalSand { .. }) {
        if input.orbital_coverage.len()>=128 {return Err(BrepError::InvalidInput("too many modeled surface preparations".into()));}
        let plan=certified_orbital(input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max])),measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let mut output=input.clone();output.orbital_coverage.push(OrbitalCoverage{covered_xy:plan.covered_xy,top_z:plan.top_z,grit:plan.grit,orbit_radius:plan.orbit_radius,orbit_hz:plan.orbit_hz,depth_allowance:plan.maximum_depth_allowance});
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if let ProcessMeasure::CncRouterSlotRoute { width, length, depth, approach, .. } = measure {
        if !origin.is_some_and(|source| source.machine_id == "cncRouter" && source.capability_id == "slotRoute") {
            return Err(BrepError::InvalidInput("CNC slot requires its router capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_cnc_slot(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let cut=crate::cnc_router_slot::SlotCut {width:*width,length:*length,depth:*depth};
        let (handle,volume)=cut_cnc_slot(kernel,&input.handle,&plan,cut,*approach)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if let ProcessMeasure::RotaryHammerAnchorBore { radius,tip_length,datum,.. }=measure {
        if !origin.is_some_and(|source|source.machine_id=="rotaryHammer"&&source.capability_id=="anchorHole") {
            return Err(BrepError::InvalidInput("rotary bore requires its percussion hammer capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_rotary_hammer(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let (handle,volume)=cut_rotary_hammer(kernel,&input.handle,&plan,*datum,*radius,*tip_length)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));let plan=certified_floor_saw(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let result=certified_box_outputs(kernel,input,plan.pieces)?;let actual:f64=result.outputs.iter().map(|p|p.volume).sum();let expected=input.volume-plan.removed_volume;
        if (actual-expected).abs()>1e-8*input.volume.max(1.0){for piece in &result.outputs{kernel.dispose_sync(&piece.handle);}return Err(BrepError::Operation("floor saw remainder volume differs".into()));}return Ok(result);
    }
    if matches!(measure,ProcessMeasure::WallChaserTwinKerf { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let (plan,cut,tool)=certified_wall_chaser(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let (handle,volume)=semio_s_artifact_process_process3d_machine_planning::wall_chaser::brep::cut_wall_chaser(kernel,&input.handle,&plan,cut,tool)?;
        let mut output=record_of(kernel,handle,input.material)?;output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if let ProcessMeasure::BiscuitJoinerSlot {radius,thickness,..}=measure {
        let minimum=input.bounds.min;
        let stock=input.certified_stock.map(|material|(material,[minimum,input.bounds.max]));
        let plan=certified_biscuit_slot(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let shift=minimum.map(|coordinate|-coordinate);
        let position=[plan.cut[0]-minimum[0],plan.cut[1]-minimum[1],plan.cut[2]-minimum[2]-*thickness*0.5];
        let (handle,volume)=semio_s_artifact_process_process3d_machine_planning::cut_shapes::biscuit_shape(kernel,&input.handle,&plan,minimum,position,shift,radius,thickness)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if let ProcessMeasure::PillarCounterbore {diameter,depth,approach,station,..}=measure {
        let plan=certified_pillar_counterbore(input.material,input.bore.as_ref(),measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let origin=input.bore.as_ref().ok_or_else(||BrepError::InvalidInput("counterbore requires a certified pilot".into()))?.origin;
        let mut temporary=Vec::new();
        let result=(||{
            let local=kernel.translate_sync(&input.handle,origin.map(|x|-x))?;temporary.push(local.clone());
            let before=kernel.precise_volume_sync(&local)?;
            let cutter=kernel.cylinder_prim_sync(*diameter*0.5,*depth+*approach)?;temporary.push(cutter.clone());
            let tool=kernel.translate_sync(&cutter,[station[0]-origin[0],station[1]-origin[1],plan.floor-origin[2]])?;temporary.push(tool.clone());
            let cut=kernel.compound_cut_sync(&local,&[tool])?;temporary.push(cut.clone());
            kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("counterbore produced an invalid boundary".into()))?;
            let after=kernel.precise_volume_sync(&cut)?;let removed=before-after;
            if !removed.is_finite()||(removed-plan.removed).abs()>1e-12_f64.max(plan.removed*1e-5){return Err(BrepError::Operation("counterbore did not conserve annular removal".into()));}
            let handle=kernel.translate_sync(&cut,origin)?;Ok((handle,after))
        })();
        for object in temporary{kernel.dispose_sync(&object);}
        let (handle,volume)=result?;let mut output=record_of(kernel,handle,input.material)?;output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if matches!(measure,ProcessMeasure::HollowChiselMortise { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_hollow_chisel_mortise(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let ProcessMeasure::HollowChiselMortise { approach, .. }=measure else { unreachable!() };
        let origin=input.bounds.min;let [lo,hi]=plan.cut;let mut temporary=Vec::new();
        let result=(||{let local=kernel.translate_sync(&input.handle,origin.map(|x|-x))?;temporary.push(local.clone());let before=kernel.precise_volume_sync(&local)?;
            let extra=*approach;let tool=kernel.box_prim_sync(hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]+extra)?;temporary.push(tool.clone());
            let cutter=kernel.translate_sync(&tool,std::array::from_fn(|i|lo[i]-origin[i]))?;temporary.push(cutter.clone());
            let cut=kernel.compound_cut_sync(&local,&[cutter])?;temporary.push(cut.clone());kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("mortiser produced an invalid boundary".into()))?;
            let after=kernel.precise_volume_sync(&cut)?;let removed=before-after;if !removed.is_finite()||(removed-plan.removed_volume).abs()>1e-12_f64.max(plan.removed_volume*1e-5){return Err(BrepError::Operation("mortiser removed an unexpected volume".into()))}Ok((kernel.translate_sync(&cut,origin)?,after))})();
        for object in temporary{kernel.dispose_sync(&object);}let (handle,volume)=result?;let mut output=record_of(kernel,handle,input.material)?;output.volume=volume;return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if let ProcessMeasure::ScrewGunDrive{shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,..}=measure {
        let plan=certified_wood_screw_drive(input.material,input.blind_pilot,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;let origin=plan.stock[0];let screw=crate::wood_screw_gun::Screw{shaft_radius:*shaft_radius,length:*length,tip_length:*tip_length,head_radius:*head_radius,head_depth:*head_depth,socket_radius:*socket_radius,socket_depth:*socket_depth};let mut temporary=Vec::new();
        let result=(||{let local=kernel.translate_sync(&input.handle,origin.map(|x|-x))?;temporary.push(local.clone());let before=kernel.precise_volume_sync(&local)?;let (outer,fastener)=semio_s_artifact_process_process3d_machine_planning::cut_shapes::ideal_screw_solids(kernel,screw)?;temporary.push(outer.clone());temporary.push(fastener.clone());kernel.validate_gate_sync(&outer).map_err(|_|BrepError::Operation("screw envelope is not closed".into()))?;kernel.validate_gate_sync(&fastener).map_err(|_|BrepError::Operation("socketed screw is not closed".into()))?;
            let place=[plan.datum[0]-origin[0],plan.datum[1]-origin[1],plan.tip_z-origin[2]];let cutter=kernel.translate_sync(&outer,place)?;temporary.push(cutter.clone());let screw=kernel.translate_sync(&fastener,place)?;temporary.push(screw.clone());let wood=kernel.compound_cut_sync(&local,&[cutter])?;temporary.push(wood.clone());kernel.validate_gate_sync(&wood).map_err(|_|BrepError::Operation("displaced timber is not closed".into()))?;let remaining=kernel.precise_volume_sync(&wood)?;let volume=kernel.precise_volume_sync(&screw)?;if (before-remaining-plan.displaced_volume).abs()>1e-12_f64.max(plan.displaced_volume*1e-5)||(volume-plan.screw_volume).abs()>1e-12_f64.max(plan.screw_volume*1e-5){return Err(BrepError::Operation("screw displacement differs from the planned geometry".into()))}let placed_wood=kernel.translate_sync(&wood,origin)?;let placed_screw=match kernel.translate_sync(&screw,origin){Ok(v)=>v,Err(e)=>{kernel.dispose_sync(&placed_wood);return Err(e)}};Ok((placed_wood,placed_screw,remaining,volume))})();for object in temporary{kernel.dispose_sync(&object);}let (wood,screw,wood_volume,_screw_volume)=result?;let mut output=match record_of(kernel,wood.clone(),input.material){Ok(v)=>v,Err(e)=>{kernel.dispose_sync(&wood);kernel.dispose_sync(&screw);return Err(e)}};let mut fastener=match record_of(kernel,screw.clone(),None){Ok(v)=>v,Err(e)=>{kernel.dispose_sync(&wood);kernel.dispose_sync(&screw);return Err(e)}};output.volume=wood_volume;fastener.volume=plan.screw_volume;return Ok(StepResult{outputs:vec![output,fastener],component:None,failure:None});
    }
    if matches!(measure,ProcessMeasure::ForstnerBore { .. }) {
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_forstner_bore(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let ProcessMeasure::ForstnerBore { radius,flat_depth,spur_radius,spur_depth,clearance,.. }=measure else{unreachable!()};
        let (handle,remaining)=semio_s_artifact_process_process3d_machine_planning::cut_shapes::forstner_shape(kernel,&input.handle,&plan,radius,flat_depth,spur_radius,spur_depth,clearance)?;
        let mut output=record_of(kernel,handle,input.material)?;output.volume=remaining;return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if matches!(measure,ProcessMeasure::DiamondPowerCrosscut { .. }) {
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));let plan=certified_diamond_power(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let result=certified_box_outputs(kernel,input,plan.pieces)?;let actual: f64=result.outputs.iter().map(|p|p.volume).sum();let expected=input.volume-plan.removed;
        if (actual-expected).abs()>1e-8*input.volume.max(1.0) {for piece in &result.outputs {kernel.dispose_sync(&piece.handle);}return Err(BrepError::Operation("diamond cut remainder volume differs".into()));}return Ok(result);
    }
    if matches!(measure,ProcessMeasure::AngleGrinderParting { .. }) {
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));let plan=certified_angle_grinder(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let result=certified_box_outputs(kernel,input,plan.pieces)?;let actual: f64=result.outputs.iter().map(|p|p.volume).sum();let expected=input.volume-plan.removed_volume;
        if (actual-expected).abs()>1e-8*input.volume.max(1.0) {for piece in &result.outputs {kernel.dispose_sync(&piece.handle);}return Err(BrepError::Operation("grinder remainder volume differs".into()));}return Ok(result);
    }
    if matches!(measure, ProcessMeasure::CircularCrosscut { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_circular_crosscut(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return circular_crosscut_outputs(kernel, input, &plan);
    }
    if matches!(measure, ProcessMeasure::DiamondWireCrosscut { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_diamond_wire(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel, input, plan.pieces);
    }
    if matches!(measure,ProcessMeasure::TableRip { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_table_rip(stock,measure,std::iter::empty())
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure,ProcessMeasure::ChainBarCrosscut { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_chain_crosscut(stock,measure,std::iter::empty())
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure, ProcessMeasure::ColdSawCrosscut { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_cold_saw(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min,input.bounds.max]));
        let plan = certified_horizontal_band(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel, input, plan.pieces);
    }
    if matches!(measure,ProcessMeasure::PlungeGroove { .. }) {
        let bounds=[input.bounds.min,input.bounds.max];
        let (tool,plan)=certified_plunge(input.certified_stock.map(|material|(material,bounds)),measure)
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let handle=plunge_shape(kernel,&input.handle,&plan,tool)?;
        let mut output=match record_of(kernel,handle.clone(),input.material) {
            Ok(output) => output,
            Err(error) => {
                kernel.dispose_sync(&handle);
                return Err(error);
            }
        };
        output.volume=input.volume-plan.removed_volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if matches!(measure,ProcessMeasure::DadoCut { .. }) {
        let bounds = [input.bounds.min,input.bounds.max];
        let (plan, _) = certified_dado(input.certified_stock.map(|material| (material,bounds)),measure)
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let handle = dado_shape(kernel,bounds,plan)?;
        let mut output = record_of(kernel,handle,input.material)?;
        output.volume = input.volume - plan.removed_volume;
        return Ok(StepResult { outputs:vec![output], component:None, failure:None });
    }
    if let ProcessMeasure::MoveMember { offset } = measure {
        let moved = moved_member(kernel, input, *offset)?;
        return Ok(StepResult { outputs: vec![moved], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::TwistDrill { .. }) {
        let bounds = input.certified_stock.map(|material| (material,[input.bounds.min,input.bounds.max]));
        let plan = certified_twist_drill(bounds, measure).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let handle = kernel.top_entry_bore_sync(&input.handle,plan.entry,plan.radius,plan.shoulder_z,plan.tip_z)?;
        let mut output = record_of(kernel,handle,input.material)?;
        if plan.through {
            output.bore = kernel.topological_open_bore(output.handle.as_str());
            if output.bore.is_none() {
                kernel.dispose_sync(&output.handle);
                return Err(BrepError::Operation("through twist drilling did not produce a certified open bore".into()));
            }
        }
        if !plan.through && input.material==Some(StockMaterial::Timber) {
            let stock=input.certified_stock.filter(|m|*m==StockMaterial::Timber).map(|_|[input.bounds.min,input.bounds.max]).ok_or_else(||BrepError::InvalidInput("blind screw pilot needs certified timber".into()))?;
            if kernel.validate_gate_sync(&output.handle).is_err(){kernel.dispose_sync(&output.handle);return Err(BrepError::Operation("blind pilot boundary is not closed".into()));}
            let mut local=Vec::new();let measured=(||{let shift=stock[0].map(|x|-x);let before=kernel.translate_sync(&input.handle,shift)?;local.push(before.clone());let after=kernel.translate_sync(&output.handle,shift)?;local.push(after.clone());Ok::<_,BrepError>(kernel.precise_volume_sync(&before)?-kernel.precise_volume_sync(&after)?)})();for handle in local{kernel.dispose_sync(&handle);}
            let removed=match measured{Ok(v)=>v,Err(e)=>{kernel.dispose_sync(&output.handle);return Err(e)}};
            if !removed.is_finite()||(removed-plan.removed_volume).abs()>1e-12_f64.max(plan.removed_volume*1e-5){kernel.dispose_sync(&output.handle);return Err(BrepError::Operation(format!("blind pilot volume differs: measured {removed:e}, expected {:e}, stock origin {:?}",plan.removed_volume,stock[0])));}
            let depth=plan.entry[2]-plan.shoulder_z;let tip_depth=plan.entry[2]-plan.tip_z;
            if !depth.is_finite()||!tip_depth.is_finite()||depth<=0.0||tip_depth<=depth {kernel.dispose_sync(&output.handle);return Err(BrepError::Operation("blind pilot depths are invalid".into()));}
            output.blind_pilot=Some(BlindPilotWitness{stock,center:[plan.entry[0],plan.entry[1]],radius:plan.radius,depth,tip_depth});
        }
        output.volume = input.volume - plan.removed_volume;
        return Ok(StepResult { outputs:vec![output], component:None, failure:None });
    }
    if matches!(measure, ProcessMeasure::SpotWeld { .. }) {
        return Ok(StepResult { outputs: vec![input.clone()], component: None, failure: None });
    }
    if let ProcessMeasure::PlaceMember { width, depth, height, material, pose } = measure {
        let handle = kernel.box_prim(*width, *depth, *height)?;
        let handle = if pose.position == [0.0; 3] { handle } else { kernel.translate(&handle, pose.position)? };
        let mut blank = record_of(kernel, handle, Some(*material))?;
        blank.certified_stock = Some(*material);
        if material.is_concrete() { blank.curing = Some(crate::curing::ConcreteCuringState::default()); }
        return Ok(StepResult { outputs: vec![input.clone(), blank], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::ToolChange { .. }) {
        if !origin.is_some_and(|origin| origin.machine_id == "toolChanger" && origin.capability_id == "toolChange") { return Err(BrepError::Operation("tool change requires its changer origin".into())); }
        calibrated_tool(kernel, &input.handle, measure)?;
        return Ok(StepResult { outputs: vec![input.clone()], component: None, failure: None });
    }
    if let ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } = measure {
        certify_countersink(input.bore.as_ref(), measure)?;
        let handle = kernel.countersunk_bore_sync(&input.handle, pose.position, *bore_radius, *top_radius, *depth)?;
        let mut output = record_of(kernel, handle, input.material)?;
        output.curing = input.curing;
        return Ok(StepResult { outputs: vec![output], component: None, failure: None });
    }
    if let ProcessMeasure::CuringCompoundSpray { delay, .. } = measure {
        if input.membrane_coats.len() >= 128 { return Err(BrepError::InvalidInput("too many modeled membrane passes".into())); }
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = crate::curing_compound::certified_spray(stock, measure, std::iter::empty(), &input.membrane_coats)
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let mut output = input.clone();
        output.membrane_coats.push(crate::curing_compound::MembraneCoat {
            footprint: plan.footprint, top_z: input.bounds.max[2], application_delay: *delay,
            wet_volume: plan.wet_volume, film: plan.applied_film,
        });
        return Ok(StepResult { outputs: vec![output], component: None, failure: None });
    }
    if let ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } = measure {
        if !stock_pose.angle.is_finite() || stock_pose.angle != 0.0 || !pose.angle.is_finite() || pose.angle != 0.0 { return Err(BrepError::Operation("wet-cure coverage requires aligned stock and blanket".into())); }
        if !blanket_width.is_finite() || *blanket_width <= 0.0 || !blanket_depth.is_finite() || *blanket_depth <= 0.0 { return Err(BrepError::Operation("invalid wet-cure blanket dimensions".into())); }
        for x in [input.bounds.min[0], input.bounds.max[0]] {
            for y in [input.bounds.min[1], input.bounds.max[1]] {
                for z in [input.bounds.min[2], input.bounds.max[2]] {
                    let local = point_in_pose([x, y, z], pose);
                    if !local.into_iter().all(f64::is_finite) || local[0].abs() > *blanket_width / 2.0 || local[1].abs() > *blanket_depth / 2.0 {
                        return Err(BrepError::Operation("wet-cure blanket does not cover the input".into()));
                    }
                }
            }
        }
        let curing = crate::curing::advance_wet_cure(input.curing.ok_or_else(|| BrepError::Operation("wet curing requires concrete material evidence".into()))?, *duration_seconds, true).ok_or_else(|| BrepError::Operation("invalid wet-cure duration".into()))?;
        return Ok(StepResult { outputs: vec![PieceRecord { curing: Some(curing), material: Some(StockMaterial::Concrete), certified_stock: input.certified_stock.map(|_| StockMaterial::Concrete), ..input.clone() }], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::VibrateConcrete { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::FreshConcrete)).then_some([input.bounds.min, input.bounds.max]);
        let vibration = vibration_progress(bounds, input.vibration, measure)?;
        return Ok(StepResult { outputs: vec![PieceRecord { vibration: Some(vibration), ..input.clone() }], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::ShearSheet { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::MildSteel)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_shear(bounds, measure)?;
        return certified_box_outputs(kernel, input, plan.pieces);
    }
    if matches!(measure, ProcessMeasure::AirBend { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::MildSteel)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_air_bend(bounds, measure)?;
        let handle = kernel.bent_sheet_prism_sync(plan.span, plan.outline, plan.arc_center, plan.inside_radius, plan.thickness, plan.angle)?;
        return Ok(StepResult { outputs: vec![record_of(kernel, handle, input.material)?], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::ThroughProfile { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_through_profile(stock, measure)?;
        let mut outputs = Vec::with_capacity(plan.pieces.len());
        for profile in plan.pieces {
            let handle = kernel.convex_polygon_prism_sync(&profile, plan.levels)?;
            outputs.push(record_of(kernel, handle, input.material)?);
        }
        return Ok(StepResult { outputs, component: None, failure: None });
    }
    if let ProcessMeasure::AnnularDrill { pose, stroke_depth, required_material, .. } = measure {
        let bounds = (input.certified_stock == Some(*required_material)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_annular_drill(bounds, measure)?;
        let [outside, core] = kernel.annular_drill_sync(&input.handle, pose.position, plan.outer_radius, plan.inner_radius, *stroke_depth)?;
        let mut outside = record_of(kernel, outside, input.material)?;
        outside.bore = kernel.topological_open_bore(outside.handle.as_str());
        outside.volume = plan.outer_volume;
        let mut core = record_of(kernel, core, input.material)?;
        core.volume = plan.core_volume;
        return Ok(StepResult { outputs: vec![outside, core], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::BandSawCurve { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::Timber)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_band_saw(bounds, measure)?;
        let mut outputs = Vec::with_capacity(plan.pieces.len());
        for piece in plan.pieces {
            let handle = kernel.band_saw_piece_prism_sync(&piece.outline, piece.arc_index, plan.arc.center, piece.radius, piece.sweep_angle, plan.levels)?;
            outputs.push(record_of(kernel, handle, input.material)?);
        }
        return Ok(StepResult { outputs, component: None, failure: None });
    }
    let tool = tool_solid_for_measure(kernel, measure)?;
    if matches!(measure, ProcessMeasure::Attach { .. }) {
        let fused = kernel.fuse(&input.handle, &tool)?;
        let mut output = record_of(kernel, fused, None)?;
        output.curing = input.curing;
        return Ok(StepResult { outputs: vec![output], component: Some(record_of(kernel, tool, None)?), failure: None });
    }
    let remainder = match kernel.cut(&input.handle, &tool) {
        Ok(solid) if kernel.live_bore_preview(solid.as_str()).is_some() => vec![solid],
        Ok(solid) => kernel.lumps_sync(&solid)?,
        Err(BrepError::EmptyResult) => Vec::new(),
        Err(error) => return Err(error),
    };
    let outputs = remainder.into_iter().map(|lump| { let mut record = record_of(kernel, lump, input.material)?; record.curing = input.curing; if matches!(measure, ProcessMeasure::Drill { .. }) { record.bore = kernel.topological_open_bore(record.handle.as_str()); } Ok(record) }).collect::<Result<Vec<_>, BrepError>>()?;
    Ok(StepResult { outputs, component: None, failure: None })
}
//#endregion 🔖️Memo

//#region 🔖️Replay
/// 🧱️ One solid of a replayed tree: a leaf piece or the component of an attach step.
#[derive(Clone, Debug)]
pub struct ReplayedPiece {
    pub orbital_coverage: Vec<OrbitalCoverage>,
    pub membrane_coats: Vec<crate::curing_compound::MembraneCoat>,
    pub member_id: Option<Arc<str>>,
    pub bounds: [[f64; 3]; 2],
    pub material: Option<StockMaterial>,
    pub certified_stock: Option<(StockMaterial, [[f64; 3]; 2])>,
    pub bore: Option<p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate>,
    pub blind_pilot: Option<BlindPilotWitness>,
    pub vibration: Option<VibrationProgress>,
    pub id: String,
    pub signature: u64,
    pub handle: GeometryHandle,
    pub volume: f64,
    pub attachment: bool,
    pub curing: Option<crate::curing::ConcreteCuringState>,
}

impl ReplayedPiece {
    /// 🏷️ Physical member identity across single-output operations and assembly placement.
    pub fn member_id(&self) -> Option<&str> { self.member_id.as_deref() }

    /// 🧱️ The homogeneous declared material retained through a supported machining lineage.
    pub fn declared_material(&self) -> Option<StockMaterial> { self.material }

    pub fn certified_bounds(&self, material: StockMaterial) -> Option<[[f64; 3]; 2]> {
        self.certified_stock.filter(|(found, _)| *found == material).map(|(_, bounds)| bounds)
    }
}

/// 🌳️ A replayed tree with the live kernel handle of every leaf piece and attachment, in tree order.
#[derive(Clone, Debug)]
pub struct ProcessTreeReplay {
    pub tree: ProcessTree,
    pub pieces: Vec<ReplayedPiece>,
    pub failures: Vec<(String, BrepError)>,
    pub machine_tools: HashMap<String, InstalledTool>,
    pub spot_joints: Vec<SpotJoint>,
    pub rivet_joints: Vec<RivetJoint>,
}

impl ProcessTreeReplay {
    /// 🚫️ The first kernel refusal of an evaluated step, naming the step: the tree stays valid around a failed step, but a view that merges
    /// all leaves into one workpiece must not pass off the material the step would have left as the result.
    pub fn require_no_failure(&self) -> Result<(), BrepError> {
        match self.failures.first() {
            Some((step, error)) => Err(BrepError::Operation(format!("step {step}: {error}"))),
            None => Ok(()),
        }
    }

    /// 🧱️ The leaf pieces, the solids the viewport shows and the exports write.
    pub fn leaves(&self) -> impl Iterator<Item = &ReplayedPiece> {
        self.pieces.iter().filter(|piece| !piece.attachment)
    }
}

pub struct Slot {
    pub member_id: Option<Arc<str>>,
    pub signature: u64,
    pub record: PieceRecord,
    pub producer: Option<usize>,
    pub index: usize,
    pub consumer: Option<usize>,
    pub placeholder: bool,
}

pub struct Evaluated {
    pub state: StepState,
    pub outputs: Vec<usize>,
    pub attachment: Option<(AttachmentNode, u64, GeometryHandle)>,
}

pub struct Assembly<'a> {
    pub scene: &'a ProcessWorkingScene,
    pub limit: usize,
    pub slots: Vec<Slot>,
    pub evaluated: Vec<Option<Evaluated>>,
    pub pieces: Vec<ReplayedPiece>,
    pub stock: String,
}

pub fn measure_kind(measure: &ProcessMeasure) -> TreeMeasureKind {
    match measure {
        ProcessMeasure::Cut { .. } | ProcessMeasure::RoutedPass { .. } | ProcessMeasure::Countersink { .. } => TreeMeasureKind::Cut,
        ProcessMeasure::Drill { .. } => TreeMeasureKind::Drill,
        ProcessMeasure::Attach { .. } => TreeMeasureKind::Attach,
        ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,
        ProcessMeasure::CuringCompoundSpray { .. } => TreeMeasureKind::CuringCompoundSpray,
        ProcessMeasure::VibrateConcrete { .. } => TreeMeasureKind::VibrateConcrete,
        ProcessMeasure::ShearSheet { .. } => TreeMeasureKind::ShearSheet,
        ProcessMeasure::AirBend { .. } => TreeMeasureKind::AirBend,
        ProcessMeasure::BandSawCurve { .. } => TreeMeasureKind::BandSawCurve,
        ProcessMeasure::AnnularDrill { .. } => TreeMeasureKind::AnnularDrill,
        ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,
        ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,
        ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,
        ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,
        ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,
        ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,
        ProcessMeasure::DadoCut { .. } => TreeMeasureKind::DadoCut,
        ProcessMeasure::PlungeGroove { .. } => TreeMeasureKind::PlungeGroove,
        ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,
        ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,
        ProcessMeasure::TableRip { .. } => TreeMeasureKind::TableRip,
        ProcessMeasure::ColdSawCrosscut { .. } => TreeMeasureKind::ColdSawCrosscut,
        ProcessMeasure::CircularCrosscut { .. } => TreeMeasureKind::CircularCrosscut,
        ProcessMeasure::OrbitalSand { .. } => TreeMeasureKind::OrbitalSand,
        ProcessMeasure::ThicknesserPass { .. } => TreeMeasureKind::ThicknesserPass,
        ProcessMeasure::JointerPass { .. } => TreeMeasureKind::JointerPass,
        ProcessMeasure::AngleGrinderParting { .. } => TreeMeasureKind::AngleGrinderParting,
        ProcessMeasure::DiamondPowerCrosscut { .. } => TreeMeasureKind::DiamondPowerCrosscut,
        ProcessMeasure::ForstnerBore { .. } => TreeMeasureKind::ForstnerBore,
        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,
        ProcessMeasure::RotaryHammerAnchorBore { .. } => TreeMeasureKind::RotaryHammerAnchorBore,
        ProcessMeasure::CncRouterSlotRoute { .. } => TreeMeasureKind::CncRouterSlotRoute,
        ProcessMeasure::WallChaserTwinKerf { .. } => TreeMeasureKind::WallChaserTwinKerf,
        ProcessMeasure::NailGunContact { .. } => TreeMeasureKind::NailGunContact,
        ProcessMeasure::ScrewGunDrive { .. } => TreeMeasureKind::ScrewGunDrive,
        ProcessMeasure::BiscuitJoinerSlot { .. } => TreeMeasureKind::BiscuitJoinerSlot,
        ProcessMeasure::HollowChiselMortise { .. } => TreeMeasureKind::HollowChiselMortise,
        ProcessMeasure::PillarCounterbore { .. } => TreeMeasureKind::PillarCounterbore,
        ProcessMeasure::PocketJigDrill { .. } => TreeMeasureKind::PocketJigDrill,
        ProcessMeasure::PalletizeLayer { .. } => TreeMeasureKind::PalletizeLayer,
        ProcessMeasure::SlidingMiter { .. } => TreeMeasureKind::SlidingMiter,
        ProcessMeasure::WallSawPanel { .. } => TreeMeasureKind::WallSawPanel,
        ProcessMeasure::DiamondWireCrosscut { .. } => TreeMeasureKind::DiamondWireCrosscut,
        ProcessMeasure::ToolChange { .. } => TreeMeasureKind::ToolChange,
    }
}

impl Assembly<'_> {
    pub fn id_of(&self, slot: usize) -> String {
        match self.slots[slot].producer {
            Some(step) => piece_id(&self.scene.steps[step].id, self.slots[slot].index),
            None => self.stock.clone(),
        }
    }

    pub fn step_node(&mut self, index: usize, fallback: StepState) -> StepNode {
        let (state, outputs, attachment) = match self.evaluated[index].take() {
            Some(evaluated) => (evaluated.state, evaluated.outputs, evaluated.attachment),
            None => (fallback, Vec::new(), None),
        };
        let attachment = attachment.map(|(node, signature, handle)| {
            self.pieces.push(ReplayedPiece { id: node.id.clone(), signature, handle, volume: node.volume, attachment: true, curing: None, orbital_coverage: Vec::new(), membrane_coats: Vec::new(), member_id: None, bounds: [node.bounds.min, node.bounds.max], material: None, certified_stock: None, vibration: None, bore: None, blind_pilot: None });
            node
        });
        let outputs = outputs.into_iter().map(|slot| self.piece_node(slot)).collect();
        let step = &self.scene.steps[index];
        StepNode { id: step.id.clone(), label: step.label.clone(), kind: measure_kind(&step.measure), input: step.input.clone(), enabled: step.enabled, state, attachment, outputs }
    }

    pub fn piece_node(&mut self, slot: usize) -> PieceNode {
        let id = self.id_of(slot);
        let consumer = self.slots[slot].consumer;
        let evaluated_consumer = consumer.filter(|step| *step < self.limit);
        let state = if self.slots[slot].placeholder { PieceState::Pending } else if evaluated_consumer.is_some() { PieceState::Consumed } else { PieceState::Leaf };
        if state == PieceState::Leaf {
            let record = &self.slots[slot].record;
            self.pieces.push(ReplayedPiece { id: id.clone(), signature: self.slots[slot].signature, handle: record.handle.clone(), volume: record.volume, attachment: false, curing: record.curing, orbital_coverage: record.orbital_coverage.clone(), membrane_coats: record.membrane_coats.clone(), member_id: self.slots[slot].member_id.clone(), bounds: [record.bounds.min, record.bounds.max], material: record.material, certified_stock: record.certified_stock.map(|material| (material, [record.bounds.min, record.bounds.max])), vibration: record.vibration, bore: record.bore, blind_pilot: record.blind_pilot });
        }
        let step = consumer.filter(|step| self.scene.steps[*step].input == id).map(|step| Box::new(self.step_node(step, StepState::Pending)));
        let Slot { record, producer, index, .. } = &self.slots[slot];
        PieceNode { id, producer: producer.map(|step| self.scene.steps[step].id.clone()), index: *index as u64, state, volume: record.volume, bounds: record.bounds, step }
    }
}

/// 🌳️ Derives the tree of `scene` up to the replay cursor through `session`, reusing every memoized step whose consumed piece signature
/// is unchanged. Steps run in document order: a subtractive step splits its boolean result into its connected lumps, an attach fuses its
/// component on and exposes it, a disabled step passes its input through as output `#0`, a step past the cursor stays pending (it nests under its input and yields pending placeholder pieces for the outputs later steps reference), a step whose
/// input piece was never produced (or is already consumed) is detached as missing input (never for a step merely past the cursor), an empty cut yields no outputs and a kernel
/// refusal marks the step failed without failing the tree. Only the stock failing to build fails the whole replay.
pub fn replay_tree(session: &mut ProcessKernelReplay, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<ProcessTreeReplay, BrepError> {
    let stock_signature = hash_value(&scene.stock);
    if stock_signature != session.stock_signature {
        session.tables = StepMemo::default();
        session.probe_faces = None;
        session.stock_signature = stock_signature;
    }
    let limit = resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len());
    session.tables.capacity = PROCESS3D_KERNEL_MEMO_CAP.max(scene.steps.len() + 1);
    let stock = match session.tables.get(stock_signature) {
        Some(result) => result.outputs[0].clone(),
        None => {
            let handle = solid_for_spec(session.kernel_mut(), &scene.stock.solid, &scene.stock.pose)?;
            let mut record = record_of(session.kernel(), handle, scene.stock.material)?;
            if scene.stock.material.is_some_and(|material| material.is_concrete()) { record.curing = Some(crate::curing::ConcreteCuringState::default()); }
            record.certified_stock = scene.stock.material.filter(|_| matches!(scene.stock.solid, WorkingSolid::Box { .. })
                && scene.stock.pose.angle == 0.0 && scene.stock.pose.axis.iter().all(|value| value.is_finite()));
            session.tables.insert(stock_signature, Arc::new(StepResult { outputs: vec![record.clone()], component: None, failure: None }));
            record
        }
    };
    let mut assembly = Assembly { scene, limit, slots: vec![Slot { member_id: Some(Arc::from(scene.stock.id.as_str())), signature: stock_signature, record: stock, producer: None, index: 0, consumer: None, placeholder: false }], evaluated: (0..scene.steps.len()).map(|_| None).collect(), pieces: Vec::new(), stock: scene.stock.id.clone() };
    let mut by_id = HashMap::from([(scene.stock.id.clone(), 0usize)]);
    let mut detached = Vec::new();
    let mut failures = Vec::new();
    let mut machine_tools = HashMap::new();
    let mut spot_joints = Vec::new();
    let mut rivet_joints = Vec::new();
    let mut referenced: HashMap<&str, usize> = HashMap::new();
    for step in &scene.steps {
        if let Some((producer, output)) = step.measure.lower_input().and_then(piece_producer) {
            let highest = referenced.entry(producer).or_insert(0);
            *highest = (*highest).max(output);
        }
        if let Some((producer, output)) = piece_producer(&step.input) {
            let highest = referenced.entry(producer).or_insert(0);
            *highest = (*highest).max(output);
        }
    }
    for (index, step) in scene.steps.iter().enumerate() {
        let input = by_id.get(&step.input).copied().filter(|slot| assembly.slots[*slot].consumer.is_none());
        let Some(input) = input else {
            detached.push(assembly.step_node(index, StepState::MissingInput));
            continue;
        };
        assembly.slots[input].consumer = Some(index);
        if index >= limit {
            let (input_signature, input_record) = (assembly.slots[input].signature, assembly.slots[input].record.clone());
            let expected = if step.enabled && matches!(step.measure, ProcessMeasure::NailGunContact { .. }) { 3 } else if step.enabled && matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ScrewGunDrive { .. }) { 2 } else { 1 };
            let count = referenced.get(step.id.as_str()).map_or(expected, |highest| expected.max(highest + 1));
            let outputs = (0..count).map(|output| {
                let record = PieceRecord { volume: 0.0, ..input_record.clone() };
                assembly.slots.push(Slot { member_id: None, signature: output_signature(input_signature, output), record, producer: Some(index), index: output, consumer: None, placeholder: true });
                by_id.insert(piece_id(&step.id, output), assembly.slots.len() - 1);
                assembly.slots.len() - 1
            }).collect();
            assembly.evaluated[index] = Some(Evaluated { state: StepState::Pending, outputs, attachment: None });
            continue;
        }
        let (input_signature, input_record) = (assembly.slots[input].signature, assembly.slots[input].record.clone());
        let mut nail_backing: Option<(usize, Arc<str>)> = None;
        let (state, signatures, results, attachment) = if step.enabled {
            let palletizing = (|| {
                let ProcessMeasure::PalletizeLayer {pickup_bed,destination_pallet,..}=&step.measure else {return Ok(None)};
                let lookup=|id:&str|by_id.get(id).copied().filter(|&i|assembly.slots[i].consumer.is_none()).ok_or("palletizer support is not live");
                let bed=lookup(pickup_bed)?;let pallet=lookup(destination_pallet)?;
                if input==bed||input==pallet||bed==pallet{return Err("palletizer members must be distinct")};
                let source=&assembly.slots[input];let bed_slot=&assembly.slots[bed];let pallet_slot=&assembly.slots[pallet];
                let member=source.member_id.as_deref().ok_or("palletizer source has no member")?;let bed_member=bed_slot.member_id.as_deref().ok_or("pickup bed has no member")?;let pallet_member=pallet_slot.member_id.as_deref().ok_or("destination pallet has no member")?;
                if member==bed_member||member==pallet_member||bed_member==pallet_member{return Err("palletizer members must have distinct physical identity")};
                if source.record.certified_stock.is_none()||bed_slot.record.certified_stock.is_none()||pallet_slot.record.certified_stock.is_none(){return Err("palletizer members must be certified aligned boxes")};
                if joined_member(member,&spot_joints,&rivet_joints){return Err("joined members cannot move individually")};
                let bounds=|slot:&Slot|[slot.record.bounds.min,slot.record.bounds.max];
                let occupied=assembly.slots.iter().enumerate().filter(|(i,s)|*i!=input&&*i!=bed&&*i!=pallet&&s.consumer.is_none()).map(|(_,s)|bounds(s));
                let plan=certified_palletizer(bounds(source),bounds(bed_slot),bounds(pallet_slot),&step.measure,occupied)?;
                Ok(Some((plan,bed_slot.signature,pallet_slot.signature)))
            })();
            let joint = (|| {
                let ProcessMeasure::SpotWeld { lower_input, .. } = &step.measure else { return Ok(None); };
                let lower = by_id.get(lower_input).map(|&slot| &assembly.slots[slot])
                    .filter(|slot| slot.consumer.is_none()).ok_or("lower weld input is not a live member")?;
                let upper = &assembly.slots[input];
                let witness = |slot: &Slot| slot.record.certified_stock.map(|material| {
                    (material, [slot.record.bounds.min, slot.record.bounds.max])
                });
                let (lower_material, lower_bounds) = witness(lower).ok_or("lower weld input is not a certified sheet")?;
                let (upper_material, upper_bounds) = witness(upper).ok_or("upper weld input is not a certified sheet")?;
                let lower_id = lower.member_id.as_ref().ok_or("lower weld input has no member identity")?;
                let upper_id = upper.member_id.as_ref().ok_or("upper weld input has no member identity")?;
                spot_joint(&step.id, &step.measure, (lower_id, lower_material, lower_bounds), (upper_id, upper_material, upper_bounds))
                    .map(|weld| Some((weld, lower.signature)))
            })();
            let rivet = (|| {
                let ProcessMeasure::BlindRivet { lower_input, pose, .. } = &step.measure else { return Ok(None); };
                let lower_index = by_id.get(lower_input).copied()
                    .filter(|&slot| assembly.slots[slot].consumer.is_none()).ok_or("lower rivet input is not a live member")?;
                let lower = &assembly.slots[lower_index];
                let upper = &assembly.slots[input];
                let lower_member = lower.member_id.as_ref().ok_or("lower rivet input has no member identity")?;
                let upper_member = upper.member_id.as_ref().ok_or("upper rivet input has no member identity")?;
                if lower_member == upper_member { return Err("the rivet must join distinct physical members"); }
                let lower_sheet = RivetSheet { id: lower_input, material: lower.record.material.ok_or("lower rivet material is unknown")?,
                    bore: lower.record.bore.as_ref().ok_or("lower rivet input has no certified bore")? };
                let upper_sheet = RivetSheet { id: &step.input, material: upper.record.material.ok_or("upper rivet material is unknown")?,
                    bore: upper.record.bore.as_ref().ok_or("upper rivet input has no certified bore")? };
                let tool = tool_from_measure(&step.measure).ok_or("expected an installed blind rivet")?;
                let occupied = assembly.slots.iter().enumerate()
                    .filter(|(index, slot)| *index != input && *index != lower_index && slot.consumer.is_none())
                    .map(|(_, slot)| [slot.record.bounds.min, slot.record.bounds.max]);
                let plan = resolve_rivet_pair(lower_sheet, upper_sheet, tool, pose, occupied)?;
                let record = RivetJoint { step_id: step.id.clone(), lower_member: Arc::clone(lower_member), upper_member: Arc::clone(upper_member),
                    sleeve_member: piece_id(&step.id, 1), axis: plan.center, grip: plan.grip };
                Ok(Some((plan, record, lower.signature)))
            })();
            let nailing = (|| {
                let ProcessMeasure::NailGunContact { backing_input, .. } = &step.measure else { return Ok(None); };
                let backing_index=by_id.get(backing_input).copied()
                    .filter(|&slot| assembly.slots[slot].consumer.is_none())
                    .ok_or("nail backing is not a live member")?;
                let board=&assembly.slots[input]; let backing=&assembly.slots[backing_index];
                let board_member=board.member_id.as_ref().ok_or("nail board has no physical identity")?;
                let backing_member=backing.member_id.as_ref().ok_or("nail backing has no physical identity")?;
                let distinct=input!=backing_index && board_member!=backing_member;
                if joined_member(board_member,&spot_joints,&rivet_joints) || joined_member(backing_member,&spot_joints,&rivet_joints) {
                    return Err("joined members cannot be nailed individually");
                }
                let occupied=assembly.slots.iter().enumerate()
                    .filter(|(i,slot)|*i!=input && *i!=backing_index && slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                let (plan,nail)=certified_nail_gun(&board.record,&backing.record,distinct,&step.measure,occupied)?;
                Ok(Some((plan,nail,backing_index,backing.signature,Arc::clone(backing_member))))
            })();
            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));
            let step_signature = match &nailing { Ok(Some((_,_,_,signature,_)))=>combine(step_signature,*signature), _=>step_signature };
            let step_signature = match &palletizing {Ok(Some((_,bed,pallet)))=>combine(combine(step_signature,*bed),*pallet),_=>step_signature};
            let step_signature = match &joint {
                Ok(Some((_, lower_signature))) => combine(step_signature, *lower_signature),
                _ => step_signature,
            };
            let step_signature = match &rivet {
                Ok(Some((_, _, lower_signature))) => combine(step_signature, *lower_signature),
                _ => step_signature,
            };
            let validation = semio_s_artifact_process_process3d_model::snapshot::validate_routed_step(&scene.stock.id, &scene.stock.solid, &scene.stock.pose, &step.input, &step.measure);
            let validation = validation.and_then(|()| member_bounds(&step.measure, assembly.slots.iter()
                .filter(|slot| slot.consumer.is_none() || slot.consumer == Some(index))
                .map(|slot| [slot.record.bounds.min, slot.record.bounds.max])).map(|_| ()));
            let validation = validation.and_then(|()| joint.as_ref().map(|_| ()).map_err(|reason| *reason));
            let validation = validation.and_then(|()| rivet.as_ref().map(|_| ()).map_err(|reason| *reason));
            let validation = validation.and_then(|()| nailing.as_ref().map(|_| ()).map_err(|reason| *reason));
            let validation = validation.and_then(|()| palletizing.as_ref().map(|_| ()).map_err(|reason| *reason));
            let validation = validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::TwistDrill { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material,[input_record.bounds.min,input_record.bounds.max]));
                let plan = certified_twist_drill(stock,&step.measure)?;
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min,slot.record.bounds.max]);
                twist_drill_clear(&plan,occupied).then_some(()).ok_or("a neighboring member blocks the drill travel")
            });
            let validation = validation.and_then(|()| {
                let ProcessMeasure::MoveMember { offset } = &step.measure else { return Ok(()); };
                let source = &assembly.slots[input];
                let member = source.member_id.as_deref().ok_or("move requires a physical member")?;
                if !movable_member(input_record.material, input_record.certified_stock.is_some(), input_record.bore.is_some()) {
                    return Err("move requires a certified blank or a certified through-bored sheet");
                }
                if joined_member(member, &spot_joints, &rivet_joints) { return Err("joined members cannot move individually"); }
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                translated_member_bounds([input_record.bounds.min, input_record.bounds.max], *offset, occupied)
                    .map(|_| ()).ok_or("invalid or obstructed member travel")
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::DadoCut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material,[input_record.bounds.min,input_record.bounds.max]));
                let (plan,radius) = certified_dado(stock,&step.measure)?;
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min,slot.record.bounds.max]);
                dado_travel_is_clear(plan,radius,occupied).then_some(()).ok_or("a neighboring member blocks the cutter sweep")
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::PlungeGroove { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let (tool,plan)=certified_plunge(stock,&step.measure)?;
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none())
                    .map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                plunge_travel_is_clear(&plan,tool,occupied).then_some(()).ok_or("a neighboring member blocks the blade sweep")
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min,input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min,slot.record.bounds.max]);
                certified_horizontal_band(stock,&step.measure,occupied).map(|_| ())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::ChainBarCrosscut { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none())
                    .map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_chain_crosscut(stock,&step.measure,occupied).map(|_|())
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_diamond_wire(stock, &step.measure, occupied).map(|_| ())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::ColdSawCrosscut { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_cold_saw(stock,&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::TableRip { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none())
                    .map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_table_rip(stock,&step.measure,occupied).map(|_|())
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::CircularCrosscut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_circular_crosscut(stock, &step.measure, occupied).map(|_| ())
            });
            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::SlidingMiter { .. }){return Ok(())}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_sliding_miter(stock,&step.measure,occupied).map(|_|())
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_drum_planer(stock, &step.measure, occupied).map(|_| ())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::OrbitalSand { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_orbital(stock,&step.measure,occupied).map(|_| ())
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::PocketJigDrill { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_pocket_jig(stock, &step.measure, occupied).map(|_| ())
            });
            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::WallSawPanel { .. }){return Ok(())}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_wall_saw_panel(stock,&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::DiamondPowerCrosscut { .. }){return Ok(());}
                let other:Vec<_>=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).collect();
                if !diamond_power_supports_live(&step.measure,other.iter().map(|slot|([slot.record.bounds.min,slot.record.bounds.max],slot.record.certified_stock.is_some()))){return Err("two live certified support members are required");}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));certified_diamond_power(stock,&step.measure,other.iter().map(|slot|[slot.record.bounds.min,slot.record.bounds.max])).map(|_| ())
            });
            let validation=validation.and_then(|()| {if !matches!(step.measure,ProcessMeasure::ForstnerBore { .. }) {return Ok(());}let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);certified_forstner_bore(stock,&step.measure,occupied).map(|_|())});
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::AngleGrinderParting { .. }){return Ok(());}
                let other:Vec<_>=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).collect();
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));certified_angle_grinder(stock,&step.measure,other.iter().map(|slot|[slot.record.bounds.min,slot.record.bounds.max])).map(|_| ())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::BiscuitJoinerSlot { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_biscuit_slot(stock,&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::PillarCounterbore { .. }) {return Ok(());}
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_pillar_counterbore(input_record.material,input_record.bore.as_ref(),&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::WallChaserTwinKerf { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_wall_chaser(stock,&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::HollowChiselMortise { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_hollow_chisel_mortise(stock,&step.measure,occupied).map(|_|())
            });
            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::CuringCompoundSpray { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().enumerate().filter(|(index, slot)| *index != input && slot.consumer.is_none())
                    .map(|(_, slot)| [slot.record.bounds.min, slot.record.bounds.max]);
                crate::curing_compound::certified_spray(stock, &step.measure, occupied, &input_record.membrane_coats).map(|_| ())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::RotaryHammerAnchorBore { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_rotary_hammer(stock,&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {if !matches!(step.measure,ProcessMeasure::FloorSawCrosscut { .. }){return Ok(());}let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none()).map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);certified_floor_saw(stock,&step.measure,occupied).map(|_|())});
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::ScrewGunDrive { .. }) {return Ok(());}
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_wood_screw_drive(input_record.material,input_record.blind_pilot,&step.measure,occupied).map(|_|())
            });
            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::CncRouterSlotRoute { .. }) { return Ok(()); }
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_cnc_slot(stock,&step.measure,occupied).map(|_|())
            });
            let result = if let Err(reason) = validation {
                Arc::new(StepResult { outputs: Vec::new(), component: None, failure: Some(BrepError::InvalidInput(reason.into())) })
            } else {
                match session.tables.get(step_signature) {
                    Some(result) => result,
                    None => {
                        let executed = if let Ok(Some((plan,nail,backing,_,_))) = &nailing {
                            nail_gun_result(session.kernel_mut(), &input_record, &assembly.slots[*backing].record, &step.measure, plan, *nail)
                        } else if let Ok(Some((plan, _, _))) = &palletizing {
                            let offset=std::array::from_fn(|i|plan.destination[0][i]-input_record.bounds.min[i]);
                            moved_member(session.kernel_mut(),&input_record,offset).map(|moved|StepResult{outputs:vec![moved],component:None,failure:None})
                        } else if let Ok(Some((plan, _, _))) = &rivet {
                            rivet_result(session.kernel_mut(), &input_record, plan)
                        } else {
                            run_step(session.kernel_mut(), &input_record, &scene.stock.pose, &step.measure, step.origin.as_ref())
                        };
                        let result = Arc::new(executed.unwrap_or_else(|error| StepResult { outputs: Vec::new(), component: None, failure: Some(error) }));
                        session.tables.insert(step_signature, Arc::clone(&result));
                        result
                    }
                }
            };
            if result.failure.is_none() {
                if let Ok(Some((_,_,backing,_,member))) = &nailing {
                    nail_backing=Some((*backing,Arc::clone(member)));
                }
            }
            if let Some(error) = &result.failure {
                failures.push((step.id.clone(), error.clone()));
            } else if let Ok(Some((joint, _))) = joint {
                spot_joints.push(joint);
            }
            if result.failure.is_none() {
                if let Ok(Some((_, record, _))) = rivet { rivet_joints.push(record); }
            }
            if result.failure.is_none() && matches!(step.measure, ProcessMeasure::ToolChange { .. }) {
                let origin = step.origin.as_ref().expect("successful tool change has a changer origin");
                let ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, .. } = &step.measure else { unreachable!() };
                let (index, radius) = selected_rack_tool(*tool_index)?;
                machine_tools.insert(origin.machine_id.clone(), InstalledTool { index, radius, calibrated_length: flange_offset + probe_radius });
            }
            let attachment = result.component.as_ref().map(|component| (AttachmentNode { id: attachment_id(&step.id), step: step.id.clone(), volume: component.volume, bounds: component.bounds }, component_signature(step_signature), component.handle.clone()));
            let signatures = (0..result.outputs.len()).map(|output| output_signature(step_signature, output)).collect::<Vec<_>>();
            (if result.failure.is_some() { StepState::Failed } else { StepState::Evaluated }, signatures, result.outputs.clone(), attachment)
        } else {
            (StepState::Disabled, vec![input_signature], vec![input_record], None)
        };
        if state==StepState::Failed && matches!(step.measure,ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::CncRouterSlotRoute { .. }) {assembly.slots[input].consumer=None;}
        if let Some((backing,_))=&nail_backing { assembly.slots[*backing].consumer=Some(index); }
        let carries_member = results.len() == 1 || matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::NailGunContact { .. });
        let input_member = assembly.slots[input].member_id.clone();
        let outputs = results.into_iter().zip(signatures).enumerate().map(|(output, (record, signature))| {
            let id = piece_id(&step.id, output);
            let member_id = if output == 0 && carries_member { input_member.clone() } else if output == 1 && nail_backing.is_some() { nail_backing.as_ref().map(|(_,member)|Arc::clone(member)) } else { Some(Arc::from(id.as_str())) };
            assembly.slots.push(Slot { member_id, signature, record, producer: Some(index), index: output, consumer: None, placeholder: false });
            let slot = assembly.slots.len() - 1;
            by_id.insert(id, slot);
            slot
        }).collect();
        assembly.evaluated[index] = Some(Evaluated { state, outputs, attachment });
    }
    let root = assembly.piece_node(0);
    let leaves = assembly.pieces.iter().filter(|piece| !piece.attachment).map(|piece| piece.id.clone()).collect();
    for joint in &mut spot_joints {
        let intact = |id: &str, bounds| assembly.pieces.iter().filter(|piece| !piece.attachment).any(|piece| {
            piece.member_id() == Some(id) && piece.certified_bounds(StockMaterial::MildSteel) == Some(bounds)
        });
        joint.verified = intact(&joint.lower_member, joint.lower_bounds) && intact(&joint.upper_member, joint.upper_bounds);
    }
    Ok(ProcessTreeReplay { tree: ProcessTree { root, leaves, detached }, pieces: assembly.pieces, failures, machine_tools, spot_joints, rivet_joints })
}
//#endregion 🔖️Replay

pub fn resolve_rivet_pair<'a>(
    lower: RivetSheet<'a, '_>, upper: RivetSheet<'a, '_>, tool: BlindRivetTool, pose: &Pose,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<BlindRivetPlan<'a>, &'static str> {
    let center = [pose.position[0], pose.position[1]];
    let levels = [lower.bore.origin[2], upper.bore.origin[2] + upper.bore.dimensions[2]];
    let access = rivet_access(center, levels, tool, occupied).ok_or("a neighboring member obstructs the rivet bore")?;
    resolve_blind_rivet(lower, upper, tool, access, pose)
        .ok_or("rivet requires coaxial through-bores, contact, rated grip and clear setting travel")
}

/// 🔩️ Resolves a selected pair of distinct live bores and admits the tool against neighboring members.
pub fn certified_wood_screw_drive(material:Option<StockMaterial>,witness:Option<BlindPilotWitness>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::wood_screw_gun::Plan,&'static str>{let pilot=witness.ok_or("wood screw requires a replay-certified blind pilot")?;let p=crate::wood_screw_gun::Pilot{center:pilot.center,radius:pilot.radius,depth:pilot.depth,tip_depth:pilot.tip_depth,certified:true};semio_s_artifact_process_process3d_machine_planning::recipe_adapters::certified_wood_screw_drive(material,pilot.stock,p,measure,occupied)}
