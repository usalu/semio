//! 🪚️ Adapts persisted saw measures to certified physical machine plans.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use semio_framework_3d_brep_engine::Brep;
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};
use crate::sliding_miter::{MiterCut,MiterPlan,MiterTool,plan_miter};
use crate::planer::{PlanerDrum,PlanerFixture,PlanerPlan,plan_drum_surface};
use crate::pocket_jig::{plan_pocket_jig,PocketJig,PocketJigPlan};
use crate::circular::{CircularPass,CircularPlan,CircularTool,plan_circular_crosscut};
use crate::diamond_wire::{DiamondWirePlan,DiamondWireRig,plan_diamond_wire};
use crate::table_rip::{RipPass,RipPlan,RipTool,plan_rip};
use crate::chain_bar::{ChainFamily,ChainPlan,ChainStock,ChainTool,plan_chain_crosscut};
use crate::cold_saw::{ColdSawCut,ColdSawPlan,ColdSawSettings,plan_cold_saw};
use crate::horizontal_band::{MetalBandsawCut,MetalBandsawPlan,MetalBandsawSettings,plan_metal_bandsaw};
use crate::plunge_groove::{PlungePlan,PlungeTool,plan_plunge_groove};
use crate::dado::{DadoPass,DadoPlan,DadoTool,plan_dado};

fn installed_sliding_miter(measure:&ProcessMeasure)->Option<(MiterTool,MiterCut)>{
 let ProcessMeasure::SlidingMiter { radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,clamp_size,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,station,fence,angle,feed }=measure else{return None};
 Some((MiterTool {radius:*radius,kerf:*kerf,max_cut_depth:*max_cut_depth,max_cut_width:*max_cut_width,max_miter_angle:*max_miter_angle,slide_travel:*slide_travel,arm_length:*arm_length,pivot_height:*pivot_height,lower_angle:*lower_angle,raise_angle:*raise_angle,min_clamp:*min_clamp,min_offcut:*min_offcut,blade_clearance:*blade_clearance,guard_thickness:*guard_thickness,guard_clearance:*guard_clearance,fence_thickness:*fence_thickness,fence_height:*fence_height,clamp_size:*clamp_size,arm_width:*arm_width,bed_length:*bed_length,bed_width:*bed_width,slot_length:*slot_length,slot_width:*slot_width,slot_clearance:*slot_clearance,fence_opening:*fence_opening,feed_start:feed[0],feed_end:feed[1]},MiterCut {station:*station,fence:*fence,angle:*angle}))
}
pub fn certified_sliding_miter(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<MiterPlan,&'static str>{
 let (StockMaterial::Timber,bounds)=stock.ok_or("sliding miter requires certified aligned timber")? else{return Err("sliding miter is installed for timber")};
 let (tool,cut)=installed_sliding_miter(measure).ok_or("expected an installed sliding miter")?;
 let occupied:Vec<_>=occupied.into_iter().collect();
 plan_miter(bounds,true,tool,cut,&occupied,annular_drill_tolerance()).ok_or("the sliding miter exceeds its calibrated bed, fence, travel or clearance")
}

pub fn installed_drum_planer(measure: &ProcessMeasure) -> Option<(PlanerDrum, PlanerFixture, [f64; 2])> {
    match measure {
        ProcessMeasure::ThicknesserPass { radius, width, depth, travel, remaining_web, maximum_depth, axis_x, bed_half_width, base_support, roller_offsets, roller_radius, roller_width, roller_travel, hood_clearance, hood_height, hood_width, hood_length, feed } => Some((PlanerDrum { radius: *radius, width: *width, depth: *depth, travel: *travel, remaining_web: *remaining_web, maximum_depth: *maximum_depth, axis_x: *axis_x, bed_half_width: *bed_half_width }, PlanerFixture::Thicknesser { base_support: *base_support, roller_offsets: *roller_offsets, roller_radius: *roller_radius, roller_width: *roller_width, roller_travel: *roller_travel, hood_clearance: *hood_clearance, hood_height: *hood_height, hood_width: *hood_width, hood_length: *hood_length }, *feed)),
        ProcessMeasure::JointerPass { radius, width, depth, travel, remaining_web, maximum_depth, axis_x, bed_half_width, table_clearance, table_lengths, minimum_support, fence_x, fence_thickness, fence_height, guard_overhang, guard_height, guard_length, feed } => Some((PlanerDrum { radius: *radius, width: *width, depth: *depth, travel: *travel, remaining_web: *remaining_web, maximum_depth: *maximum_depth, axis_x: *axis_x, bed_half_width: *bed_half_width }, PlanerFixture::Jointer { table_clearance: *table_clearance, table_lengths: *table_lengths, minimum_support: *minimum_support, fence_x: *fence_x, fence_thickness: *fence_thickness, fence_height: *fence_height, guard_overhang: *guard_overhang, guard_height: *guard_height, guard_length: *guard_length }, *feed)),
        _ => None,
    }
}

pub fn certified_drum_planer(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64; 3]; 2]>,
) -> Result<PlanerPlan, &'static str> {
    let (StockMaterial::Timber, bounds) = stock.ok_or("drum planing needs certified aligned timber")? else {
        return Err("this drum is installed for timber");
    };
    let (tool, fixture, feed) = installed_drum_planer(measure).ok_or("expected an installed drum planer")?;
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_drum_surface(bounds, true, tool, fixture, feed, &occupied, annular_drill_tolerance())
        .ok_or("the planer cannot clear or fully support the selected timber")
}

pub fn certified_pocket_jig(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<PocketJigPlan, &'static str> {
    let (StockMaterial::Timber, bounds) = stock.ok_or("pocket jig requires certified aligned timber")? else {
        return Err("pocket jig requires timber");
    };
    let ProcessMeasure::PocketJigDrill { angle, pocket_radius, pilot_radius, shoulder_depth, stop_depth, web, guide_inside, guide_outside, guide_near, guide_length, collar_radius, collar_length, pad_spacing, pad_half_width, pad_half_length, pad_offset, pad_height, minimum_stock, entry } = measure else {
        return Err("expected an installed pocket jig");
    };
    let jig = PocketJig { angle: *angle, pocket_radius: *pocket_radius, pilot_radius: *pilot_radius, shoulder_depth: *shoulder_depth, stop_depth: *stop_depth, web: *web, guide_inside: *guide_inside, guide_outside: *guide_outside, guide_near: *guide_near, guide_length: *guide_length, collar_radius: *collar_radius, collar_length: *collar_length, pad_spacing: *pad_spacing, pad_half_width: *pad_half_width, pad_half_length: *pad_half_length, pad_offset: *pad_offset, pad_height: *pad_height, minimum_stock: *minimum_stock };
    plan_pocket_jig(bounds, *entry, jig, occupied).map_err(|_| "the stopped bit, outlet, guide or pads fail the pocket jig setup")
}

pub fn installed_circular_tool(measure: &ProcessMeasure) -> Option<(CircularTool, CircularPass)> {
    let ProcessMeasure::CircularCrosscut { radius, kerf, exposure, tilt, travel, min_side, shoe_length, shoe_width, shoe_thickness, slot_length, slot_width, guard_thickness, guard_start_z, guard_half_width, motor_size, motor_offset, min_shoe_bearing, station, feed } = measure else { return None };
    Some((CircularTool { radius: *radius, kerf: *kerf, exposure: *exposure, tilt: *tilt, travel: *travel, min_side: *min_side, shoe_length: *shoe_length, shoe_width: *shoe_width, shoe_thickness: *shoe_thickness, slot_length: *slot_length, slot_width: *slot_width, guard_thickness: *guard_thickness, guard_start_z: *guard_start_z, guard_half_width: *guard_half_width, motor_size: *motor_size, motor_offset: *motor_offset, min_shoe_bearing: *min_shoe_bearing }, CircularPass { station: *station, feed: *feed }))
}

pub fn certified_orbital(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>) -> Result<crate::orbital::finish::PreparedSurface,&'static str> {
    use crate::orbital::{SanderTool,finish::{VacuumHold,plan_supported_finish}};
    let (StockMaterial::Timber,bounds)=stock.ok_or("orbital sanding requires certified timber")? else {return Err("orbital sanding requires timber")};
    let ProcessMeasure::OrbitalSand { pad_radius, orbit_radius, abrasion_depth, min_remaining, row_pitch, head_radius, head_height, grit, grain_angle, orbit_hz, feed_speed, hold, coverage }=measure else{return Err("expected orbital sanding")};
    let tool=SanderTool{pad_radius: *pad_radius, orbit_radius: *orbit_radius, abrasion_depth: *abrasion_depth, min_remaining: *min_remaining, row_pitch: *row_pitch, head_radius: *head_radius, head_height: *head_height, grit: *grit, grain_angle: *grain_angle, orbit_hz: *orbit_hz, feed_speed: *feed_speed};
    let hold=VacuumHold{centers:hold.centers,cup_radius:hold.cup_radius,pressure_delta:hold.pressure_delta,friction:hold.friction,lateral_load:hold.lateral_load,upward_load:hold.upward_load,safety_factor:hold.safety_factor};
    let occupied:Vec<_>=occupied.into_iter().collect();let plan=plan_supported_finish(bounds,true,tool,hold,&occupied,annular_drill_tolerance()).ok_or("orbital path, support or hold assumption failed")?;
    if !(0..2).all(|i|(0..2).all(|j|(coverage[i][j]-plan.covered_xy[i][j]).abs()<=annular_drill_tolerance())){return Err("authored orbital coverage differs from the certified plan")};
    Ok(plan)
}

pub fn installed_diamond_power(measure:&ProcessMeasure)->Option<(crate::diamond_power::DiamondPowerTool,f64,[f64;2],[[[f64;3];2];2])> {
 let ProcessMeasure::DiamondPowerCrosscut {radius, kerf, exposure, max_depth, max_travel, min_side, guard_half_width, guard_thickness, guard_start_z, head_size, head_offset, handle_size, handle_offset, support_clearance, min_support,station,feed,supports}=measure else{return None};
 Some((crate::diamond_power::DiamondPowerTool{radius: *radius, kerf: *kerf, exposure: *exposure, max_depth: *max_depth, max_travel: *max_travel, min_side: *min_side, guard_half_width: *guard_half_width, guard_thickness: *guard_thickness, guard_start_z: *guard_start_z, head_size: *head_size, head_offset: *head_offset, handle_size: *handle_size, handle_offset: *handle_offset, support_clearance: *support_clearance, min_support: *min_support},*station,*feed,*supports))
}

pub fn certified_diamond_power(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::diamond_power::DiamondPowerPlan,&'static str>{
 let (StockMaterial::Concrete,bounds)=stock.ok_or("diamond cutter requires certified cured concrete")? else{return Err("diamond cutter requires cured concrete")};
 let (tool,station,feed,supports)=installed_diamond_power(measure).ok_or("expected handheld diamond cutter")?;let occupied:Vec<_>=occupied.into_iter().collect();
 crate::diamond_power::plan_diamond_power(bounds,true,tool,station,feed,supports,&occupied,annular_drill_tolerance()).ok_or("diamond cutter reach, supports, or obstacle clearance failed")
}

pub fn diamond_power_supports_live(measure:&ProcessMeasure,members:impl IntoIterator<Item=([[f64;3];2],bool)>)->bool {
 let Some((_,_,_,supports))=installed_diamond_power(measure) else{return false};let tol=annular_drill_tolerance();let candidates:Vec<_>=members.into_iter().filter(|(_,certified)|*certified).map(|(bounds,_)|bounds).collect();
 let same=|a:[[f64;3];2],b:[[f64;3];2]|(0..2).all(|i|(0..3).all(|j|(a[i][j]-b[i][j]).abs()<=tol));
 candidates.iter().enumerate().any(|(i,a)|same(*a,supports[0])&&candidates.iter().enumerate().any(|(j,b)|j!=i&&same(*b,supports[1])))
}

pub fn certified_circular_crosscut(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64; 3]; 2]>,
) -> Result<CircularPlan, &'static str> {
    let (StockMaterial::Timber, bounds) = stock.ok_or("circular cut needs certified aligned timber")? else {
        return Err("the portable blade is installed for timber");
    };
    let (tool, pass) = installed_circular_tool(measure).ok_or("expected an installed portable circular saw")?;
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_circular_crosscut(bounds, true, tool, pass, &occupied, annular_drill_tolerance())
        .ok_or("the saw does not clear the stock, blade opening, or adjacent members")
}

pub fn certified_diamond_wire(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64; 3]; 2]>,
) -> Result<DiamondWirePlan, &'static str> {
    let ProcessMeasure::DiamondWireCrosscut {
        wire_diameter, wire_span, max_section, guide_offset, return_offset, approach_clearance, exit_clearance,
        guide_pitch_radius, drive_pitch_radius, guide_width, drive_width, side_clearance, rail_half_width,
        drive_housing, station,
    } = measure else {
        return Err("expected an installed diamond wire");
    };
    let (StockMaterial::Concrete, bounds) = stock.ok_or("diamond wire requires certified aligned concrete")? else {
        return Err("the installed diamond wire requires cured concrete");
    };
    let [min, max] = bounds;
    if [guide_offset, return_offset, approach_clearance, exit_clearance].into_iter().any(|value| !value.is_finite() || *value <= 0.0) {
        return Err("diamond-wire offsets and vertical clearances must be finite and positive");
    }
    let rig = DiamondWireRig {
        wire_diameter: *wire_diameter, wire_span: *wire_span, max_section: *max_section, station: *station,
        guide_y: [min[1] - guide_offset, max[1] + guide_offset], return_x: max[0] + return_offset,
        guide_pitch_radius: *guide_pitch_radius, drive_pitch_radius: *drive_pitch_radius, guide_width: *guide_width,
        drive_width: *drive_width, drive_housing: *drive_housing, side_clearance: *side_clearance,
        approach_z: max[2] + approach_clearance, finish_z: min[2] - exit_clearance, rail_half_width: *rail_half_width,
    };
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_diamond_wire(bounds, true, rig, &occupied, annular_drill_tolerance())
        .ok_or("the diamond wire does not clear the stock, carriage, or neighboring members")
}

pub fn certified_table_rip(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> Result<RipPlan,&'static str> {
    let ProcessMeasure::TableRip { radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width,station,fence,feed }=measure else {
        return Err("expected an installed table rip");
    };
    let (material,bounds)=stock.ok_or("table rip requires certified aligned timber")?;
    let tool=RipTool { radius:*radius,kerf:*kerf,exposure:*exposure,maximum_cut_height:*maximum_cut_height,fence_capacity:*fence_capacity,max_travel:*max_travel,minimum_strip:*minimum_strip,knife_thickness:*knife_thickness,knife_gap:*knife_gap,knife_length:*knife_length,guard_clearance:*guard_clearance,guard_thickness:*guard_thickness,fence_thickness:*fence_thickness,slot_length:*slot_length,slot_width:*slot_width,slot_clearance:*slot_clearance,knife_height:*knife_height,table_length:*table_length,table_width:*table_width };
    let pass=RipPass { station:*station,fence:*fence,feed:*feed };
    let occupied:Vec<_>=occupied.into_iter().collect();
    plan_rip(bounds,material==StockMaterial::Timber,tool,pass,&occupied,annular_drill_tolerance())
        .ok_or("the table rip exceeds calibrated fit, support, or clearance")
}

pub fn certified_chain_crosscut(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> Result<ChainPlan,&'static str> {
    use semio_s_artifact_process_process3d_records::document_records::ChainBarFamily;
    let ProcessMeasure::ChainBarCrosscut {
        family,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,
        lower_clearance,housing,handle,station,feed,
    } = measure else {
        return Err("expected an installed chain bar");
    };
    let (material,bounds)=stock.ok_or("chain crosscut requires certified aligned stock")?;
    let material=match material {
        StockMaterial::Timber => ChainStock::Timber,
        StockMaterial::Concrete => ChainStock::Concrete,
        _ => return Err("the installed chain does not match the stock material"),
    };
    let family=match family {
        ChainBarFamily::Timber => ChainFamily::Timber,
        ChainBarFamily::DiamondConcrete => ChainFamily::Diamond,
    };
    let tool=ChainTool {
        family,kerf:*kerf,bar_length:*bar_length,max_cut_depth:*max_cut_depth,
        bar_width:*bar_width,nose_radius:*nose_radius,upper_clearance:*upper_clearance,
        lower_clearance:*lower_clearance,housing:*housing,handle:*handle,
    };
    let occupied: Vec<_>=occupied.into_iter().collect();
    plan_chain_crosscut(bounds,material,true,tool,*station,*feed,&occupied,annular_drill_tolerance())
        .ok_or("the chain cut exceeds the installed reach or clear travel")
}

pub fn certified_cold_saw(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<ColdSawPlan,&'static str>{
    let ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,pivot_size,slot_x,station}=measure else{return Err("expected a cold saw crosscut")};
    let (material,[min,max])=stock.ok_or("cold saw needs a certified aligned steel bar")?;
    let pivot_x=min[0]+(max[0]-min[0])*0.5+*pivot_offset_x;
    let settings=ColdSawSettings { blade_radius:*blade_radius,kerf:*kerf,pivot:[pivot_x,min[2]+*pivot_height],arm_length:*arm_length,spindle_radius:*spindle_radius,spindle_width:*spindle_width,guard_width:*guard_width,guard_height:*guard_height,arm_width:*arm_width,pivot_size:*pivot_size,max_width:*max_width,max_height:*max_height,min_clamp_length:*min_clamp_length,min_offcut_length:*min_offcut_length,vise_clearance:*vise_clearance,jaw_thickness:*jaw_thickness,slot_y:*station,slot_width:*slot_width,slot_x:[pivot_x+slot_x[0],pivot_x+slot_x[1]],slot_clearance:*slot_clearance };
    let cut=ColdSawCut {station:*station,clamp_to:min[1]+*jaw_length,start_angle:*start_angle,end_angle:*end_angle,miter_angle:0.0};
    let occupied:Vec<_>=occupied.into_iter().collect();
    plan_cold_saw([min,max],material==StockMaterial::MildSteel,settings,cut,&occupied,annular_drill_tolerance()).ok_or("the cold saw stroke, vise, table slot, or clearance is invalid")
}

pub fn certified_horizontal_band(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<MetalBandsawPlan, &'static str> {
    let ProcessMeasure::HorizontalBandCrosscut {
        kerf, blade_width, throat_depth, max_cut_height, minimum_clamp_length,
        minimum_offcut_length, approach_clearance, station,
    } = measure else {
        return Err("expected a horizontal band saw crosscut");
    };
    let (material, bounds) = stock.ok_or("horizontal band saw needs an aligned certified solid bar")?;
    let [min,max] = bounds;
    let y = min[1] + (max[1] - min[1]) * 0.5;
    let cut = MetalBandsawCut {
        station: *station,
        approach: [*station, y, max[2] + *approach_clearance],
        contact: [*station, y, max[2]],
        finish: [*station, y, min[2]],
    };
    let settings = MetalBandsawSettings {
        kerf: *kerf, blade_width: *blade_width, throat_depth: *throat_depth,
        max_cut_height: *max_cut_height, minimum_clamp_length: *minimum_clamp_length,
        minimum_offcut_length: *minimum_offcut_length, approach_clearance: *approach_clearance,
    };
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_metal_bandsaw(bounds, material == StockMaterial::MildSteel, settings, cut, &occupied, annular_drill_tolerance())
        .ok_or("the bar or offcut exceeds the blade, clamp, or clearance limits")
}

pub fn certified_plunge(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
) -> Result<(PlungeTool,PlungePlan), &'static str> {
    let ProcessMeasure::PlungeGroove { radius,kerf,depth,min_web,travel,start,end }=measure else {
        return Err("expected a circular stopped groove");
    };
    let (material,bounds)=stock.ok_or("stopped groove requires a certified aligned timber blank")?;
    let tool=PlungeTool {radius:*radius,kerf:*kerf,depth:*depth,min_web:*min_web,travel:*travel};
    let plan=plan_plunge_groove(bounds,material==StockMaterial::Timber,tool,[*start,*end],annular_drill_tolerance())
        .ok_or("both circular ends and remaining web must fit within the installed saw travel")?;
    Ok((tool,plan))
}

pub fn certified_dado(stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure) -> Result<(DadoPlan, f64), &'static str> {
    let ProcessMeasure::DadoCut { radius, width, exposure, remaining_web, travel, feed, fence } = measure else {
        return Err("expected a stacked dado cutter");
    };
    let (material, bounds) = stock.ok_or("dado requires a certified aligned timber blank")?;
    let tool = DadoTool { radius:*radius, width:*width, exposure:*exposure, remaining_web:*remaining_web, travel:*travel };
    let pass = DadoPass { feed:*feed, fence:*fence };
    plan_dado(bounds, material==StockMaterial::Timber, tool, pass, annular_drill_tolerance())
        .map(|plan| (plan,*radius)).ok_or("dado cutter, feed, fence or remaining web exceeds the installed limits")
}


/// 🌘️ Certifies the joiner slot against timber and live fixtures.
pub fn certified_biscuit_slot(
    stock:Option<(StockMaterial,[[f64;3];2])>,
    measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::biscuit_joiner::Plan,&'static str>{
    let Some((StockMaterial::Timber,bounds))=stock else{return Err("Biscuit slot needs certified timber")};
    let ProcessMeasure::BiscuitJoinerSlot {
        radius,thickness,depth,travel,approach,edge_web,bottom_web,guard_width,guard_depth,guard_height,
        fence_width,fence_depth,fence_height,datum,
    }=measure else{return Err("expected biscuit joiner slot")};
    let tool=crate::biscuit_joiner::Tool{
        radius:*radius,thickness:*thickness,depth:*depth,travel:*travel,approach:*approach,edge_web:*edge_web,
        bottom_web:*bottom_web,guard_width:*guard_width,guard_depth:*guard_depth,guard_height:*guard_height,
        fence_width:*fence_width,fence_depth:*fence_depth,fence_height:*fence_height,
    };
    let occupied:Vec<_>=occupied.into_iter().collect();
    crate::biscuit_joiner::plan(bounds,*datum,true,tool,&occupied)
        .map_err(|_|"Biscuit joiner edge, fence, web or clearance failed")
}

pub fn installed_angle_grinder(measure:&ProcessMeasure)->Option<(crate::angle_grinder::GrinderTool,crate::angle_grinder::GrinderPass)> {
 let ProcessMeasure::AngleGrinderParting {wheel_radius, kerf, max_cut_depth, exposure, max_travel, min_clamp, min_offcut, approach_clearance, guard_thickness, guard_half_width, spindle_radius, spindle_reach, body_size, body_offset, handle_size, handle_offset, clamp_length, clamp_height, clamp_overhang,station,feed}=measure else{return None};
 Some((crate::angle_grinder::GrinderTool{wheel_radius: *wheel_radius, kerf: *kerf, max_cut_depth: *max_cut_depth, exposure: *exposure, max_travel: *max_travel, min_clamp: *min_clamp, min_offcut: *min_offcut, approach_clearance: *approach_clearance, guard_thickness: *guard_thickness, guard_half_width: *guard_half_width, spindle_radius: *spindle_radius, spindle_reach: *spindle_reach, body_size: *body_size, body_offset: *body_offset, handle_size: *handle_size, handle_offset: *handle_offset, clamp_length: *clamp_length, clamp_height: *clamp_height, clamp_overhang: *clamp_overhang},crate::angle_grinder::GrinderPass{station:*station,feed:*feed}))
}

pub fn certified_angle_grinder(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::angle_grinder::GrinderPlan,&'static str>{
 let (StockMaterial::MildSteel,bounds)=stock.ok_or("grinder requires certified mild steel")? else{return Err("grinder requires mild steel")};
 let (tool,pass)=installed_angle_grinder(measure).ok_or("expected angle grinder")?;let occupied:Vec<_>=occupied.into_iter().collect();
 crate::angle_grinder::plan_grinder_parting(bounds,true,tool,pass,&occupied,annular_drill_tolerance()).ok_or("grinder wheel, clamp, or clearance failed")
}

pub fn certified_forstner_bore(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::forstner_bore::Plan,&'static str>{
 let (StockMaterial::Timber,[min,max])=stock.ok_or("Forstner bore needs certified timber")? else{return Err("Forstner bore needs certified timber")};
 let ProcessMeasure::ForstnerBore { radius, flat_depth, spur_radius, spur_depth, clearance, quill_travel, projection, chuck_radius, chuck_height, edge_web, bottom_web, entry }=measure else{return Err("expected Forstner bore")};
 let profile=crate::forstner_bore::Profile { radius: *radius, flat_depth: *flat_depth, spur_radius: *spur_radius, spur_depth: *spur_depth, clearance: *clearance, quill_travel: *quill_travel, projection: *projection, chuck_radius: *chuck_radius, chuck_height: *chuck_height, edge_web: *edge_web, bottom_web: *bottom_web };let obstacles:Vec<_>=occupied.into_iter().map(|[min,max]|crate::forstner_bore::Bounds{min,max}).collect();
 crate::forstner_bore::plan(crate::forstner_bore::Bounds{min,max},*entry,true,profile,&obstacles).map_err(|_|"Forstner spindle, web or clearance failed")
}


/// 🔩️ Adapts the selected certified pilot and explicit fixture to the physical planner.
pub fn certified_pillar_counterbore(
    material:Option<StockMaterial>, bore:Option<&p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate>,
    measure:&ProcessMeasure, occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::pillar_counterbore::Plan,&'static str>{
    let bore=bore.ok_or("counterbore requires a certified open through-pilot")?;
    let ProcessMeasure::PillarCounterbore{diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge,station,table_min,table_max,clamp_min,clamp_max}=measure else{return Err("expected pillar counterbore")};
    let stock=[bore.origin,std::array::from_fn(|i|bore.origin[i]+bore.dimensions[i])];
    let pilot=crate::pillar_counterbore::Pilot{center:bore.center,radius:bore.radius,through:true};
    let tool=crate::pillar_counterbore::Tool{diameter:*diameter,depth:*depth,pilot_radius:*pilot_radius,pilot_length:*pilot_length,usable_flute:*usable_flute,stroke:*stroke,approach:*approach,head_radius:*head_radius,head_height:*head_height,head_bottom_offset:*head_bottom_offset,min_web:*min_web,min_edge:*min_edge,table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max]};
    let occupied:Vec<_>=occupied.into_iter().collect();
    crate::pillar_counterbore::plan(stock,pilot,*station,tool,material==Some(StockMaterial::MildSteel),true,&occupied,annular_drill_tolerance()).map_err(|_|"counterbore pilot, spindle, setup, web or clearance failed")
}


/// 🧱️ Certifies the installed twin discs and their full occupied envelope.
pub fn certified_wall_chaser(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<(crate::wall_chaser::ChaserPlan,crate::wall_chaser::ChaserCut,crate::wall_chaser::ChaserTool),&'static str>{
 let (StockMaterial::Concrete,bounds)=stock.ok_or("wall chaser requires certified concrete")? else{return Err("wall chaser requires concrete")};
 let ProcessMeasure::WallChaserTwinKerf{width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,motor_size,motor_offset,dust_size,dust_offset,datum}=measure else{return Err("expected wall chaser")};
 let cut=crate::wall_chaser::ChaserCut{width:*width,length:*length,depth:*depth};
 let tool=crate::wall_chaser::ChaserTool{radius:*radius,kerf:*kerf,max_depth:*max_depth,feed_travel:*feed_travel,edge_web:*edge_web,bottom_web:*bottom_web,shoe_length:*shoe_length,shoe_width:*shoe_width,shoe_offset:*shoe_offset,guard_width:*guard_width,guard_height:*guard_height,motor_size:*motor_size,motor_offset:*motor_offset,dust_size:*dust_size,dust_offset:*dust_offset};
 let occupied:Vec<_>=occupied.into_iter().collect();let plan=crate::wall_chaser::plan_wall_chaser(bounds,true,*datum,cut,tool,&occupied).map_err(|_|"wall chaser datum, web, support or clearance failed")?;Ok((plan,cut,tool))
}

/// 🪵️ Adapts the selected certified timber and explicit virtual fixtures to the mortiser planner.
pub fn certified_hollow_chisel_mortise(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::hollow_chisel_mortiser::MortisePlan,&'static str>{
 let (StockMaterial::Timber,bounds)=stock.ok_or("mortiser needs certified timber")? else{return Err("mortiser needs certified timber")};
 let ProcessMeasure::HollowChiselMortise{width,length,depth,chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,stroke,approach,index_travel,min_web,min_edge,head_size,head_bottom_offset,datum,table_min,table_max,fence_min,fence_max,clamp_min,clamp_max}=measure else{return Err("expected hollow-chisel mortise")};
 let cut=crate::hollow_chisel_mortiser::MortiseCut{width:*width,length:*length,depth:*depth};
 let tool=crate::hollow_chisel_mortiser::MortiserTool{chisel_side:*chisel_side,chisel_inner:*chisel_inner,chisel_length:*chisel_length,auger_diameter:*auger_diameter,auger_length:*auger_length,pilot_inset:*pilot_inset,tip_height:*tip_height,stroke:*stroke,approach:*approach,index_travel:*index_travel,min_web:*min_web,min_edge:*min_edge,head_size:*head_size,head_bottom_offset:*head_bottom_offset,table:[*table_min,*table_max],fence:[*fence_min,*fence_max],clamp:[*clamp_min,*clamp_max]};
 let occupied:Vec<_>=occupied.into_iter().collect();crate::hollow_chisel_mortiser::plan_mortise(bounds,true,true,true,*datum,cut,tool,&occupied).map_err(|_|"mortiser tool, web, virtual fixtures or clearance failed")
}

/// 🛞️ Certifies the wheeled saw, explicitly assumed wheel-support strips and complete sweep.
pub fn certified_floor_saw(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::floor_saw::FloorSawPlan,&'static str>{
 let Some((StockMaterial::Concrete,bounds))=stock else{return Err("floor saw requires certified cured concrete")};
 let ProcessMeasure::FloorSawCrosscut{radius,kerf,max_depth,exposure,exit_clearance,feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,wheelbase,motor_size,motor_offset,datum,support_left_min,support_left_max,support_right_min,support_right_max}=measure else{return Err("expected floor saw")};
 let tool=crate::floor_saw::FloorSaw{radius:*radius,kerf:*kerf,max_depth:*max_depth,exposure:*exposure,exit_clearance:*exit_clearance,feed_travel:*feed_travel,minimum_side:*minimum_side,guard_width:*guard_width,guard_height:*guard_height,axle_radius:*axle_radius,axle_reach:*axle_reach,wheel_radius:*wheel_radius,wheel_width:*wheel_width,wheel_track:*wheel_track,wheelbase:*wheelbase,motor_size:*motor_size,motor_offset:*motor_offset,support_left:[*support_left_min,*support_left_max],support_right:[*support_right_min,*support_right_max]};let occupied:Vec<_>=occupied.into_iter().collect();crate::floor_saw::plan_floor_saw(bounds,true,*datum,tool,&occupied).map_err(|_|"floor saw support, travel or clearance failed")
}

/// 🪛️ Adapts the replay-proved pilot and authored setup to the wood screw planner.
pub fn certified_wood_screw_drive(material:Option<StockMaterial>,stock:[[f64;3];2],pilot:crate::wood_screw_gun::Pilot,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::wood_screw_gun::Plan,&'static str>{
 let ProcessMeasure::ScrewGunDrive{shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,bit_radius,bit_engagement,bit_length,nose_radius,nose_length,approach,body_size,body_offset,handle_size,handle_offset,min_web,min_edge,datum,table_min,table_max,clamp_min,clamp_max}=measure else{return Err("expected wood screw drive")};
 let screw=crate::wood_screw_gun::Screw{shaft_radius:*shaft_radius,length:*length,tip_length:*tip_length,head_radius:*head_radius,head_depth:*head_depth,socket_radius:*socket_radius,socket_depth:*socket_depth};let driver=crate::wood_screw_gun::Driver{bit_radius:*bit_radius,bit_engagement:*bit_engagement,bit_length:*bit_length,nose_radius:*nose_radius,nose_length:*nose_length,approach:*approach,body_size:*body_size,body_offset:*body_offset,handle_size:*handle_size,handle_offset:*handle_offset,min_web:*min_web,min_edge:*min_edge,table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max]};let occupied:Vec<_>=occupied.into_iter().collect();crate::wood_screw_gun::plan(stock,material==Some(StockMaterial::Timber),true,*datum,pilot,screw,driver,&occupied).map_err(|_|"wood screw pilot, driver, fixtures or clearance failed")
}
