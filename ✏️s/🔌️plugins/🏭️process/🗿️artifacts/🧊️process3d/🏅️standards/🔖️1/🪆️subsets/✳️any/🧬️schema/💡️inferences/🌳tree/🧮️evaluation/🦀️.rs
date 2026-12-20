//! 🔭️ Tree preview — replay sessions for previews and the placement/validation queries (`*_at`) over the kernel replay owned by
//! [`semio_s_artifact_process_process3d_kernel_replay`]. Schema: [`../🔣️.json`](../🔣️.json); design: ticket `26/12/10/PROCESS-ARTIFACT-STEP-TREE`.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use super::*;
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessWorkingScene};
use semio_framework_3d_brep_engine::{Brep, BrepError, BrepKernel, GeometryHandle};
use std::collections::{HashMap, VecDeque};

/// 🕳️ Tessellation tolerance for preview meshes and exports.
const PROCESS3D_TESSELLATION_TOLERANCE: f64 = 0.05;

pub fn replay_process(session: &mut ProcessKernelReplay, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<GeometryHandle>, BrepError> {
    let replayed = replay_tree(session, scene, resolved_up_to)?;
    replayed.require_no_failure()?;
    let handle = replayed.leaves().next().map(|piece| piece.handle.clone());
    Ok(handle)
}

fn mesh_from_handle(kernel: &Brep, handle: &GeometryHandle) -> Result<semio_plugin::MeshData, BrepError> {
    let mesh = kernel.tessellate(handle, PROCESS3D_TESSELLATION_TOLERANCE)?;
    if mesh.index.is_empty() {
        return Err(BrepError::Operation("process solid tessellated without faces".into()));
    }
    let face_groups: Vec<(u32, u32, u32)> = mesh.face_groups.iter().map(|group| (group.entity_id.parse().unwrap_or(0), group.start, group.count)).collect();
    Ok(semio_plugin::mesh_from_indexed_with_face_groups(&mesh.position, &mesh.normal, &mesh.index, &face_groups))
}
use semio_s_artifact_process_process3d_kernel_replay::evaluation::*;

use crate::blind_rivet::{BlindRivetPlan, BlindRivetTool, RivetSheet, snap_rivet_pose};

use crate::tree::{ProcessTree};
use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, ProfileProcess, StockMaterial};

use crate::through_profile::{ProfileLinePlan};
use crate::annular_drilling::{AnnularDrillPlan};
use crate::band_saw::{snap_band_saw_edge, BandSawPlan};
use crate::press_brake::{AirBendPlan};
use crate::shear::{ShearPlan};
use crate::move_member::translated_member_bounds;
use crate::dado::{DadoPlan, dado_travel_is_clear};
use crate::table_rip::RipPlan;
use crate::chain_bar::ChainPlan;
use crate::cold_saw::ColdSawPlan;
use crate::wall_saw::{WallSawPlan};
use crate::sliding_miter::{MiterPlan};
use semio_s_artifact_process_process3d_machine_planning::planer::PlanerPlan;
use crate::pocket_jig::PocketJigPlan;

use crate::circular::{CircularPlan, circular_approach};
use crate::diamond_wire::DiamondWirePlan;
use crate::horizontal_band::MetalBandsawPlan;
use crate::plunge_groove::{PlungePlan, PlungeTool, plunge_travel_is_clear};
use semio_s_artifact_process_process3d_machine_planning::cnc_router_boundary::{certified_cnc_slot};
use semio_s_artifact_process_process3d_machine_planning::rotary_hammer_boundary::{certified_rotary_hammer};
use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::{certified_floor_saw,certified_hollow_chisel_mortise,certified_wall_chaser,certified_pillar_counterbore,installed_angle_grinder,certified_angle_grinder,certified_forstner_bore,certified_biscuit_slot,certified_sliding_miter,installed_drum_planer,certified_drum_planer,certified_pocket_jig,certified_orbital,installed_diamond_power,certified_diamond_power,diamond_power_supports_live,installed_circular_tool,certified_circular_crosscut,certified_diamond_wire,certified_table_rip,certified_chain_crosscut,certified_cold_saw,certified_horizontal_band,certified_plunge,certified_dado};
use crate::twist_drill::{TwistDrillPlan, twist_drill_clear};
use crate::vibration::{VibrationProgress};

/// 🔻 Proves the exact selected live input before countersink preview or commit.
pub fn validate_countersink_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.validate_countersink_at(scene, cursor, input, measure))
}

/// ⚡️ The material support of a verified spot weld between two physical members.

/// 📦️ Resolves three explicitly selected live member revisions before transport.
pub fn palletizer_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::palletizer::PalletizerPlan,BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;
  let ProcessMeasure::PalletizeLayer {pickup_bed,destination_pallet,..}=measure else{return Err(BrepError::InvalidInput("expected palletizer".into()))};
  let get=|id:&str|tree.leaves().find(|p|p.id==id).ok_or_else(||BrepError::InvalidInput("palletizer member is not live".into()));
  let source=get(input)?;let bed=get(pickup_bed)?;let pallet=get(destination_pallet)?;
  let ids=[source.member_id(),bed.member_id(),pallet.member_id()];if ids.iter().any(Option::is_none)||ids[0]==ids[1]||ids[0]==ids[2]||ids[1]==ids[2]||source.certified_stock.is_none()||bed.certified_stock.is_none()||pallet.certified_stock.is_none(){return Err(BrepError::InvalidInput("three distinct certified box members required".into()))};
  if joined_member(ids[0].unwrap(),&tree.spot_joints,&tree.rivet_joints){return Err(BrepError::InvalidInput("joined members cannot move individually".into()))};
  let occupied=tree.leaves().filter(|other|other.id!=input&&other.id.as_str()!=pickup_bed.as_str()&&other.id.as_str()!=destination_pallet.as_str()).map(|p|p.bounds);
  certified_palletizer(source.bounds,bed.bounds,pallet.bounds,measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))
 });preview.replay.retire_unreferenced();result})
}

/// 🔑️ Binds all three live member revisions and the effective cursor.
pub fn palletizer_revision_at(snapshot:&semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot,cursor:Option<usize>,source:&str,measure:&ProcessMeasure)->Option<([u64;3],usize)>{
 let ProcessMeasure::PalletizeLayer{pickup_bed,destination_pallet,..}=measure else{return None};let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(source).and_then(|(id,_)|scene.steps.iter().position(|s|s.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,&scene,Some(cursor)).ok().and_then(|tree|{tree.require_no_failure().ok()?;let get=|id:&str|tree.leaves().find(|p|p.id==id);let a=get(source)?;let b=get(pickup_bed)?;let c=get(destination_pallet)?;let ids=[a.member_id()?,b.member_id()?,c.member_id()?];if ids[0]==ids[1]||ids[0]==ids[2]||ids[1]==ids[2]||a.certified_stock.is_none()||b.certified_stock.is_none()||c.certified_stock.is_none(){return None}Some(([a.signature,b.signature,c.signature],cursor))});preview.replay.retire_unreferenced();result})
}
/// 🎯️ Requires an interior pick on the selected destination pallet's top face.
pub fn palletizer_target_at(scene:&ProcessWorkingScene,cursor:usize,source:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::palletizer::PalletizerPlan),BrepError>{
 let id=match &measure{ProcessMeasure::PalletizeLayer{destination_pallet,..}=>destination_pallet.clone(),_=>return Err(BrepError::InvalidInput("expected palletizer".into()))};
 let valid=ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let pallet=tree.leaves().find(|p|p.id==id).ok_or_else(||BrepError::InvalidInput("destination pallet is not live".into()))?;let [lo,hi]=pallet.bounds;let tol=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);Ok(pointer.into_iter().all(f64::is_finite)&&(pointer[2]-hi[2]).abs()<=tol&&pointer[0]>lo[0]&&pointer[0]<hi[0]&&pointer[1]>lo[1]&&pointer[1]<hi[1])});preview.replay.retire_unreferenced();result})?;if !valid{return Err(BrepError::InvalidInput("pick inside the selected pallet top".into()))}let ProcessMeasure::PalletizeLayer{station,..}=&mut measure else{unreachable!()};*station=[pointer[0],pointer[1]];let plan=palletizer_placement_at(scene,cursor,source,&measure)?;Ok((measure,plan))
}

/// 🔍️ Uses the same two live members and electrode admission as spot-weld replay.
pub fn validate_spot_weld_at(scene: &ProcessWorkingScene, cursor: usize, upper_input: &str, measure: &ProcessMeasure) -> Result<SpotJoint, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let ProcessMeasure::SpotWeld { lower_input, .. } = measure else {
                return Err(BrepError::InvalidInput("expected a resistance spot weld".into()));
            };
            let witness = |id: &str| {
                let piece = tree.leaves().find(|piece| piece.id == id)?;
                let (material, bounds) = piece.certified_stock?;
                Some((piece.member_id.as_ref()?, material, bounds))
            };
            let lower = witness(lower_input).ok_or_else(|| BrepError::InvalidInput("lower weld input is not a live certified sheet".into()))?;
            let upper = witness(upper_input).ok_or_else(|| BrepError::InvalidInput("upper weld input is not a live certified sheet".into()))?;
            spot_joint("", measure, lower, upper).map_err(|reason| BrepError::InvalidInput(reason.into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🔧️ Orders two selected live sheet revisions by exact face contact and resolves their installed tool.
pub fn preview_spot_weld_at(scene: &ProcessWorkingScene, cursor: usize, inputs: [&str; 2], mut measure: ProcessMeasure) -> Result<(String, ProcessMeasure, SpotJoint), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let witness = |id: &str| {
                let piece = tree.leaves().find(|piece| piece.id == id)?;
                let (material, bounds) = piece.certified_stock?;
                Some((piece.member_id.as_ref()?, material, bounds))
            };
            let first = witness(inputs[0]).ok_or_else(|| BrepError::InvalidInput("first weld input is not a live certified sheet".into()))?;
            let second = witness(inputs[1]).ok_or_else(|| BrepError::InvalidInput("second weld input is not a live certified sheet".into()))?;
            let (lower_input, upper_input, lower, upper) = if first.2[1][2] == second.2[0][2] {
                (inputs[0], inputs[1], first, second)
            } else {
                (inputs[1], inputs[0], second, first)
            };
            let ProcessMeasure::SpotWeld { lower_input: persisted, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected a resistance spot weld".into()));
            };
            *persisted = lower_input.into();
            let joint = spot_joint("", &measure, lower, upper).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((upper_input.into(), measure, joint))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

pub fn blind_rivet_plan_at<'a>(
    scene: &ProcessWorkingScene, cursor: usize, inputs: [&'a str; 2], tool: BlindRivetTool, pose: &Pose,
) -> Result<BlindRivetPlan<'a>, BrepError> {
    rivet_at(scene, cursor, inputs, tool, pose, false).map(|(plan, _)| plan)
}

/// 🎯️ Resolves the installed tool at the snapped upper opening shared by preview and commit.
pub fn blind_rivet_preview_at<'a>(
    scene: &ProcessWorkingScene, cursor: usize, inputs: [&'a str; 2], tool: BlindRivetTool, pointer: &Pose,
) -> Result<(BlindRivetPlan<'a>, Pose), BrepError> {
    rivet_at(scene, cursor, inputs, tool, pointer, true)
}

fn rivet_at<'a>(
    scene: &ProcessWorkingScene, cursor: usize, inputs: [&'a str; 2], tool: BlindRivetTool, pose: &Pose, snap: bool,
) -> Result<(BlindRivetPlan<'a>, Pose), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let witness = |id: &str| {
                let piece = tree.leaves().find(|piece| piece.id == id)?;
                Some((piece.member_id.as_ref()?, piece.material?, piece.bore.as_ref()?))
            };
            let (first_member, first_material, first_bore) = witness(inputs[0])
                .ok_or_else(|| BrepError::InvalidInput("first rivet input needs a live certified through-bore".into()))?;
            let (second_member, second_material, second_bore) = witness(inputs[1])
                .ok_or_else(|| BrepError::InvalidInput("second rivet input needs a live certified through-bore".into()))?;
            if first_member == second_member {
                return Err(BrepError::InvalidInput("the rivet must join distinct physical members".into()));
            }
            let first = RivetSheet { id: inputs[0], material: first_material, bore: first_bore };
            let second = RivetSheet { id: inputs[1], material: second_material, bore: second_bore };
            let (lower, upper) = if first_bore.origin[2] < second_bore.origin[2] { (first, second) } else { (second, first) };
            let occupied = tree.leaves().filter(|piece| !inputs.contains(&piece.id.as_str())).map(|piece| piece.bounds);
            let resolved = if snap {
                snap_rivet_pose(lower.bore, upper.bore, tool, pose)
                    .ok_or_else(|| BrepError::Operation("choose the selected upper bore".into()))?
            } else { pose.clone() };
            let pose = &resolved;
            resolve_rivet_pair(lower, upper, tool, pose, occupied).map_err(|reason| BrepError::Operation(reason.into()))
                .map(|plan| (plan, resolved))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧭️ Fits the upright rip blade at a selected top-face station.
pub fn table_rip_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,
    mut measure:ProcessMeasure,pointer:[f64;3],
) -> Result<(ProcessMeasure,RipPlan),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("table rip input is not a live piece".into()))?;
            let ProcessMeasure::TableRip { station,fence,feed,radius,exposure,knife_gap,knife_length,.. }=&mut measure else {
                return Err(BrepError::InvalidInput("expected an installed table rip".into()));
            };
            let [minimum,maximum]=piece.bounds;
            let top=maximum[2];
            let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0)).min((top-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>pick_tolerance
                ||pointer[0]<minimum[0]||pointer[0]>maximum[0] {
                return Err(BrepError::InvalidInput("pick a rip station on the selected top face".into()));
            }
            let reach=(*exposure*(2.0**radius-*exposure)).sqrt();
            let clearance=2.0*annular_drill_tolerance();
            *station=pointer[1];*fence=maximum[1];
            *feed=[minimum[0]-reach-clearance,maximum[0]+reach+*knife_gap+*knife_length+clearance];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            let plan=certified_table_rip(piece.certified_stock,&measure,occupied)
                .map_err(|error|BrepError::InvalidInput(error.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧭️ Fits the chain bar to a selected top-face station and proves entry and exit.
pub fn chain_crosscut_placement_at(
    scene: &ProcessWorkingScene, cursor: usize,input: &str,
    mut measure: ProcessMeasure,pointer:[f64;3],
) -> Result<(ProcessMeasure,ChainPlan),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("chain crosscut input is not a live piece".into()))?;
            let ProcessMeasure::ChainBarCrosscut { station,feed,bar_width,.. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected an installed chain bar".into()));
            };
            let [minimum,maximum]=piece.bounds;
            let top=maximum[2];
            let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0))
                .min((top-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>pick_tolerance
                ||pointer[0]<minimum[0]||pointer[0]>maximum[0] {
                return Err(BrepError::InvalidInput("pick a crosscut station on the selected top face".into()));
            }
            *station=pointer[1];
            *feed=[minimum[0]-*bar_width,maximum[0]+*bar_width];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            let plan=certified_chain_crosscut(piece.certified_stock,&measure,occupied)
                .map_err(|error|BrepError::InvalidInput(error.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🔑️ Binds a fixture to its selected live source and effective replay cursor.
pub fn wall_saw_panel_source_signature(snapshot:&semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot,cursor:Option<usize>,input:&str)->Option<(u64,usize)>{
 let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
 let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
 let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,&scene,Some(cursor)).ok().and_then(|tree|{tree.require_no_failure().ok()?;Some((tree.leaves().find(|p|p.id==input)?.signature,cursor))});preview.replay.retire_unreferenced();result})
}

/// 🧭️ Selects a strict interior station on the front face of the selected panel.
pub fn wall_saw_panel_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,WallSawPlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{
  let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
   tree.require_no_failure()?;
   let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("wall saw input is not a live piece".into()))?;
   let [lo,hi]=piece.bounds;let tol=(8.0*f32::EPSILON as f64*lo[1].abs().max(1.0)).min((hi[1]-lo[1])*0.001);
   if !pointer.into_iter().all(f64::is_finite)||(pointer[1]-lo[1]).abs()>tol||pointer[0]<=lo[0]||pointer[0]>=hi[0]||pointer[2]<=lo[2]||pointer[2]>=hi[2]{return Err(BrepError::InvalidInput("pick a station inside the selected front face".into()))}
   let ProcessMeasure::WallSawPanel {front,station,..}=&mut measure else{return Err(BrepError::InvalidInput("expected a wall saw panel".into()))};
   *front=lo[1];*station=pointer[0];
   let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
   let plan=certified_wall_saw_panel(piece.certified_stock,&measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))?;Ok((measure,plan))
  });preview.replay.retire_unreferenced();result
 })
}

/// 🧭️ Fits the aligned wire fixture to a top-face station on selected cured concrete.
pub fn diamond_wire_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, DiamondWirePlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("diamond-wire input is not a live piece".into()))?;
            let ProcessMeasure::DiamondWireCrosscut { station, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected an installed diamond wire".into()));
            };
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0)).min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance
                || pointer[1] < minimum[1] || pointer[1] > maximum[1] {
                return Err(BrepError::InvalidInput("pick a diamond-wire station on the selected top face".into()));
            }
            *station = pointer[0];
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_diamond_wire(piece.certified_stock, &measure, occupied)
                .map_err(|error| BrepError::InvalidInput(error.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🪚️ Fits the installed cold saw at a square station on the selected live bar.
pub fn cold_saw_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,ColdSawPlan),BrepError>{
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("cold saw input is not a live piece".into()))?;
            let ProcessMeasure::ColdSawCrosscut {station,..}=&mut measure else{return Err(BrepError::InvalidInput("expected a cold saw crosscut".into()))};
            let [minimum,maximum]=piece.bounds;let z=maximum[2];let pick_tolerance=(8.0*f32::EPSILON as f64*z.abs().max(1.0)).min((z-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-z).abs()>pick_tolerance||pointer[0]<minimum[0]||pointer[0]>maximum[0] {return Err(BrepError::InvalidInput("pick the crosscut station on the selected top face".into()));}
            *station=pointer[1];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            let plan=certified_cold_saw(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();result
    })
}

/// 📍 Normalizes the selected top-face datum and certifies the pocket-jig placement.
pub fn pocket_jig_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, PocketJigPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("pocket jig input is not a live piece".into()))?;
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0))
                .min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance {
                return Err(BrepError::InvalidInput("pick the top of the selected timber".into()));
            }
            let ProcessMeasure::PocketJigDrill { entry, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected an installed pocket jig".into()));
            };
            *entry = [pointer[0], pointer[1], top];
            let occupied = tree.leaves().filter(|other| other.id != input)
                .map(|other| other.bounds);
            let plan = certified_pocket_jig(piece.certified_stock, &measure, occupied)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧭️ Fits the installed cutter and supports to a selected timber top face.
pub fn drum_planer_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, PlanerPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("planer input is not a live piece".into()))?;
            let (tool, _, _) = installed_drum_planer(&measure)
                .ok_or_else(|| BrepError::InvalidInput("expected an installed drum planer".into()))?;
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0)).min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance
                || (0..2).any(|axis| pointer[axis] < minimum[axis] || pointer[axis] > maximum[axis]) {
                return Err(BrepError::InvalidInput("pick the selected timber face to start planing".into()));
            }
            let axis = minimum[0] + (maximum[0] - minimum[0]) * 0.5;
            let advance = (tool.depth * (2.0 * tool.radius - tool.depth)).sqrt() + 2.0 * annular_drill_tolerance();
            let pass = [minimum[1] - advance, maximum[1] + advance];
            match &mut measure {
                ProcessMeasure::ThicknesserPass { axis_x, feed, .. } => { *axis_x = axis; *feed = pass; }
                ProcessMeasure::JointerPass { axis_x, fence_x, feed, .. } => { *axis_x = axis; *fence_x = maximum[0]; *feed = pass; }
                _ => unreachable!(),
            }
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_drum_planer(piece.certified_stock, &measure, occupied)
                .map_err(|error| BrepError::InvalidInput(error.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧭️ Proves a complete bevel feed after the operator chooses a top-face station.
pub fn circular_crosscut_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, CircularPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("circular-saw input is not a live piece".into()))?;
            let (tool, _) = installed_circular_tool(&measure)
                .ok_or_else(|| BrepError::InvalidInput("expected an installed portable circular saw".into()))?;
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0)).min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance
                || pointer[1] < minimum[1] || pointer[1] > maximum[1] {
                return Err(BrepError::InvalidInput("pick a crosscut station on the selected top face".into()));
            }
            let ProcessMeasure::CircularCrosscut { station, feed, .. } = &mut measure else { unreachable!() };
            let approach = circular_approach(tool) + 2.0 * annular_drill_tolerance();
            *station = pointer[0];
            *feed = [minimum[1] - approach, maximum[1] + approach];
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_circular_crosscut(piece.certified_stock, &measure, occupied)
                .map_err(|error| BrepError::InvalidInput(error.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧭️ Fits an explicitly authored miter angle and top-face station to the live selected member.
pub fn sliding_miter_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3],authored_angle:f64)->Result<(ProcessMeasure,MiterPlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{
  let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
   tree.require_no_failure()?;
   let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("miter input is not a live piece".into()))?;
   let [lo,hi]=piece.bounds;let top=hi[2];let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0)).min((top-lo[2])*0.001);
   if !pointer.into_iter().chain([authored_angle]).all(f64::is_finite)||(pointer[2]-top).abs()>pick_tolerance||pointer[0]<lo[0]||pointer[0]>hi[0]||pointer[1]<lo[1]||pointer[1]>hi[1]{return Err(BrepError::InvalidInput("pick a miter station on the selected top face".into()))}
   let ProcessMeasure::SlidingMiter {station,fence,angle,feed,kerf,blade_clearance,..}=&mut measure else{return Err(BrepError::InvalidInput("expected an installed sliding miter".into()))};
   if authored_angle<0.0||authored_angle>=std::f64::consts::FRAC_PI_2{return Err(BrepError::InvalidInput("invalid miter angle".into()))}
   let (sn,cs)=authored_angle.sin_cos();let ymid=(lo[1]+hi[1])*0.5;let plane=cs*pointer[0]-sn*ymid;
   let project=|y:f64,offset:f64|{let x=(plane+offset+sn*y)/cs;(x-pointer[0])*sn+(y-ymid)*cs};
   let values=[project(lo[1],-*kerf*0.5),project(lo[1],*kerf*0.5),project(hi[1],-*kerf*0.5),project(hi[1],*kerf*0.5)];
   let margin=*blade_clearance+2.0*annular_drill_tolerance();
   *station=pointer[0];*fence=hi[1];*angle=authored_angle;*feed=[values.into_iter().fold(f64::INFINITY,f64::min)-margin,values.into_iter().fold(f64::NEG_INFINITY,f64::max)+margin];
   let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
   let plan=certified_sliding_miter(piece.certified_stock,&measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))?;
   Ok((measure,plan))
  });preview.replay.retire_unreferenced();result
 })
}

/// 🪵️ Selects the certified timber top and normalizes the authored hold assumption.
pub fn orbital_sand_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::orbital::finish::PreparedSurface),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("orbital sanding requires a live piece".into()))?;
            let [min,max]=piece.bounds;let tol=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-max[2]).abs()>tol||pointer[0]<min[0]||pointer[0]>max[0]||pointer[1]<min[1]||pointer[1]>max[1]{return Err(BrepError::InvalidInput("pick the selected timber top face".into()));}
            let ProcessMeasure::OrbitalSand {pad_radius,orbit_radius,coverage,..}=&mut measure else{return Err(BrepError::InvalidInput("expected orbital sanding".into()));};
            let inset=*pad_radius+*orbit_radius+annular_drill_tolerance();*coverage=[[min[0]+inset,min[1]+inset],[max[0]-inset,max[1]-inset]];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|p|p.bounds);let plan=certified_orbital(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
        });preview.replay.retire_unreferenced();result
    })
}

/// 🧱️ Plans the centered positive-X twin kerf on the selected certified concrete panel.
pub fn wall_chaser_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::wall_chaser::ChaserPlan,BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("wall chaser requires a live panel".into()))?;let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);certified_wall_chaser(piece.certified_stock,measure,occupied).map(|(plan,_,_)|plan).map_err(|e|BrepError::InvalidInput(e.into()))});preview.replay.retire_unreferenced();result})
}
/// 🧱️ Projects an actual pointer onto the bounded selected certified top face.
pub fn wall_chaser_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::wall_chaser::ChaserPlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("wall chaser requires a live panel".into()))?;let (_, [min,max])=piece.certified_stock.ok_or_else(||BrepError::InvalidInput("wall chaser requires certified concrete".into()))?;let tolerance=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);if !pointer.iter().all(|v|v.is_finite())||pointer[0]<min[0]||pointer[0]>max[0]||pointer[1]<min[1]||pointer[1]>max[1]||(pointer[2]-max[2]).abs()>tolerance{return Err(BrepError::InvalidInput("pick on the selected panel top face".into()));}let ProcessMeasure::WallChaserTwinKerf{datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected wall chaser".into()))};*datum=[pointer[0],pointer[1],max[2]];let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);let (plan,_,_)=certified_wall_chaser(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))});preview.replay.retire_unreferenced();result})
}
/// 🎯️ Snaps only a bounded render hit on certified fresh concrete to its exact upper plane.
pub fn curing_compound_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, crate::curing_compound::SprayPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let selected = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("curing compound needs a live fresh concrete member".into()))?;
            let Some((StockMaterial::FreshConcrete, [low, high])) = selected.certified_stock else {
                return Err(BrepError::InvalidInput("curing compound needs certified fresh concrete".into()));
            };
            let tolerance = (8.0 * f32::EPSILON as f64 * high[2].abs().max(1.0)).min((high[2]-low[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - high[2]).abs() > tolerance
                || (0..2).any(|axis| pointer[axis] < low[axis] || pointer[axis] > high[axis]) {
                return Err(BrepError::InvalidInput("choose a point on the selected panel top face".into()));
            }
            let ProcessMeasure::CuringCompoundSpray { datum, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected curing compound spray".into()));
            };
            *datum = [pointer[0], pointer[1], high[2]];
            let occupied = tree.leaves().filter(|piece| piece.id != input).map(|piece| piece.bounds);
            let plan = crate::curing_compound::certified_spray(selected.certified_stock, &measure, occupied, &selected.membrane_coats)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧴️ Resolves the metered spray and recovers the selected member's current membrane state.
pub fn curing_compound_plan_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure,
) -> Result<crate::curing_compound::SprayPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let selected = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("curing compound needs a live fresh concrete member".into()))?;
            let occupied = tree.leaves().filter(|piece| piece.id != input).map(|piece| piece.bounds);
            crate::curing_compound::certified_spray(selected.certified_stock, measure, occupied, &selected.membrane_coats)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🎯️ Snaps a top-face pick to live timber and validates the authored vacuum setup.
pub fn cnc_router_slot_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, mut measure: ProcessMeasure, pointer: [f64;3],
) -> Result<(ProcessMeasure, crate::cnc_router_slot::SlotPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("CNC slot needs a live timber member".into()))?;
            let Some((StockMaterial::Timber,[lo,hi]))=piece.certified_stock else { return Err(BrepError::InvalidInput("CNC slot needs certified timber".into())); };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance {
                return Err(BrepError::InvalidInput("choose the certified timber top face".into()));
            }
            let ProcessMeasure::CncRouterSlotRoute {datum,..}=&mut measure else { return Err(BrepError::InvalidInput("expected CNC router slot".into())); };
            *datum=[pointer[0],pointer[1],hi[2]];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let plan=certified_cnc_slot(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}
/// 🎯️ Snaps the selected top face and certifies the authored stopped percussion tool.
pub fn rotary_hammer_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])
    ->Result<(ProcessMeasure,crate::rotary_hammer::Plan),BrepError>
{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("rotary hammer needs a live slab".into()))?;
            let Some((StockMaterial::Concrete,[minimum,maximum]))=piece.certified_stock else{return Err(BrepError::InvalidInput("rotary hammer needs certified cured concrete".into()));};
            let tolerance=(8.0*f32::EPSILON as f64*maximum[2].abs().max(1.0)).min((maximum[2]-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-maximum[2]).abs()>tolerance{return Err(BrepError::InvalidInput("choose the certified slab top face".into()));}
            let ProcessMeasure::RotaryHammerAnchorBore {datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected rotary hammer".into()));};
            *datum=[pointer[0],pointer[1],maximum[2]];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let plan=certified_rotary_hammer(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}
/// 🛞️ Binds a bounded entry pick to the selected cured slab's exact edge and top.
pub fn floor_saw_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::floor_saw::FloorSawPlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("floor saw needs a live concrete slab".into()))?;let Some((StockMaterial::Concrete,[min,max]))=piece.certified_stock else{return Err(BrepError::InvalidInput("floor saw needs certified cured concrete".into()))};let t=(8.0*f32::EPSILON as f64*max[2].abs().max(min[0].abs()).max(1.0)).min((max[2]-min[2]).min(max[0]-min[0])*0.001);if !pointer.iter().all(|v|v.is_finite())||(pointer[0]-min[0]).abs()>t||(pointer[2]-max[2]).abs()>t||pointer[1]<min[1]||pointer[1]>max[1]{return Err(BrepError::InvalidInput("pick the selected slab top entry edge".into()))}let ProcessMeasure::FloorSawCrosscut{datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected floor saw".into()))};*datum=[min[0],pointer[1],max[2]];let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);let plan=certified_floor_saw(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))});preview.replay.retire_unreferenced();result})
}
/// 🌙️ Plans the crescent against the selected certified timber edge and live fixtures.
pub fn biscuit_joiner_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)
    ->Result<crate::biscuit_joiner::Plan,BrepError>
{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("Biscuit joiner needs a live timber member".into()))?;
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            certified_biscuit_slot(piece.certified_stock,measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🪚️ Plans against the selected certified timber and current live obstacles.
/// 🔩️ Plans against the selected live certified steel pilot and authored setup.
pub fn pillar_counterbore_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::pillar_counterbore::Plan,BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("counterbore requires a live piloted member".into()))?;
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);
            certified_pillar_counterbore(piece.material,piece.bore.as_ref(),measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))
        });
        preview.replay.retire_unreferenced();result
    })
}

/// 🎯️ Snaps a nearby top-face pick to the certified pilot axis before checking the same setup.
pub fn pillar_counterbore_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::pillar_counterbore::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("counterbore requires a live piloted member".into()))?;
            let bore=piece.bore.as_ref().ok_or_else(||BrepError::InvalidInput("counterbore requires a certified pilot".into()))?;
            let ProcessMeasure::PillarCounterbore{diameter,station,..}=&mut measure else{return Err(BrepError::InvalidInput("expected counterbore".into()))};
            let top=bore.origin[2]+bore.dimensions[2];let tol=(8.0*f32::EPSILON as f64*top.abs().max(1.0)).min(bore.dimensions[2]*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>tol||(pointer[0]-bore.center[0]).hypot(pointer[1]-bore.center[1])>*diameter*0.5{return Err(BrepError::InvalidInput("choose the certified pilot".into()))}
            *station=[bore.center[0],bore.center[1],top];
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);
            let plan=certified_pillar_counterbore(piece.material,Some(bore),&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();result
    })
}

/// 🎯️ Snaps a top-face pick to the certified timber height and validates authored virtual fixtures.
pub fn hollow_chisel_mortise_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::hollow_chisel_mortiser::MortisePlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
  tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("mortiser needs a live timber member".into()))?;let (_,bounds)=piece.certified_stock.ok_or_else(||BrepError::InvalidInput("mortiser needs certified timber".into()))?;let [lo,hi]=bounds;let tol=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
  if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tol{return Err(BrepError::InvalidInput("choose the timber top face".into()))}let ProcessMeasure::HollowChiselMortise{datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected mortise".into()))};*datum=[pointer[0],pointer[1],hi[2]];
  let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);let plan=certified_hollow_chisel_mortise(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
 });preview.replay.retire_unreferenced();result})
}

/// 🎯️ Snaps a nearby pick to the certified pilot axis and validates the selected member and virtual supports.

/// 🔨️ Admits a nail datum only on two live, distinct, certified timber members.
pub fn nail_gun_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::wood_nail_gun_contact::Plan),BrepError> {
 ProcessPreviewReplay::shared(|preview| {
  let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
   tree.require_no_failure()?;
   let backing_id=match &measure {ProcessMeasure::NailGunContact {backing_input,..}=>backing_input.clone(),_=>return Err(BrepError::InvalidInput("expected nail gun".into()))};
   let board=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("board is not live".into()))?;
   let backing=tree.leaves().find(|p|p.id==backing_id).ok_or_else(||BrepError::InvalidInput("backing is not live".into()))?;
   let [min,max]=board.bounds;let tol=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);
   if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-max[2]).abs()>tol||pointer[0]<min[0]||pointer[0]>max[0]||pointer[1]<min[1]||pointer[1]>max[1] {return Err(BrepError::InvalidInput("choose the board top face".into()));}
   let ProcessMeasure::NailGunContact {datum,..}=&mut measure else{unreachable!()};
   *datum=[pointer[0],pointer[1],max[2]];
   let timber=board.certified_stock.is_some_and(|(m,_)|m==StockMaterial::Timber)&&backing.certified_stock.is_some_and(|(m,_)|m==StockMaterial::Timber);
   let distinct=input!=backing_id && board.member_id().is_some() && backing.member_id().is_some() && board.member_id()!=backing.member_id();
   let occupied=tree.leaves().filter(|p|p.id!=input&&p.id!=backing_id).map(|p|p.bounds);
   let (plan,_)=certified_nail_gun_bounds(board.bounds,backing.bounds,timber,distinct,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;
   Ok((measure,plan))
  });preview.replay.retire_unreferenced();result
 })
}

pub fn wood_screw_gun_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::wood_screw_gun::Plan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("screw gun requires a live piloted member".into()))?;let pilot=piece.blind_pilot.ok_or_else(||BrepError::InvalidInput("screw gun requires a certified blind pilot".into()))?;let ProcessMeasure::ScrewGunDrive{head_radius,datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected screw drive".into()))};let top=pilot.stock[1][2];let tol=(8.0*f32::EPSILON as f64*top.abs().max(1.0)).min((top-pilot.stock[0][2])*0.001);if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>tol||(pointer[0]-pilot.center[0]).hypot(pointer[1]-pilot.center[1])>*head_radius{return Err(BrepError::InvalidInput("choose the certified blind pilot".into()))}*datum=[pilot.center[0],pilot.center[1],top];let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);let plan=certified_wood_screw_drive(piece.material,Some(pilot),&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))});preview.replay.retire_unreferenced();result})
}

pub fn forstner_bore_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::forstner_bore::Plan,BrepError>{
 ProcessPreviewReplay::shared(|preview| {let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("Forstner bore needs a live timber member".into()))?;let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);certified_forstner_bore(piece.certified_stock,measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))});preview.replay.retire_unreferenced();result})
}

pub fn diamond_power_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::diamond_power::DiamondPowerPlan),BrepError> {
 ProcessPreviewReplay::shared(|preview| {let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
  tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("diamond cut requires a live member".into()))?;let [min,max]=piece.bounds;
  let tol=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-max[2]).abs()>tol||pointer[1]<min[1]||pointer[1]>max[1]{return Err(BrepError::InvalidInput("choose the concrete top face".into()));}
  let Some((tool,_,_,_))=installed_diamond_power(&measure) else{return Err(BrepError::InvalidInput("expected diamond cutter".into()));};
  let chord=(tool.radius*tool.radius-(tool.radius-tool.exposure).powi(2)).sqrt()+2.0*annular_drill_tolerance();let ProcessMeasure::DiamondPowerCrosscut{station,feed,..}=&mut measure else{unreachable!()};*station=pointer[0];*feed=[min[1]-chord,max[1]+chord];
  let others:Vec<_>=tree.leaves().filter(|other|other.id!=input).collect();if !diamond_power_supports_live(&measure,others.iter().map(|p|(p.bounds,p.certified_stock.is_some()))){return Err(BrepError::InvalidInput("two live certified support members are required".into()));}
  let plan=certified_diamond_power(piece.certified_stock,&measure,others.iter().map(|p|p.bounds)).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
 });preview.replay.retire_unreferenced();result})
}

/// ⚙️ Fits a guarded abrasive wheel and authored clamp to the selected mild-steel member.
pub fn angle_grinder_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::angle_grinder::GrinderPlan),BrepError> {
 ProcessPreviewReplay::shared(|preview| {let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
  tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("grinder requires a live member".into()))?;let [min,max]=piece.bounds;
  let tol=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-max[2]).abs()>tol||pointer[1]<min[1]||pointer[1]>max[1]{return Err(BrepError::InvalidInput("choose the steel top face".into()));}
  let Some((tool,_))=installed_angle_grinder(&measure) else{return Err(BrepError::InvalidInput("expected angle grinder".into()));};
  let chord=(tool.exposure*(2.0*tool.wheel_radius-tool.exposure)).sqrt()+tool.approach_clearance+2.0*annular_drill_tolerance();let ProcessMeasure::AngleGrinderParting{station,feed,..}=&mut measure else{unreachable!()};*station=pointer[0];*feed=[min[1]-chord,max[1]+chord];
  let plan=certified_angle_grinder(piece.certified_stock,&measure,tree.leaves().filter(|other|other.id!=input).map(|p|p.bounds)).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
 });preview.replay.retire_unreferenced();result})
}

/// 📏️ Fits the installed horizontal band at a square station on the live selected bar.
pub fn horizontal_band_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, MetalBandsawPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("band saw input is not a live piece".into()))?;
            let ProcessMeasure::HorizontalBandCrosscut { station, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected a horizontal band saw crosscut".into()));
            };
            let [minimum, maximum] = piece.bounds;
            let z = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * z.abs().max(1.0))
                .min((z - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - z).abs() > pick_tolerance
                || pointer[1] < minimum[1] || pointer[1] > maximum[1] {
                return Err(BrepError::InvalidInput("pick the crosscut station on the selected top face".into()));
            }
            *station = pointer[0];
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_horizontal_band(piece.certified_stock, &measure, occupied)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🛤️ Fits the two stopped-groove endpoints on the selected live timber member.
pub fn plunge_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,picks:[[f64;3];2],
) -> Result<(ProcessMeasure,PlungeTool,PlungePlan),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("stopped groove input is not a live piece".into()))?;
            let ProcessMeasure::PlungeGroove {start,end,..}=&mut measure else {
                return Err(BrepError::InvalidInput("expected a stopped circular groove".into()));
            };
            let (_, [minimum,maximum])=piece.certified_stock
                .ok_or_else(||BrepError::InvalidInput("stopped groove requires certified timber stock".into()))?;
            let top=maximum[2];
            let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0))
                .min((top-minimum[2])*0.001);
            if picks.iter().any(|pick| !pick.iter().all(|coordinate|coordinate.is_finite())
                ||(pick[2]-top).abs()>pick_tolerance) {
                return Err(BrepError::InvalidInput("pick two points on the selected top face".into()));
            }
            [*start,*end]=picks.map(|[x,y,_]|[x,y,top]);
            let (tool,plan)=certified_plunge(piece.certified_stock,&measure).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            if !plunge_travel_is_clear(&plan,tool,occupied) {
                return Err(BrepError::Operation("a neighboring member blocks the blade sweep".into()));
            }
            Ok((measure,tool,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🪚️ Fits a complete table feed to the selected timber and the pointer's fence line.
pub fn dado_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, mut measure: ProcessMeasure, pointer: [f64;3],
) -> Result<(ProcessMeasure,DadoPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id==input)
                .ok_or_else(|| BrepError::InvalidInput("dado input is not a live piece".into()))?;
            let ProcessMeasure::DadoCut { radius, exposure, feed, fence, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected a stacked dado cutter".into()));
            };
            let [min,max] = piece.bounds;
            let tolerance = annular_drill_tolerance();
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2]-max[2]).abs()>tolerance
                || pointer[0]<min[0] || pointer[0]>max[0] {
                return Err(BrepError::InvalidInput("choose a fence line on the top face".into()));
            }
            let approach = (*exposure * (2.0 * *radius - *exposure)).sqrt() + 2.0*tolerance;
            *feed = [min[0]-approach,max[0]+approach];
            *fence = pointer[1];
            let (plan,radius) = certified_dado(piece.certified_stock,&measure).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            let occupied = tree.leaves().filter(|other| other.id!=input).map(|other| other.bounds);
            if !dado_travel_is_clear(plan,radius,occupied) { return Err(BrepError::Operation("a neighboring member blocks the cutter sweep".into())); }
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🛷️ Resolves a live selected member and the bounded move it can make without contact interference.
pub fn move_member_bounds_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, offset: [f64; 3],
) -> Result<[[f64; 3]; 2], BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("move input is not a live piece".into()))?;
            let member = piece.member_id().ok_or_else(|| BrepError::InvalidInput("move requires a physical member".into()))?;
            if !movable_member(piece.material, piece.certified_stock.is_some(), piece.bore.is_some()) {
                return Err(BrepError::InvalidInput("move requires a certified blank or a certified through-bored sheet".into()));
            }
            if joined_member(member, &tree.spot_joints, &tree.rivet_joints) {
                return Err(BrepError::InvalidInput("joined members cannot move individually".into()));
            }
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let destination = translated_member_bounds(piece.bounds, offset, occupied)
                .ok_or_else(|| BrepError::InvalidInput("invalid or obstructed member travel".into()))?;
            let mut input = record_of(preview.replay.kernel(), piece.handle.clone(), piece.material)?;
            input.certified_stock = piece.certified_stock.map(|(material, _)| material);
            input.bore = piece.bore;
            input.volume = piece.volume;
            let evidence = moved_member(preview.replay.kernel_mut(), &input, offset)?;
            preview.replay.kernel_mut().dispose_sync(&evidence.handle);
            Ok(destination)
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🌀️ Resolves the selected workpiece and verifies free travel with the same replay certificate.
pub fn twist_drill_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<TwistDrillPlan,BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id==input)
                .ok_or_else(|| BrepError::InvalidInput("twist drill input is not a live piece".into()))?;
            let plan = certified_twist_drill(piece.certified_stock,measure).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            twist_drill_clear(&plan,tree.leaves().filter(|piece| piece.id!=input).map(|piece| piece.bounds))
                .then_some(plan).ok_or_else(|| BrepError::Operation("a neighboring member blocks the drill travel".into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧱️ Proves an independent blank can occupy the authored envelope at the insertion cursor.
pub fn validate_member_placement_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<[[f64; 3]; 2], BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            if !tree.leaves().any(|piece| piece.id == input) {
                return Err(BrepError::InvalidInput("placement input is not a live member".into()));
            }
            member_bounds(measure, tree.leaves().map(|piece| piece.bounds))
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?
                .ok_or_else(|| BrepError::InvalidInput("expected an assembly-member placement".into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🔍️ Checks a tool change against its actual selected input at the replay cursor.
pub fn validate_tool_change_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.validate_tool_change_at(scene, cursor, input, measure))
}

/// 📳️ Checks vibration against the actual live piece at the insertion cursor.
pub fn validate_vibration_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.validate_vibration(scene, cursor, input, measure))
}

/// 📏️ Resolves the selected sheet stroke using the current cached replay prefix.
pub fn shear_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<ShearPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.shear_plan(scene, cursor, input, measure))
}

/// 🗜️ Checks the same sheet fit and edge stroke as the editor preview.
pub fn validate_shear_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    shear_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🔥 Resolves the kerf, nozzle travel, and retained profiles of the selected stock.
pub fn through_profile_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<ProfileLinePlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("through-profile input is not a live piece".into()))?;
            certified_through_profile(piece.certified_stock, measure)
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🎯️ Checks the identical plate and trajectory admission used for preview and replay.
pub fn validate_through_profile_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    through_profile_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🧲️ Snaps a viewport pick to an accessible edge of the selected stock for this nozzle.
pub fn snap_profile_edge_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, process: ProfileProcess, position: [f64; 3]) -> Option<[f64; 3]> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).ok().and_then(|tree| {
            tree.require_no_failure().ok()?;
            let (material, bounds) = tree.leaves().find(|piece| piece.id == input)?.certified_stock?;
            if !profile_stock_supported(process, material, bounds[1][2] - bounds[0][2]) { return None; }
            snap_band_saw_edge(position, bounds)
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🕳️ Resolves the mounted annular tool against a certified stock piece at the insertion cursor.
pub fn annular_drill_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<AnnularDrillPlan, BrepError> {
    let ProcessMeasure::AnnularDrill { required_material, .. } = measure else {
        return Err(BrepError::InvalidInput("expected an annular drill".into()));
    };
    ProcessPreviewReplay::shared(|preview| {
        let bounds = preview.certified_stock_bounds(scene, cursor, input, *required_material)?;
        certified_annular_drill(bounds, measure)
    })
}

/// 🎯️ Checks the same mounting, stroke, and stock-edge clearance used by the preview.
pub fn validate_annular_drill_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    annular_drill_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🪚️ Resolves kerf walls and blade clearance using the selected replay leaf.
pub fn band_saw_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<BandSawPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let bounds = preview.certified_stock_bounds(scene, cursor, input, StockMaterial::Timber)?;
        certified_band_saw(bounds, measure)
    })
}

/// 📍️ Applies the same contour proof at the insertion cursor as the viewport.
pub fn validate_band_saw_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    band_saw_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🧲️ Snaps a viewport pick to a certified live timber edge at the insertion cursor.
pub fn snap_band_saw_edge_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, position: [f64; 3]) -> Option<[f64; 3]> {
    let bounds = ProcessPreviewReplay::shared(|preview| preview.certified_stock_bounds(scene, cursor, input, StockMaterial::Timber)).ok()??;
    snap_band_saw_edge(position, bounds)
}

/// 📏️ Resolves the press-brake stroke and bent section for the current selected sheet.
pub fn air_bend_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<AirBendPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.air_bend_plan(scene, cursor, input, measure))
}

/// 🗜️ Checks the die shoulder contact and stroke placement against live replay.
pub fn validate_air_bend_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    air_bend_plan_at(scene, cursor, input, measure).map(|_| ())
}

//#region 🔖️Preview
/// 🧊️ Number of tessellated pieces kept per replay, so editing one branch tessellates only that branch.
const PROCESS3D_MESH_MEMO_CAP: usize = 64;

/// 🖼️ One leaf piece or attachment tessellated for display.
#[derive(Clone, Debug)]
pub struct ProcessedPiece {
    pub orbital_coverage: Vec<OrbitalCoverage>,
    pub membrane_coats: Vec<crate::curing_compound::MembraneCoat>,
    pub vibration: Option<VibrationProgress>,
    pub id: String,
    pub signature: u64,
    pub mesh: semio_plugin::MeshData,
    pub volume: f64,
    pub attachment: bool,
    pub curing: Option<crate::curing::ConcreteCuringState>,
}

/// 📦️ Evaluates editor previews without exposing temporary kernel geometry. Keeps the kernel step memo and the tessellation of recently
/// shown pieces by piece signature, so undo, redo and checkout of an already shown state, and an edit of one branch, cost lookups.
#[derive(Default)]
pub struct ProcessPreviewReplay {
    pub(crate) replay: ProcessKernelReplay,
    pub(crate) meshes: HashMap<u64, semio_plugin::MeshData>,
    order: VecDeque<u64>,
}

impl ProcessPreviewReplay {
    /// 🌐️ Runs `read` on the one replay every consumer of the process shares, so no render path replays from the stock again.
    pub fn shared<T>(read: impl FnOnce(&mut Self) -> T) -> T {
        static SHARED: std::sync::Mutex<Option<ProcessPreviewReplay>> = std::sync::Mutex::new(None);
        let mut replay = SHARED.lock().ok().and_then(|mut slot| slot.take()).unwrap_or_default();
        let result = read(&mut replay);
        let retired = SHARED.lock().ok().and_then(|mut slot| slot.replace(replay));
        drop(retired);
        result
    }

    /// 🌳️ The derivation tree at the cursor.
    pub fn tree(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<ProcessTree, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).map(|replayed| replayed.tree);
        self.replay.retire_unreferenced();
        result
    }

    /// 🔧️ The changer tools installed by successful steps through the replay cursor.
    pub fn machine_tools(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<HashMap<String, InstalledTool>, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.require_no_failure().map(|()| replayed.machine_tools));
        self.replay.retire_unreferenced();
        result
    }

    /// 🔍️ Checks contact on a cached, bounded exact-face topology at the replay cursor.
    pub fn validate_tool_change_at(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
        let result = (|| {
            let replayed = replay_tree(&mut self.replay, scene, Some(cursor))?;
            replayed.require_no_failure()?;
            let piece = replayed.leaves().find(|piece| piece.id == input).ok_or_else(|| BrepError::Operation("tool-change input is not a live piece".into()))?;
            let (signature, handle) = (piece.signature, piece.handle.clone());
            if self.replay.probe_faces.as_ref().is_none_or(|(cached, _)| *cached != signature) {
                let faces = probe_faces(self.replay.kernel_mut(), &handle)?;
                self.replay.probe_faces = Some((signature, faces));
            }
            let faces = &self.replay.probe_faces.as_ref().expect("cached probe faces").1;
            calibrated_tool_on_faces(self.replay.kernel(), faces, measure).map(|_| ())
        })();
        self.replay.retire_unreferenced();
        result
    }

    /// 📍️ Reuses certified stock and insertion history from the cached replay prefix.
    pub fn validate_vibration(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("vibration input is not a live piece".into()))?;
            vibration_progress(piece.certified_bounds(StockMaterial::FreshConcrete), piece.vibration, measure).map(|_| ())
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 🕳️ Certifies the selected replayed bore before placing a countersink.
    pub fn validate_countersink_at(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
        let result = (|| {
            let replayed = replay_tree(&mut self.replay, scene, Some(cursor))?;
            replayed.require_no_failure()?;
            let piece = replayed.leaves().find(|piece| piece.id == input).ok_or_else(|| BrepError::Operation("selected countersink input is not a live piece".into()))?;
            certify_countersink(piece.bore.as_ref(), measure)
        })();
        self.replay.retire_unreferenced();
        result
    }

    /// 📄️ Uses the live selected piece, including sheet outputs of prior shear strokes.
    pub fn shear_plan(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<ShearPlan, BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("shear input is not a live sheet".into()))?;
            certified_shear(piece.certified_bounds(StockMaterial::MildSteel), measure)
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📍️ Checks the selected sheet against this replay's existing prefix.
    pub fn validate_shear(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
        self.shear_plan(scene, cursor, input, measure).map(|_| ())
    }

    /// 📦️ Resolves the selected certified stock after verifying the replay prefix.
    fn certified_stock_bounds(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, material: StockMaterial) -> Result<Option<[[f64; 3]; 2]>, BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("selected input is not a live piece".into()))?;
            Ok(piece.certified_bounds(material))
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📄️ Looks up the selected flat sheet, including a valid output from a previous shear.
    pub fn air_bend_plan(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<AirBendPlan, BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("press brake input is not a live sheet".into()))?;
            certified_air_bend(piece.certified_bounds(StockMaterial::MildSteel), measure)
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📐️ The summed volume of every leaf piece at the cursor, without tessellating anything.
    pub fn volume(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<f64, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.require_no_failure().map(|()| replayed.leaves().map(|piece| piece.volume).sum()));
        self.replay.retire_unreferenced();
        result
    }

    /// 🖼️ Every leaf piece and attachment at the cursor, tessellated in tree order; reuses recent tessellations and retires transient operands.
    pub fn pieces(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Vec<ProcessedPiece>, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.pieces.iter().map(|piece| self.processed(piece)).collect());
        self.replay.retire_unreferenced();
        result
    }

    /// 🖼️ All leaf pieces at the cursor as one mesh with their summed volume; `None` when no material is left.
    pub fn evaluate(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<(Option<semio_plugin::MeshData>, f64), BrepError> {
        let replayed = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.require_no_failure().map(|()| replayed));
        let pieces = replayed.and_then(|replayed| replayed.pieces.iter().map(|piece| self.processed(piece)).collect::<Result<Vec<_>, _>>());
        self.replay.retire_unreferenced();
        let pieces = pieces?;
        let mut leaves = pieces.iter().filter(|piece| !piece.attachment);
        let Some(first) = leaves.next() else { return Ok((None, 0.0)) };
        let mut mesh = first.mesh.clone();
        for piece in leaves {
            let (ids, triangles) = (mesh.face_ids.len(), mesh.indices.len() / 3);
            mesh.merge(&piece.mesh);
            if ids == triangles && piece.mesh.face_ids.len() == piece.mesh.indices.len() / 3 {
                mesh.face_ids.extend_from_slice(&piece.mesh.face_ids);
            } else {
                mesh.face_ids.clear();
            }
        }
        Ok((Some(mesh), pieces.iter().filter(|piece| !piece.attachment).map(|piece| piece.volume).sum()))
    }

    fn processed(&mut self, piece: &ReplayedPiece) -> Result<ProcessedPiece, BrepError> {
        let mesh = match self.meshes.get(&piece.signature) {
            Some(mesh) => mesh.clone(),
            None => {
                let mesh = mesh_from_handle(self.replay.kernel(), &piece.handle)?;
                if self.meshes.insert(piece.signature, mesh.clone()).is_none() {
                    self.order.push_back(piece.signature);
                    if self.meshes.len() > PROCESS3D_MESH_MEMO_CAP {
                        let oldest = self.order.pop_front().expect("new entry has a queue position");
                        self.meshes.remove(&oldest);
                    }
                }
                mesh
            }
        };
        Ok(ProcessedPiece { id: piece.id.clone(), signature: piece.signature, mesh, volume: piece.volume, attachment: piece.attachment, curing: piece.curing, vibration: piece.vibration, orbital_coverage: piece.orbital_coverage.clone(), membrane_coats: piece.membrane_coats.clone() })
    }
}

/// 🌳️ The derivation tree of `scene` at the cursor, served from the process-wide replay memo ([`ProcessPreviewReplay::shared`]).
pub fn process_tree(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<ProcessTree, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.tree(scene, resolved_up_to))
}

/// 🖼️ Every leaf piece and attachment at the cursor with its tessellation and volume, in tree order, from the shared memo.
pub fn processed_pieces(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Vec<ProcessedPiece>, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.pieces(scene, resolved_up_to))
}

/// 🖼️ Tessellates all leaf pieces at the cursor as one mesh, from the shared memo.
pub fn processed_mesh(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<semio_plugin::MeshData>, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.evaluate(scene, resolved_up_to)).map(|(mesh, _)| mesh)
}

/// 📐️ The material volume of all leaf pieces at the cursor, including zero for a valid empty workpiece, from the same memo as [`processed_mesh`].
pub fn processed_volume(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<f64, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.volume(scene, resolved_up_to))
}
//#endregion 🔖️Preview

#[cfg(test)]
mod wall_saw_material_law {
 use super::*;
 #[test] fn declared_concrete_is_required_even_after_wet_cure(){
 let measure=ProcessMeasure::WallSawPanel {blade_radius:0.4,kerf:0.0045,max_cut_depth:0.3,exposure:0.25,rail_length:2.0,rail_offset:0.25,rail_width:0.08,rail_stand_off:0.3,carriage_width:0.06,carriage_depth:0.22,carriage_height:0.08,guard_width:0.025,guard_clearance:0.01,guard_thickness:0.01,spindle_radius:0.03,minimum_side:0.2,bracket_offset:0.08,bracket_width:0.04,bracket_height:0.05,minimum_support_width:0.08,minimum_support_height:0.08,front:0.0,station:0.6,feed:[-0.38,1.38],rail:[-0.5,1.5],anchors:[0.2,0.8],left_support_min:[0.1,0.2,0.1],left_support_max:[0.2,0.3,0.2],right_support_min:[1.0,0.2,0.1],right_support_max:[1.1,0.3,0.2]};
 let bounds=[[0.0,0.0,0.0],[1.2,0.2,1.0]];
 assert!(certified_wall_saw_panel(Some((StockMaterial::Concrete,bounds)),&measure,[]).is_ok());
 let fresh=StockMaterial::FreshConcrete;let state=crate::curing::advance_wet_cure(crate::curing::ConcreteCuringState::default(),604800.0,true).unwrap();assert_eq!(state.moist_seconds,604800.0);
 assert!(certified_wall_saw_panel(Some((fresh,bounds)),&measure,[]).is_err());
 }
}

#[cfg(test)]
mod palletizer_neutral_law {
 use super::*;
 #[test] fn lifted_layer_support_and_route_are_proved_before_move(){
  let measure=ProcessMeasure::PalletizeLayer {workcell_width:2.45,workcell_depth:2.35,workcell_height:1.5,minimum_lift:0.1,maximum_opening:0.6,jaw_thickness:0.04,jaw_length:0.3,jaw_elevation:0.03,jaw_height:0.11,release_gap:0.03,head_half_width:0.28,head_half_depth:0.26,head_height:0.12,head_clearance:0.08,maximum_mass:28.0,maximum_stack:1.2,clearance:0.01,payload_mass:10.0,lift_z:0.8,station:[1.7,1.45],workcell_origin:[-0.2,-0.25,0.0],pickup_bed:"pickup".into(),destination_pallet:"pallet".into()};
  let source=[[0.15,0.2,0.2],[0.55,0.6,0.4]];let bed=[[0.0,0.0,0.0],[0.8,0.85,0.2]];let pallet=[[1.3,1.0,0.0],[2.2,1.9,0.25]];
  let plan=certified_palletizer(source,bed,pallet,&measure,[]).unwrap();for (a,b) in plan.destination.into_iter().flatten().zip([1.5,1.25,0.25,1.9,1.65,0.45]){assert!((a-b).abs()<1e-12)}
  assert!(certified_palletizer(source,bed,pallet,&measure,[[[0.95,0.85,1.1],[1.0,0.9,1.14]]]).is_err());
  let mut overweight=measure.clone();let ProcessMeasure::PalletizeLayer {payload_mass,..}=&mut overweight else{unreachable!()};*payload_mass=29.0;assert!(certified_palletizer(source,bed,pallet,&overweight,[]).is_err());
 }
}
