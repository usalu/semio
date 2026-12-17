//! 🪶️ Process3D SQLite recipe record projection.
extern crate semio_os_kernel as store;
#[path="📐️columns/🦀️.rs"]
pub mod columns;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_process_process3d_records::machines_and_catalogs::MeasureRecipe;
use store::sqlite_snapshot::{artifact::{Cell, Reconstruction}, SqliteRow, SqliteSnapshotControl};
mod snapshot { pub use semio_s_artifact_process_process3d_records::machines_and_catalogs::DiscOrientation; pub use semio_s_artifact_process_process3d_records::document_records::{AssumedVacuumHold,StockMaterial,ChainBarFamily,ProfileProcess}; }
const ROUTED_RECIPE_TABLE: usize = 39;
/// 🗂️ Paid access to the exact indexed child row for one recipe.
pub trait RecipeRows<'a> { fn one(&mut self, table: usize, parent: i64, control: &mut SqliteSnapshotControl<'_>) -> Result<&'a SqliteRow, ValueError>; }
pub fn recipe_variant(value: &MeasureRecipe) -> &'static str {
    match value {
        MeasureRecipe::DiscCut { .. } => "discCut",
        MeasureRecipe::BladeCut { .. } => "bladeCut",
        MeasureRecipe::PocketCut { .. } => "pocketCut",
        MeasureRecipe::CountersinkCut { .. } => "countersinkCut",
        MeasureRecipe::RoutedPass { .. } => "routedPass",
        MeasureRecipe::SlotCut { .. } => "slotCut",
        MeasureRecipe::SphereCut { .. } => "sphereCut",
        MeasureRecipe::BoreDrill { .. } => "boreDrill",
        MeasureRecipe::CylinderAttach { .. } => "cylinderAttach",
        MeasureRecipe::BoxAttach { .. } => "boxAttach",
        MeasureRecipe::SphereAttach { .. } => "sphereAttach",
        MeasureRecipe::WetCure { .. } => "wetCure",
        MeasureRecipe::ToolChange { .. } => "toolChange",
        MeasureRecipe::VibrateConcrete { .. } => "vibrateConcrete",
        MeasureRecipe::ShearSheet { .. } => "shearSheet",
        MeasureRecipe::AirBend { .. } => "airBend",
        MeasureRecipe::BandSawCurve { .. } => "bandSawCurve",
        MeasureRecipe::AnnularDrill { .. } => "annularDrill",
        MeasureRecipe::ThroughProfile { .. } => "throughProfile",
        MeasureRecipe::SpotWeld { .. } => "spotWeld",
        MeasureRecipe::BlindRivet { .. } => "blindRivet",
        MeasureRecipe::TwistDrill { .. } => "twistDrill",
        MeasureRecipe::DadoCut { .. } => "dadoCut",
        MeasureRecipe::PlungeGroove { .. } => "plungeGroove",
        MeasureRecipe::HorizontalBandCrosscut { .. } => "horizontalBandCrosscut",
        MeasureRecipe::ChainBarCrosscut { .. } => "chainBarCrosscut",
        MeasureRecipe::DiamondPowerCrosscut { .. } => "diamondPowerCrosscut",
        MeasureRecipe::OrbitalSand { .. } => "orbitalSand",
        MeasureRecipe::CircularCrosscut { .. } => "circularCrosscut",
        MeasureRecipe::PocketJigDrill { .. } => "pocketJigDrill",
        MeasureRecipe::WallSawPanel { .. } => "wallSawPanel",
        MeasureRecipe::PalletizeLayer { .. } => "palletizeLayer",
        MeasureRecipe::AngleGrinderParting { .. } => "angleGrinderParting",
        MeasureRecipe::BiscuitJoinerSlot { .. } => "biscuitJoinerSlot",
        MeasureRecipe::PillarCounterbore { .. } => "pillarCounterbore",
        MeasureRecipe::WallChaserTwinKerf { .. } => "wallChaserTwinKerf",
        MeasureRecipe::HollowChiselMortise { .. } => "hollowChiselMortise",
        MeasureRecipe::CuringCompoundSpray { .. } => "curingCompoundSpray",
        MeasureRecipe::FloorSawCrosscut { .. } => "floorSawCrosscut",
        MeasureRecipe::ScrewGunDrive { .. } => "screwGunDrive",
        MeasureRecipe::CncRouterSlotRoute { .. } => "cncRouterSlotRoute",
        MeasureRecipe::NailGunContact { .. } => "nailGunContact",
        MeasureRecipe::RotaryHammerAnchorBore { .. } => "rotaryHammerAnchorBore",
        MeasureRecipe::ForstnerBore { .. } => "forstnerBore",
        MeasureRecipe::SlidingMiter { .. } => "slidingMiter",
        MeasureRecipe::ThicknesserPass { .. } => "thicknesserPass",
        MeasureRecipe::JointerPass { .. } => "jointerPass",
        MeasureRecipe::ColdSawCrosscut { .. } => "coldSawCrosscut",
        MeasureRecipe::DiamondWireCrosscut { .. } => "diamondWireCrosscut",
        MeasureRecipe::TableRip { .. } => "tableRip",
    }
}
pub fn recipe(owner: i64, value: &MeasureRecipe, mut put: impl FnMut(usize, &[Cell<'_>]) -> Result<i64, ValueError>) -> Result<(), ValueError> {
    match value {
        MeasureRecipe::DiscCut { diameter, kerf, orientation } => {
            use crate::snapshot::DiscOrientation;
            let (kind, angle) = match orientation {
                DiscOrientation::Axial {} => ("axial", Cell::Null),
                DiscOrientation::EdgeOn {} => ("edgeOn", Cell::Null),
                DiscOrientation::Bevel { angle } => ("bevel", Cell::Text(angle)),
                DiscOrientation::Miter { angle } => ("miter", Cell::Text(angle)),
            };
            put(14, &[Cell::Integer(owner), Cell::Text(diameter), Cell::Text(kerf), Cell::Text(kind), angle])?;
        }
        MeasureRecipe::BladeCut { kerf, length, depth } => {
            put(15, &[Cell::Integer(owner), Cell::Text(kerf), Cell::Text(length), Cell::Text(depth)])?;
        }
        MeasureRecipe::RoutedPass { diameter, depth } => {
            put(ROUTED_RECIPE_TABLE, &[Cell::Integer(owner), Cell::Text(diameter), Cell::Text(depth)])?;
        }
        MeasureRecipe::PocketCut { diameter, depth } => {
            put(16, &[Cell::Integer(owner), Cell::Text(diameter), Cell::Text(depth)])?;
        }
        MeasureRecipe::CountersinkCut { bore, cutter, depth, angle } => {
            put(43, &[Cell::Integer(owner), Cell::Text(bore), Cell::Text(cutter), Cell::Text(depth), Cell::Text(angle)])?;
        }
        MeasureRecipe::BoreDrill { radius, depth } => {
            put(17, &[Cell::Integer(owner), Cell::Text(radius), Cell::Text(depth)])?;
        }
        MeasureRecipe::CylinderAttach { radius, length } => {
            put(18, &[Cell::Integer(owner), Cell::Text(radius), Cell::Text(length)])?;
        }
        MeasureRecipe::BoxAttach { width, depth, height } => {
            put(19, &[Cell::Integer(owner), Cell::Text(width), Cell::Text(depth), Cell::Text(height)])?;
        }
        MeasureRecipe::SlotCut { width, length, depth } => {
            put(32, &[Cell::Integer(owner), Cell::Text(width), Cell::Text(length), Cell::Text(depth)])?;
        }
        MeasureRecipe::SphereCut { radius } => {
            put(33, &[Cell::Integer(owner), Cell::Text(radius)])?;
        }
        MeasureRecipe::SphereAttach { radius } => {
            put(34, &[Cell::Integer(owner), Cell::Text(radius)])?;
        }
        MeasureRecipe::WetCure { duration, width, depth } => {
            put(38, &[Cell::Integer(owner), Cell::Text(duration), Cell::Text(width), Cell::Text(depth)])?;
        }
        MeasureRecipe::SpotWeld {electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach} => {
            put(61,&[Cell::Integer(owner),Cell::Text(electrode_radius),Cell::Text(nugget_radius),Cell::Text(lower_penetration),Cell::Text(upper_penetration),Cell::Text(stroke),Cell::Text(max_stack),Cell::Text(throat_reach)])?;
        }
        MeasureRecipe::BlindRivet {shank_radius,body_length,min_grip,max_grip,min_radial_clearance,max_radial_clearance,head_radius,head_height,upset_radius,upset_height,nose_radius,nose_length,mandrel_radius} => { put(63,&[Cell::Integer(owner),Cell::Text(shank_radius),Cell::Text(body_length),Cell::Text(min_grip),Cell::Text(max_grip),Cell::Text(min_radial_clearance),Cell::Text(max_radial_clearance),Cell::Text(head_radius),Cell::Text(head_height),Cell::Text(upset_radius),Cell::Text(upset_height),Cell::Text(nose_radius),Cell::Text(nose_length),Cell::Text(mandrel_radius)])?; }
        MeasureRecipe::TwistDrill {radius,point_angle,fluted_depth,stroke,bore_depth,remaining_web,clearance,through,required_material} => { if !matches!(required_material, crate::snapshot::StockMaterial::MildSteel | crate::snapshot::StockMaterial::Timber) {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid drill material"));} put(65,&[Cell::Integer(owner),Cell::Integer(i64::from(*through)),Cell::Text(required_material.key()),Cell::Text(radius),Cell::Text(point_angle),Cell::Text(fluted_depth),Cell::Text(stroke),Cell::Text(bore_depth),Cell::Text(remaining_web),Cell::Text(clearance)])?; }
        MeasureRecipe::DadoCut {radius,width,exposure,remaining_web,travel} => {put(68,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(width),Cell::Text(exposure),Cell::Text(remaining_web),Cell::Text(travel)])?;}
        MeasureRecipe::HorizontalBandCrosscut {kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance} => {put(72,&[Cell::Integer(owner),Cell::Text(kerf),Cell::Text(blade_width),Cell::Text(throat_depth),Cell::Text(max_cut_height),Cell::Text(minimum_clamp_length),Cell::Text(minimum_offcut_length),Cell::Text(approach_clearance)])?;}
        MeasureRecipe::TableRip {radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width} => {put(80,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(kerf),Cell::Text(exposure),Cell::Text(maximum_cut_height),Cell::Text(fence_capacity),Cell::Text(max_travel),Cell::Text(minimum_strip),Cell::Text(knife_thickness),Cell::Text(knife_gap),Cell::Text(knife_length),Cell::Text(guard_clearance),Cell::Text(guard_thickness),Cell::Text(fence_thickness),Cell::Text(slot_length),Cell::Text(slot_width),Cell::Text(slot_clearance),Cell::Text(knife_height),Cell::Text(table_length),Cell::Text(table_width)])?;}
        MeasureRecipe::DiamondWireCrosscut { wire_diameter, wire_span, max_section, guide_offset, return_offset, approach_clearance, exit_clearance, guide_pitch_radius, drive_pitch_radius, guide_width, drive_width, side_clearance, rail_half_width, drive_housing } => {
            put(76, &[Cell::Integer(owner), Cell::Text(wire_diameter), Cell::Text(wire_span), Cell::Text(max_section), Cell::Text(guide_offset), Cell::Text(return_offset), Cell::Text(approach_clearance), Cell::Text(exit_clearance), Cell::Text(guide_pitch_radius), Cell::Text(drive_pitch_radius), Cell::Text(guide_width), Cell::Text(drive_width), Cell::Text(side_clearance), Cell::Text(rail_half_width), Cell::Text(&drive_housing[0]), Cell::Text(&drive_housing[1]), Cell::Text(&drive_housing[2])])?;
        }
        MeasureRecipe::ColdSawCrosscut {blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,pivot_size,slot_x} => {put(78,&[Cell::Integer(owner),Cell::Text(blade_radius),Cell::Text(kerf),Cell::Text(arm_length),Cell::Text(spindle_radius),Cell::Text(spindle_width),Cell::Text(guard_width),Cell::Text(guard_height),Cell::Text(arm_width),Cell::Text(max_width),Cell::Text(max_height),Cell::Text(min_clamp_length),Cell::Text(min_offcut_length),Cell::Text(vise_clearance),Cell::Text(jaw_thickness),Cell::Text(jaw_length),Cell::Text(slot_width),Cell::Text(slot_clearance),Cell::Text(pivot_height),Cell::Text(pivot_offset_x),Cell::Text(start_angle),Cell::Text(end_angle),Cell::Text(&pivot_size[0]),Cell::Text(&pivot_size[1]),Cell::Text(&pivot_size[2]),Cell::Text(&slot_x[0]),Cell::Text(&slot_x[1])])?;}
        MeasureRecipe::ThicknesserPass {radius,width,depth,travel,remaining_web,maximum_depth,bed_half_width,base_support,roller_offsets,roller_radius,roller_width,roller_travel,hood_clearance,hood_height,hood_width,hood_length} => {put(86,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(width),Cell::Text(depth),Cell::Text(travel),Cell::Text(remaining_web),Cell::Text(maximum_depth),Cell::Text(bed_half_width),Cell::Text(base_support),Cell::Text(&roller_offsets[0]),Cell::Text(&roller_offsets[1]),Cell::Text(roller_radius),Cell::Text(roller_width),Cell::Text(roller_travel),Cell::Text(hood_clearance),Cell::Text(hood_height),Cell::Text(hood_width),Cell::Text(hood_length)])?;}
        MeasureRecipe::JointerPass {radius,width,depth,travel,remaining_web,maximum_depth,bed_half_width,table_clearance,table_lengths,minimum_support,fence_thickness,fence_height,guard_overhang,guard_height,guard_length} => {put(88,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(width),Cell::Text(depth),Cell::Text(travel),Cell::Text(remaining_web),Cell::Text(maximum_depth),Cell::Text(bed_half_width),Cell::Text(table_clearance),Cell::Text(&table_lengths[0]),Cell::Text(&table_lengths[1]),Cell::Text(minimum_support),Cell::Text(fence_thickness),Cell::Text(fence_height),Cell::Text(guard_overhang),Cell::Text(guard_height),Cell::Text(guard_length)])?;}
        MeasureRecipe::PocketJigDrill {angle,pocket_radius,pilot_radius,shoulder_depth,stop_depth,web,guide_inside,guide_outside,guide_near,guide_length,collar_radius,collar_length,pad_spacing,pad_half_width,pad_half_length,pad_offset,pad_height,minimum_stock} => {put(92,&[Cell::Integer(owner),Cell::Text(angle),Cell::Text(pocket_radius),Cell::Text(pilot_radius),Cell::Text(shoulder_depth),Cell::Text(stop_depth),Cell::Text(web),Cell::Text(guide_inside),Cell::Text(guide_outside),Cell::Text(guide_near),Cell::Text(guide_length),Cell::Text(collar_radius),Cell::Text(collar_length),Cell::Text(pad_spacing),Cell::Text(pad_half_width),Cell::Text(pad_half_length),Cell::Text(pad_offset),Cell::Text(pad_height),Cell::Text(minimum_stock)])?;}
        MeasureRecipe::WallSawPanel {blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height} => {put(94,&[Cell::Integer(owner),Cell::Text(blade_radius),Cell::Text(kerf),Cell::Text(max_cut_depth),Cell::Text(exposure),Cell::Text(rail_length),Cell::Text(rail_offset),Cell::Text(rail_width),Cell::Text(rail_stand_off),Cell::Text(carriage_width),Cell::Text(carriage_depth),Cell::Text(carriage_height),Cell::Text(guard_width),Cell::Text(guard_clearance),Cell::Text(guard_thickness),Cell::Text(spindle_radius),Cell::Text(minimum_side),Cell::Text(bracket_offset),Cell::Text(bracket_width),Cell::Text(bracket_height),Cell::Text(minimum_support_width),Cell::Text(minimum_support_height)])?;}
        MeasureRecipe::PalletizeLayer {workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance} => {put(98,&[Cell::Integer(owner),Cell::Text(workcell_width),Cell::Text(workcell_depth),Cell::Text(workcell_height),Cell::Text(minimum_lift),Cell::Text(maximum_opening),Cell::Text(jaw_thickness),Cell::Text(jaw_length),Cell::Text(jaw_elevation),Cell::Text(jaw_height),Cell::Text(release_gap),Cell::Text(head_half_width),Cell::Text(head_half_depth),Cell::Text(head_height),Cell::Text(head_clearance),Cell::Text(maximum_mass),Cell::Text(maximum_stack),Cell::Text(clearance)])?;}
        MeasureRecipe::AngleGrinderParting {wheel_radius,kerf,max_cut_depth,exposure,max_travel,min_clamp,min_offcut,approach_clearance,guard_thickness,guard_half_width,spindle_radius,spindle_reach,body_size,body_offset,handle_size,handle_offset,clamp_length,clamp_height,clamp_overhang} => {put(102,&[Cell::Integer(owner),Cell::Text(wheel_radius),Cell::Text(kerf),Cell::Text(max_cut_depth),Cell::Text(exposure),Cell::Text(max_travel),Cell::Text(min_clamp),Cell::Text(min_offcut),Cell::Text(approach_clearance),Cell::Text(guard_thickness),Cell::Text(guard_half_width),Cell::Text(spindle_radius),Cell::Text(spindle_reach),Cell::Text(&body_size[0]),Cell::Text(&body_size[1]),Cell::Text(&body_size[2]),Cell::Text(&body_offset[0]),Cell::Text(&body_offset[1]),Cell::Text(&body_offset[2]),Cell::Text(&handle_size[0]),Cell::Text(&handle_size[1]),Cell::Text(&handle_size[2]),Cell::Text(&handle_offset[0]),Cell::Text(&handle_offset[1]),Cell::Text(&handle_offset[2]),Cell::Text(clamp_length),Cell::Text(clamp_height),Cell::Text(clamp_overhang)])?;}
        MeasureRecipe::BiscuitJoinerSlot {radius,thickness,depth,travel,approach,edge_web,bottom_web,guard_width,guard_depth,guard_height,fence_width,fence_depth,fence_height} => {put(104,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(thickness),Cell::Text(depth),Cell::Text(travel),Cell::Text(approach),Cell::Text(edge_web),Cell::Text(bottom_web),Cell::Text(guard_width),Cell::Text(guard_depth),Cell::Text(guard_height),Cell::Text(fence_width),Cell::Text(fence_depth),Cell::Text(fence_height)])?;}
        MeasureRecipe::PillarCounterbore {diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge} => {put(106,&[Cell::Integer(owner),Cell::Text(diameter),Cell::Text(depth),Cell::Text(pilot_radius),Cell::Text(pilot_length),Cell::Text(usable_flute),Cell::Text(stroke),Cell::Text(approach),Cell::Text(head_radius),Cell::Text(head_height),Cell::Text(head_bottom_offset),Cell::Text(min_web),Cell::Text(min_edge)])?;}
        MeasureRecipe::WallChaserTwinKerf {width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,motor_size,motor_offset,dust_size,dust_offset} => {put(108,&[Cell::Integer(owner),Cell::Text(width),Cell::Text(length),Cell::Text(depth),Cell::Text(radius),Cell::Text(kerf),Cell::Text(max_depth),Cell::Text(feed_travel),Cell::Text(edge_web),Cell::Text(bottom_web),Cell::Text(shoe_length),Cell::Text(shoe_width),Cell::Text(shoe_offset),Cell::Text(guard_width),Cell::Text(guard_height),Cell::Text(&motor_size[0]),Cell::Text(&motor_size[1]),Cell::Text(&motor_size[2]),Cell::Text(&motor_offset[0]),Cell::Text(&motor_offset[1]),Cell::Text(&motor_offset[2]),Cell::Text(&dust_size[0]),Cell::Text(&dust_size[1]),Cell::Text(&dust_size[2]),Cell::Text(&dust_offset[0]),Cell::Text(&dust_offset[1]),Cell::Text(&dust_offset[2])])?;}
        MeasureRecipe::HollowChiselMortise {width,length,depth,chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,stroke,approach,index_travel,min_web,min_edge,head_size,head_bottom_offset} => {put(110,&[Cell::Integer(owner),Cell::Text(width),Cell::Text(length),Cell::Text(depth),Cell::Text(chisel_side),Cell::Text(chisel_inner),Cell::Text(chisel_length),Cell::Text(auger_diameter),Cell::Text(auger_length),Cell::Text(pilot_inset),Cell::Text(tip_height),Cell::Text(stroke),Cell::Text(approach),Cell::Text(index_travel),Cell::Text(min_web),Cell::Text(min_edge),Cell::Text(&head_size[0]),Cell::Text(&head_size[1]),Cell::Text(&head_size[2]),Cell::Text(head_bottom_offset)])?;}
        MeasureRecipe::CuringCompoundSpray {width,length,film,delay,standoff,fan,flow,speed,efficiency,nozzle_radius,chassis_size,traverse} => {put(112,&[Cell::Integer(owner),Cell::Text(width),Cell::Text(length),Cell::Text(film),Cell::Text(delay),Cell::Text(standoff),Cell::Text(fan),Cell::Text(flow),Cell::Text(speed),Cell::Text(efficiency),Cell::Text(nozzle_radius),Cell::Text(&chassis_size[0]),Cell::Text(&chassis_size[1]),Cell::Text(&chassis_size[2]),Cell::Text(traverse)])?;}
        MeasureRecipe::FloorSawCrosscut {radius,kerf,max_depth,exposure,exit_clearance,feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,wheelbase,motor_size,motor_offset} => {put(114,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(kerf),Cell::Text(max_depth),Cell::Text(exposure),Cell::Text(exit_clearance),Cell::Text(feed_travel),Cell::Text(minimum_side),Cell::Text(guard_width),Cell::Text(guard_height),Cell::Text(axle_radius),Cell::Text(axle_reach),Cell::Text(wheel_radius),Cell::Text(wheel_width),Cell::Text(wheel_track),Cell::Text(wheelbase),Cell::Text(&motor_size[0]),Cell::Text(&motor_size[1]),Cell::Text(&motor_size[2]),Cell::Text(&motor_offset[0]),Cell::Text(&motor_offset[1]),Cell::Text(&motor_offset[2])])?;}
        MeasureRecipe::ScrewGunDrive {shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,bit_radius,bit_engagement,bit_length,nose_radius,nose_length,approach,body_size,body_offset,handle_size,handle_offset,min_web,min_edge} => {put(116,&[Cell::Integer(owner),Cell::Text(shaft_radius),Cell::Text(length),Cell::Text(tip_length),Cell::Text(head_radius),Cell::Text(head_depth),Cell::Text(socket_radius),Cell::Text(socket_depth),Cell::Text(bit_radius),Cell::Text(bit_engagement),Cell::Text(bit_length),Cell::Text(nose_radius),Cell::Text(nose_length),Cell::Text(approach),Cell::Text(&body_size[0]),Cell::Text(&body_size[1]),Cell::Text(&body_size[2]),Cell::Text(&body_offset[0]),Cell::Text(&body_offset[1]),Cell::Text(&body_offset[2]),Cell::Text(&handle_size[0]),Cell::Text(&handle_size[1]),Cell::Text(&handle_size[2]),Cell::Text(&handle_offset[0]),Cell::Text(&handle_offset[1]),Cell::Text(&handle_offset[2]),Cell::Text(min_web),Cell::Text(min_edge)])?;}
        MeasureRecipe::CncRouterSlotRoute {width,length,depth,bed_width,bed_depth,flute_length,stroke,approach,feed_travel,minimum_web,minimum_edge,spindle_radius,spindle_height,spindle_bottom_offset,head_size,head_offset,cup_radius} => {put(118,&[Cell::Integer(owner),Cell::Text(width),Cell::Text(length),Cell::Text(depth),Cell::Text(bed_width),Cell::Text(bed_depth),Cell::Text(flute_length),Cell::Text(stroke),Cell::Text(approach),Cell::Text(feed_travel),Cell::Text(minimum_web),Cell::Text(minimum_edge),Cell::Text(spindle_radius),Cell::Text(spindle_height),Cell::Text(spindle_bottom_offset),Cell::Text(&head_size[0]),Cell::Text(&head_size[1]),Cell::Text(&head_size[2]),Cell::Text(&head_offset[0]),Cell::Text(&head_offset[1]),Cell::Text(&head_offset[2]),Cell::Text(cup_radius)])?;}
        MeasureRecipe::NailGunContact {radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset} => {put(120,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(length),Cell::Text(tip_length),Cell::Text(head_radius),Cell::Text(head_height),Cell::Text(nose_radius),Cell::Text(nose_opening_radius),Cell::Text(nose_height),Cell::Text(contact_travel),Cell::Text(approach),Cell::Text(minimum_edge),Cell::Text(minimum_bottom_web),Cell::Text(&body_size[0]),Cell::Text(&body_size[1]),Cell::Text(&body_size[2]),Cell::Text(&body_offset[0]),Cell::Text(&body_offset[1]),Cell::Text(&body_offset[2]),Cell::Text(&handle_size[0]),Cell::Text(&handle_size[1]),Cell::Text(&handle_size[2]),Cell::Text(&handle_offset[0]),Cell::Text(&handle_offset[1]),Cell::Text(&handle_offset[2]),Cell::Text(&magazine_size[0]),Cell::Text(&magazine_size[1]),Cell::Text(&magazine_size[2]),Cell::Text(&magazine_offset[0]),Cell::Text(&magazine_offset[1]),Cell::Text(&magazine_offset[2])])?;}
        MeasureRecipe::RotaryHammerAnchorBore {radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset} => {put(122,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(depth),Cell::Text(tip_length),Cell::Text(max_drill_depth),Cell::Text(usable_bit_length),Cell::Text(stop_depth),Cell::Text(approach),Cell::Text(minimum_web),Cell::Text(minimum_edge),Cell::Text(collar_radius),Cell::Text(collar_height),Cell::Text(guard_radius),Cell::Text(guard_height),Cell::Text(&body_size[0]),Cell::Text(&body_size[1]),Cell::Text(&body_size[2]),Cell::Text(&body_offset[0]),Cell::Text(&body_offset[1]),Cell::Text(&body_offset[2])])?;}
        MeasureRecipe::ForstnerBore {radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web} => {put(100,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(flat_depth),Cell::Text(spur_radius),Cell::Text(spur_depth),Cell::Text(clearance),Cell::Text(quill_travel),Cell::Text(projection),Cell::Text(chuck_radius),Cell::Text(chuck_height),Cell::Text(edge_web),Cell::Text(bottom_web)])?;}
        MeasureRecipe::SlidingMiter {radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,clamp_size} => {put(84,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(kerf),Cell::Text(max_cut_depth),Cell::Text(max_cut_width),Cell::Text(max_miter_angle),Cell::Text(slide_travel),Cell::Text(arm_length),Cell::Text(pivot_height),Cell::Text(lower_angle),Cell::Text(raise_angle),Cell::Text(min_clamp),Cell::Text(min_offcut),Cell::Text(blade_clearance),Cell::Text(guard_thickness),Cell::Text(guard_clearance),Cell::Text(fence_thickness),Cell::Text(fence_height),Cell::Text(arm_width),Cell::Text(bed_length),Cell::Text(bed_width),Cell::Text(slot_length),Cell::Text(slot_width),Cell::Text(slot_clearance),Cell::Text(fence_opening),Cell::Text(&clamp_size[0]),Cell::Text(&clamp_size[1]),Cell::Text(&clamp_size[2])])?;}
        MeasureRecipe::CircularCrosscut { radius, kerf, exposure, tilt, travel, min_side, shoe_length, shoe_width, shoe_thickness, slot_length, slot_width, guard_thickness, guard_start_z, guard_half_width, min_shoe_bearing, motor_size, motor_offset } => {
            put(82, &[Cell::Integer(owner), Cell::Text(radius), Cell::Text(kerf), Cell::Text(exposure), Cell::Text(tilt), Cell::Text(travel), Cell::Text(min_side), Cell::Text(shoe_length), Cell::Text(shoe_width), Cell::Text(shoe_thickness), Cell::Text(slot_length), Cell::Text(slot_width), Cell::Text(guard_thickness), Cell::Text(guard_start_z), Cell::Text(guard_half_width), Cell::Text(min_shoe_bearing), Cell::Text(&motor_size[0]), Cell::Text(&motor_size[1]), Cell::Text(&motor_size[2]), Cell::Text(&motor_offset[0]), Cell::Text(&motor_offset[1]), Cell::Text(&motor_offset[2])])?;
        }
        MeasureRecipe::OrbitalSand { pad_radius, orbit_radius, abrasion_depth, min_remaining, row_pitch, head_radius, head_height, grit, grain_angle, orbit_hz, feed_speed, required_material } => { if *required_material != crate::snapshot::StockMaterial::Timber {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"orbital sand requires timber"));} put(90,&[Cell::Integer(owner),Cell::Text(pad_radius),Cell::Text(orbit_radius),Cell::Text(abrasion_depth),Cell::Text(min_remaining),Cell::Text(row_pitch),Cell::Text(head_radius),Cell::Text(head_height),Cell::Text(grit),Cell::Text(grain_angle),Cell::Text(orbit_hz),Cell::Text(feed_speed),Cell::Text(required_material.key())])?; }
        MeasureRecipe::DiamondPowerCrosscut {radius,kerf,exposure,max_depth,max_travel,min_side,guard_half_width,guard_thickness,guard_start_z,support_clearance,min_support,head_size,head_offset,handle_size,handle_offset} => {put(96,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(kerf),Cell::Text(exposure),Cell::Text(max_depth),Cell::Text(max_travel),Cell::Text(min_side),Cell::Text(guard_half_width),Cell::Text(guard_thickness),Cell::Text(guard_start_z),Cell::Text(support_clearance),Cell::Text(min_support),Cell::Text(&head_size[0]),Cell::Text(&head_size[1]),Cell::Text(&head_size[2]),Cell::Text(&head_offset[0]),Cell::Text(&head_offset[1]),Cell::Text(&head_offset[2]),Cell::Text(&handle_size[0]),Cell::Text(&handle_size[1]),Cell::Text(&handle_size[2]),Cell::Text(&handle_offset[0]),Cell::Text(&handle_offset[1]),Cell::Text(&handle_offset[2])])?;}
        MeasureRecipe::ChainBarCrosscut {family,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle} => {put(74,&[Cell::Integer(owner),Cell::Text(family.key()),Cell::Text(kerf),Cell::Text(bar_length),Cell::Text(max_cut_depth),Cell::Text(bar_width),Cell::Text(nose_radius),Cell::Text(upper_clearance),Cell::Text(lower_clearance),Cell::Text(&housing[0]),Cell::Text(&housing[1]),Cell::Text(&housing[2]),Cell::Text(&handle[0]),Cell::Text(&handle[1]),Cell::Text(&handle[2])])?;}
        MeasureRecipe::PlungeGroove {radius,kerf,depth,min_web,travel} => {put(70,&[Cell::Integer(owner),Cell::Text(radius),Cell::Text(kerf),Cell::Text(depth),Cell::Text(min_web),Cell::Text(travel)])?;}
        MeasureRecipe::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length } => {
            put(57,&[Cell::Integer(owner),Cell::Text(process.key()),Cell::Integer(i64::from(*edge_start)),Cell::Text(kerf),Cell::Text(nozzle_diameter),Cell::Text(standoff),Cell::Text(max_standoff),Cell::Text(max_thickness),Cell::Text(max_length)])?;
        }
        MeasureRecipe::AnnularDrill { diameter, wall_thickness, stroke_depth, required_material } => {
            if !matches!(required_material, crate::snapshot::StockMaterial::Concrete | crate::snapshot::StockMaterial::MildSteel) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid annular material")); }
            put(55, &[Cell::Integer(owner),Cell::Text(diameter),Cell::Text(wall_thickness),Cell::Text(stroke_depth),Cell::Text(required_material.key())])?;
        }
        MeasureRecipe::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } => {
            put(53, &[Cell::Integer(owner), Cell::Text(kerf), Cell::Text(blade_width), Cell::Text(minimum_radius), Cell::Text(throat_depth), Cell::Text(max_cut_height)])?;
        }
        MeasureRecipe::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length } => {
            put(51, &[Cell::Integer(owner), Cell::Text(die_opening), Cell::Text(bend_length), Cell::Text(max_stroke), Cell::Text(bend_radius), Cell::Text(bend_angle), Cell::Text(max_thickness), Cell::Text(table_length)])?;
        }
        MeasureRecipe::ShearSheet { gap, length, max_thickness, rake } => {
            put(49, &[Cell::Integer(owner), Cell::Text(gap), Cell::Text(length), Cell::Text(max_thickness), Cell::Text(rake)])?;
        }
        MeasureRecipe::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration } => {
            put(47, &[Cell::Integer(owner), Cell::Text(needle_radius), Cell::Text(needle_length), Cell::Text(immersion_depth), Cell::Text(action_radius), Cell::Text(duration)])?;
        }
        MeasureRecipe::ToolChange { tool_index, probe_radius, flange_offset, change_time, reach } => {
            put(44, &[Cell::Integer(owner), Cell::Text(tool_index), Cell::Text(probe_radius), Cell::Text(flange_offset), Cell::Text(change_time), Cell::Text(reach)])?;
        }
    }
    Ok(())
}
pub(crate) fn text(row: &SqliteRow, index: usize, c: &mut SqliteSnapshotControl<'_>) -> Result<String, ValueError> {
    Reconstruction::new(c)?.text(row.text(index)?)
}
pub fn read_recipe<'a, R: RecipeRows<'a>>(kind: &str, parent: i64, rows: &mut R, c: &mut SqliteSnapshotControl<'_>) -> Result<MeasureRecipe, ValueError> {
    Ok(match kind {
        "discCut" => {
            let row = rows.one(14, parent, c)?;
            use crate::snapshot::DiscOrientation;
            let orientation = match (row.text(4)?, row.optional_text(5)?) {
                ("axial", None) => DiscOrientation::Axial {},
                ("edgeOn", None) => DiscOrientation::EdgeOn {},
                ("bevel", Some(_)) => DiscOrientation::Bevel { angle: text(row, 5, c)? },
                ("miter", Some(_)) => DiscOrientation::Miter { angle: text(row, 5, c)? },
                _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid disc orientation")),
            };
            MeasureRecipe::DiscCut { diameter: text(row, 2, c)?, kerf: text(row, 3, c)?, orientation }
        }
        "bladeCut" => {
            let row = rows.one(15, parent, c)?;
            MeasureRecipe::BladeCut { kerf: text(row, 2, c)?, length: text(row, 3, c)?, depth: text(row, 4, c)? }
        }
        "routedPass" => {
            let row = rows.one(ROUTED_RECIPE_TABLE, parent, c)?;
            MeasureRecipe::RoutedPass { diameter: text(row, 2, c)?, depth: text(row, 3, c)? }
        }
        "pocketCut" => {
            let row = rows.one(16, parent, c)?;
            MeasureRecipe::PocketCut { diameter: text(row, 2, c)?, depth: text(row, 3, c)? }
        }
        "countersinkCut" => {
            let row = rows.one(43, parent, c)?;
            MeasureRecipe::CountersinkCut { bore: text(row, 2, c)?, cutter: text(row, 3, c)?, depth: text(row, 4, c)?, angle: text(row, 5, c)? }
        }
        "boreDrill" => {
            let row = rows.one(17, parent, c)?;
            MeasureRecipe::BoreDrill { radius: text(row, 2, c)?, depth: text(row, 3, c)? }
        }
        "cylinderAttach" => {
            let row = rows.one(18, parent, c)?;
            MeasureRecipe::CylinderAttach { radius: text(row, 2, c)?, length: text(row, 3, c)? }
        }
        "boxAttach" => {
            let row = rows.one(19, parent, c)?;
            MeasureRecipe::BoxAttach { width: text(row, 2, c)?, depth: text(row, 3, c)?, height: text(row, 4, c)? }
        }
        "slotCut" => {
            let row = rows.one(32, parent, c)?;
            MeasureRecipe::SlotCut { width: text(row, 2, c)?, length: text(row, 3, c)?, depth: text(row, 4, c)? }
        }
        "sphereCut" => {
            let row = rows.one(33, parent, c)?;
            MeasureRecipe::SphereCut { radius: text(row, 2, c)? }
        }
        "sphereAttach" => {
            let row = rows.one(34, parent, c)?;
            MeasureRecipe::SphereAttach { radius: text(row, 2, c)? }
        }
        "wetCure" => {
            let row = rows.one(38, parent, c)?;
            MeasureRecipe::WetCure { duration: text(row, 2, c)?, width: text(row, 3, c)?, depth: text(row, 4, c)? }
        }
        "spotWeld" => {
            let row=rows.one(61,parent,c)?;
            MeasureRecipe::SpotWeld {electrode_radius:text(row,2,c)?,nugget_radius:text(row,3,c)?,lower_penetration:text(row,4,c)?,upper_penetration:text(row,5,c)?,stroke:text(row,6,c)?,max_stack:text(row,7,c)?,throat_reach:text(row,8,c)?}
        }
        "blindRivet" => { let row=rows.one(63,parent,c)?; MeasureRecipe::BlindRivet {shank_radius:text(row,2,c)?,body_length:text(row,3,c)?,min_grip:text(row,4,c)?,max_grip:text(row,5,c)?,min_radial_clearance:text(row,6,c)?,max_radial_clearance:text(row,7,c)?,head_radius:text(row,8,c)?,head_height:text(row,9,c)?,upset_radius:text(row,10,c)?,upset_height:text(row,11,c)?,nose_radius:text(row,12,c)?,nose_length:text(row,13,c)?,mandrel_radius:text(row,14,c)?} }
        "twistDrill" => { let row=rows.one(65,parent,c)?; let through=match row.integer(2)? {0=>false,1=>true,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid drill mode"))};let required_material=match row.text(3)? {"mildSteel"=>crate::snapshot::StockMaterial::MildSteel,"timber"=>crate::snapshot::StockMaterial::Timber,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid drill material"))}; MeasureRecipe::TwistDrill {through,required_material,radius:text(row,4,c)?,point_angle:text(row,5,c)?,fluted_depth:text(row,6,c)?,stroke:text(row,7,c)?,bore_depth:text(row,8,c)?,remaining_web:text(row,9,c)?,clearance:text(row,10,c)?} }
        "dadoCut" => {let row=rows.one(68,parent,c)?;MeasureRecipe::DadoCut {radius:text(row,2,c)?,width:text(row,3,c)?,exposure:text(row,4,c)?,remaining_web:text(row,5,c)?,travel:text(row,6,c)?}}
        "tableRip" => {let row=rows.one(80,parent,c)?;MeasureRecipe::TableRip {radius:text(row,2,c)?,kerf:text(row,3,c)?,exposure:text(row,4,c)?,maximum_cut_height:text(row,5,c)?,fence_capacity:text(row,6,c)?,max_travel:text(row,7,c)?,minimum_strip:text(row,8,c)?,knife_thickness:text(row,9,c)?,knife_gap:text(row,10,c)?,knife_length:text(row,11,c)?,guard_clearance:text(row,12,c)?,guard_thickness:text(row,13,c)?,fence_thickness:text(row,14,c)?,slot_length:text(row,15,c)?,slot_width:text(row,16,c)?,slot_clearance:text(row,17,c)?,knife_height:text(row,18,c)?,table_length:text(row,19,c)?,table_width:text(row,20,c)?}}
        "diamondWireCrosscut" => {
            let row = rows.one(76, parent, c)?;
            MeasureRecipe::DiamondWireCrosscut { wire_diameter: text(row, 2, c)?, wire_span: text(row, 3, c)?, max_section: text(row, 4, c)?, guide_offset: text(row, 5, c)?, return_offset: text(row, 6, c)?, approach_clearance: text(row, 7, c)?, exit_clearance: text(row, 8, c)?, guide_pitch_radius: text(row, 9, c)?, drive_pitch_radius: text(row, 10, c)?, guide_width: text(row, 11, c)?, drive_width: text(row, 12, c)?, side_clearance: text(row, 13, c)?, rail_half_width: text(row, 14, c)?, drive_housing: [text(row, 15, c)?, text(row, 16, c)?, text(row, 17, c)?] }
        }
        "coldSawCrosscut" => {let row=rows.one(78,parent,c)?;MeasureRecipe::ColdSawCrosscut {blade_radius:text(row,2,c)?,kerf:text(row,3,c)?,arm_length:text(row,4,c)?,spindle_radius:text(row,5,c)?,spindle_width:text(row,6,c)?,guard_width:text(row,7,c)?,guard_height:text(row,8,c)?,arm_width:text(row,9,c)?,max_width:text(row,10,c)?,max_height:text(row,11,c)?,min_clamp_length:text(row,12,c)?,min_offcut_length:text(row,13,c)?,vise_clearance:text(row,14,c)?,jaw_thickness:text(row,15,c)?,jaw_length:text(row,16,c)?,slot_width:text(row,17,c)?,slot_clearance:text(row,18,c)?,pivot_height:text(row,19,c)?,pivot_offset_x:text(row,20,c)?,start_angle:text(row,21,c)?,end_angle:text(row,22,c)?,pivot_size:[text(row,23,c)?,text(row,24,c)?,text(row,25,c)?],slot_x:[text(row,26,c)?,text(row,27,c)?]}}
        "thicknesserPass" => {let row=rows.one(86,parent,c)?;MeasureRecipe::ThicknesserPass {radius:text(row,2,c)?,width:text(row,3,c)?,depth:text(row,4,c)?,travel:text(row,5,c)?,remaining_web:text(row,6,c)?,maximum_depth:text(row,7,c)?,bed_half_width:text(row,8,c)?,base_support:text(row,9,c)?,roller_offsets:[text(row,10,c)?,text(row,11,c)?],roller_radius:text(row,12,c)?,roller_width:text(row,13,c)?,roller_travel:text(row,14,c)?,hood_clearance:text(row,15,c)?,hood_height:text(row,16,c)?,hood_width:text(row,17,c)?,hood_length:text(row,18,c)?}}
        "jointerPass" => {let row=rows.one(88,parent,c)?;MeasureRecipe::JointerPass {radius:text(row,2,c)?,width:text(row,3,c)?,depth:text(row,4,c)?,travel:text(row,5,c)?,remaining_web:text(row,6,c)?,maximum_depth:text(row,7,c)?,bed_half_width:text(row,8,c)?,table_clearance:text(row,9,c)?,table_lengths:[text(row,10,c)?,text(row,11,c)?],minimum_support:text(row,12,c)?,fence_thickness:text(row,13,c)?,fence_height:text(row,14,c)?,guard_overhang:text(row,15,c)?,guard_height:text(row,16,c)?,guard_length:text(row,17,c)?}}
        "pocketJigDrill" => {let row=rows.one(92,parent,c)?;MeasureRecipe::PocketJigDrill {angle:text(row,2,c)?,pocket_radius:text(row,3,c)?,pilot_radius:text(row,4,c)?,shoulder_depth:text(row,5,c)?,stop_depth:text(row,6,c)?,web:text(row,7,c)?,guide_inside:text(row,8,c)?,guide_outside:text(row,9,c)?,guide_near:text(row,10,c)?,guide_length:text(row,11,c)?,collar_radius:text(row,12,c)?,collar_length:text(row,13,c)?,pad_spacing:text(row,14,c)?,pad_half_width:text(row,15,c)?,pad_half_length:text(row,16,c)?,pad_offset:text(row,17,c)?,pad_height:text(row,18,c)?,minimum_stock:text(row,19,c)?}}
        "wallSawPanel" => {let row=rows.one(94,parent,c)?;MeasureRecipe::WallSawPanel {blade_radius:text(row,2,c)?,kerf:text(row,3,c)?,max_cut_depth:text(row,4,c)?,exposure:text(row,5,c)?,rail_length:text(row,6,c)?,rail_offset:text(row,7,c)?,rail_width:text(row,8,c)?,rail_stand_off:text(row,9,c)?,carriage_width:text(row,10,c)?,carriage_depth:text(row,11,c)?,carriage_height:text(row,12,c)?,guard_width:text(row,13,c)?,guard_clearance:text(row,14,c)?,guard_thickness:text(row,15,c)?,spindle_radius:text(row,16,c)?,minimum_side:text(row,17,c)?,bracket_offset:text(row,18,c)?,bracket_width:text(row,19,c)?,bracket_height:text(row,20,c)?,minimum_support_width:text(row,21,c)?,minimum_support_height:text(row,22,c)?}}
        "palletizeLayer" => {let row=rows.one(98,parent,c)?;MeasureRecipe::PalletizeLayer {workcell_width:text(row,2,c)?,workcell_depth:text(row,3,c)?,workcell_height:text(row,4,c)?,minimum_lift:text(row,5,c)?,maximum_opening:text(row,6,c)?,jaw_thickness:text(row,7,c)?,jaw_length:text(row,8,c)?,jaw_elevation:text(row,9,c)?,jaw_height:text(row,10,c)?,release_gap:text(row,11,c)?,head_half_width:text(row,12,c)?,head_half_depth:text(row,13,c)?,head_height:text(row,14,c)?,head_clearance:text(row,15,c)?,maximum_mass:text(row,16,c)?,maximum_stack:text(row,17,c)?,clearance:text(row,18,c)?}}
        "angleGrinderParting" => {let row=rows.one(102,parent,c)?;MeasureRecipe::AngleGrinderParting {wheel_radius:text(row,2,c)?,kerf:text(row,3,c)?,max_cut_depth:text(row,4,c)?,exposure:text(row,5,c)?,max_travel:text(row,6,c)?,min_clamp:text(row,7,c)?,min_offcut:text(row,8,c)?,approach_clearance:text(row,9,c)?,guard_thickness:text(row,10,c)?,guard_half_width:text(row,11,c)?,spindle_radius:text(row,12,c)?,spindle_reach:text(row,13,c)?,body_size:[text(row,14,c)?,text(row,15,c)?,text(row,16,c)?],body_offset:[text(row,17,c)?,text(row,18,c)?,text(row,19,c)?],handle_size:[text(row,20,c)?,text(row,21,c)?,text(row,22,c)?],handle_offset:[text(row,23,c)?,text(row,24,c)?,text(row,25,c)?],clamp_length:text(row,26,c)?,clamp_height:text(row,27,c)?,clamp_overhang:text(row,28,c)?}}
        "biscuitJoinerSlot" => {let row=rows.one(104,parent,c)?;MeasureRecipe::BiscuitJoinerSlot {radius:text(row,2,c)?,thickness:text(row,3,c)?,depth:text(row,4,c)?,travel:text(row,5,c)?,approach:text(row,6,c)?,edge_web:text(row,7,c)?,bottom_web:text(row,8,c)?,guard_width:text(row,9,c)?,guard_depth:text(row,10,c)?,guard_height:text(row,11,c)?,fence_width:text(row,12,c)?,fence_depth:text(row,13,c)?,fence_height:text(row,14,c)?}}
        "pillarCounterbore" => {let row=rows.one(106,parent,c)?;MeasureRecipe::PillarCounterbore {diameter:text(row,2,c)?,depth:text(row,3,c)?,pilot_radius:text(row,4,c)?,pilot_length:text(row,5,c)?,usable_flute:text(row,6,c)?,stroke:text(row,7,c)?,approach:text(row,8,c)?,head_radius:text(row,9,c)?,head_height:text(row,10,c)?,head_bottom_offset:text(row,11,c)?,min_web:text(row,12,c)?,min_edge:text(row,13,c)?}}
        "wallChaserTwinKerf" => {let row=rows.one(108,parent,c)?;MeasureRecipe::WallChaserTwinKerf {width:text(row,2,c)?,length:text(row,3,c)?,depth:text(row,4,c)?,radius:text(row,5,c)?,kerf:text(row,6,c)?,max_depth:text(row,7,c)?,feed_travel:text(row,8,c)?,edge_web:text(row,9,c)?,bottom_web:text(row,10,c)?,shoe_length:text(row,11,c)?,shoe_width:text(row,12,c)?,shoe_offset:text(row,13,c)?,guard_width:text(row,14,c)?,guard_height:text(row,15,c)?,motor_size:[text(row,16,c)?,text(row,17,c)?,text(row,18,c)?],motor_offset:[text(row,19,c)?,text(row,20,c)?,text(row,21,c)?],dust_size:[text(row,22,c)?,text(row,23,c)?,text(row,24,c)?],dust_offset:[text(row,25,c)?,text(row,26,c)?,text(row,27,c)?]}}
        "hollowChiselMortise" => {let row=rows.one(110,parent,c)?;MeasureRecipe::HollowChiselMortise {width:text(row,2,c)?,length:text(row,3,c)?,depth:text(row,4,c)?,chisel_side:text(row,5,c)?,chisel_inner:text(row,6,c)?,chisel_length:text(row,7,c)?,auger_diameter:text(row,8,c)?,auger_length:text(row,9,c)?,pilot_inset:text(row,10,c)?,tip_height:text(row,11,c)?,stroke:text(row,12,c)?,approach:text(row,13,c)?,index_travel:text(row,14,c)?,min_web:text(row,15,c)?,min_edge:text(row,16,c)?,head_size:[text(row,17,c)?,text(row,18,c)?,text(row,19,c)?],head_bottom_offset:text(row,20,c)?}}
        "curingCompoundSpray" => {let row=rows.one(112,parent,c)?;MeasureRecipe::CuringCompoundSpray {width:text(row,2,c)?,length:text(row,3,c)?,film:text(row,4,c)?,delay:text(row,5,c)?,standoff:text(row,6,c)?,fan:text(row,7,c)?,flow:text(row,8,c)?,speed:text(row,9,c)?,efficiency:text(row,10,c)?,nozzle_radius:text(row,11,c)?,chassis_size:[text(row,12,c)?,text(row,13,c)?,text(row,14,c)?],traverse:text(row,15,c)?}}
        "floorSawCrosscut" => {let row=rows.one(114,parent,c)?;MeasureRecipe::FloorSawCrosscut {radius:text(row,2,c)?,kerf:text(row,3,c)?,max_depth:text(row,4,c)?,exposure:text(row,5,c)?,exit_clearance:text(row,6,c)?,feed_travel:text(row,7,c)?,minimum_side:text(row,8,c)?,guard_width:text(row,9,c)?,guard_height:text(row,10,c)?,axle_radius:text(row,11,c)?,axle_reach:text(row,12,c)?,wheel_radius:text(row,13,c)?,wheel_width:text(row,14,c)?,wheel_track:text(row,15,c)?,wheelbase:text(row,16,c)?,motor_size:[text(row,17,c)?,text(row,18,c)?,text(row,19,c)?],motor_offset:[text(row,20,c)?,text(row,21,c)?,text(row,22,c)?]}}
        "screwGunDrive" => {let row=rows.one(116,parent,c)?;MeasureRecipe::ScrewGunDrive {shaft_radius:text(row,2,c)?,length:text(row,3,c)?,tip_length:text(row,4,c)?,head_radius:text(row,5,c)?,head_depth:text(row,6,c)?,socket_radius:text(row,7,c)?,socket_depth:text(row,8,c)?,bit_radius:text(row,9,c)?,bit_engagement:text(row,10,c)?,bit_length:text(row,11,c)?,nose_radius:text(row,12,c)?,nose_length:text(row,13,c)?,approach:text(row,14,c)?,body_size:[text(row,15,c)?,text(row,16,c)?,text(row,17,c)?],body_offset:[text(row,18,c)?,text(row,19,c)?,text(row,20,c)?],handle_size:[text(row,21,c)?,text(row,22,c)?,text(row,23,c)?],handle_offset:[text(row,24,c)?,text(row,25,c)?,text(row,26,c)?],min_web:text(row,27,c)?,min_edge:text(row,28,c)?}}
        "cncRouterSlotRoute" => {let row=rows.one(118,parent,c)?;MeasureRecipe::CncRouterSlotRoute {width:text(row,2,c)?,length:text(row,3,c)?,depth:text(row,4,c)?,bed_width:text(row,5,c)?,bed_depth:text(row,6,c)?,flute_length:text(row,7,c)?,stroke:text(row,8,c)?,approach:text(row,9,c)?,feed_travel:text(row,10,c)?,minimum_web:text(row,11,c)?,minimum_edge:text(row,12,c)?,spindle_radius:text(row,13,c)?,spindle_height:text(row,14,c)?,spindle_bottom_offset:text(row,15,c)?,head_size:[text(row,16,c)?,text(row,17,c)?,text(row,18,c)?],head_offset:[text(row,19,c)?,text(row,20,c)?,text(row,21,c)?],cup_radius:text(row,22,c)?}}
        "nailGunContact" => {let row=rows.one(120,parent,c)?;MeasureRecipe::NailGunContact {radius:text(row,2,c)?,length:text(row,3,c)?,tip_length:text(row,4,c)?,head_radius:text(row,5,c)?,head_height:text(row,6,c)?,nose_radius:text(row,7,c)?,nose_opening_radius:text(row,8,c)?,nose_height:text(row,9,c)?,contact_travel:text(row,10,c)?,approach:text(row,11,c)?,minimum_edge:text(row,12,c)?,minimum_bottom_web:text(row,13,c)?,body_size:[text(row,14,c)?,text(row,15,c)?,text(row,16,c)?],body_offset:[text(row,17,c)?,text(row,18,c)?,text(row,19,c)?],handle_size:[text(row,20,c)?,text(row,21,c)?,text(row,22,c)?],handle_offset:[text(row,23,c)?,text(row,24,c)?,text(row,25,c)?],magazine_size:[text(row,26,c)?,text(row,27,c)?,text(row,28,c)?],magazine_offset:[text(row,29,c)?,text(row,30,c)?,text(row,31,c)?]}}
        "rotaryHammerAnchorBore" => {let row=rows.one(122,parent,c)?;MeasureRecipe::RotaryHammerAnchorBore {radius:text(row,2,c)?,depth:text(row,3,c)?,tip_length:text(row,4,c)?,max_drill_depth:text(row,5,c)?,usable_bit_length:text(row,6,c)?,stop_depth:text(row,7,c)?,approach:text(row,8,c)?,minimum_web:text(row,9,c)?,minimum_edge:text(row,10,c)?,collar_radius:text(row,11,c)?,collar_height:text(row,12,c)?,guard_radius:text(row,13,c)?,guard_height:text(row,14,c)?,body_size:[text(row,15,c)?,text(row,16,c)?,text(row,17,c)?],body_offset:[text(row,18,c)?,text(row,19,c)?,text(row,20,c)?]}}
        "forstnerBore" => {let row=rows.one(100,parent,c)?;MeasureRecipe::ForstnerBore {radius:text(row,2,c)?,flat_depth:text(row,3,c)?,spur_radius:text(row,4,c)?,spur_depth:text(row,5,c)?,clearance:text(row,6,c)?,quill_travel:text(row,7,c)?,projection:text(row,8,c)?,chuck_radius:text(row,9,c)?,chuck_height:text(row,10,c)?,edge_web:text(row,11,c)?,bottom_web:text(row,12,c)?}}
        "slidingMiter" => {let row=rows.one(84,parent,c)?;MeasureRecipe::SlidingMiter {radius:text(row,2,c)?,kerf:text(row,3,c)?,max_cut_depth:text(row,4,c)?,max_cut_width:text(row,5,c)?,max_miter_angle:text(row,6,c)?,slide_travel:text(row,7,c)?,arm_length:text(row,8,c)?,pivot_height:text(row,9,c)?,lower_angle:text(row,10,c)?,raise_angle:text(row,11,c)?,min_clamp:text(row,12,c)?,min_offcut:text(row,13,c)?,blade_clearance:text(row,14,c)?,guard_thickness:text(row,15,c)?,guard_clearance:text(row,16,c)?,fence_thickness:text(row,17,c)?,fence_height:text(row,18,c)?,arm_width:text(row,19,c)?,bed_length:text(row,20,c)?,bed_width:text(row,21,c)?,slot_length:text(row,22,c)?,slot_width:text(row,23,c)?,slot_clearance:text(row,24,c)?,fence_opening:text(row,25,c)?,clamp_size:[text(row,26,c)?,text(row,27,c)?,text(row,28,c)?]}}
        "circularCrosscut" => {
            let row = rows.one(82, parent, c)?;
            MeasureRecipe::CircularCrosscut { radius: text(row, 2, c)?, kerf: text(row, 3, c)?, exposure: text(row, 4, c)?, tilt: text(row, 5, c)?, travel: text(row, 6, c)?, min_side: text(row, 7, c)?, shoe_length: text(row, 8, c)?, shoe_width: text(row, 9, c)?, shoe_thickness: text(row, 10, c)?, slot_length: text(row, 11, c)?, slot_width: text(row, 12, c)?, guard_thickness: text(row, 13, c)?, guard_start_z: text(row, 14, c)?, guard_half_width: text(row, 15, c)?, min_shoe_bearing: text(row, 16, c)?, motor_size: [text(row, 17, c)?, text(row, 18, c)?, text(row, 19, c)?], motor_offset: [text(row, 20, c)?, text(row, 21, c)?, text(row, 22, c)?] }
        }
        "orbitalSand" => {let row=rows.one(90,parent,c)?;let required_material=match row.text(13)? {"timber"=>crate::snapshot::StockMaterial::Timber,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"orbital sand requires timber"))};MeasureRecipe::OrbitalSand {pad_radius:text(row,2,c)?,orbit_radius:text(row,3,c)?,abrasion_depth:text(row,4,c)?,min_remaining:text(row,5,c)?,row_pitch:text(row,6,c)?,head_radius:text(row,7,c)?,head_height:text(row,8,c)?,grit:text(row,9,c)?,grain_angle:text(row,10,c)?,orbit_hz:text(row,11,c)?,feed_speed:text(row,12,c)?,required_material}}
        "diamondPowerCrosscut" => {let row=rows.one(96,parent,c)?;MeasureRecipe::DiamondPowerCrosscut {radius:text(row,2,c)?,kerf:text(row,3,c)?,exposure:text(row,4,c)?,max_depth:text(row,5,c)?,max_travel:text(row,6,c)?,min_side:text(row,7,c)?,guard_half_width:text(row,8,c)?,guard_thickness:text(row,9,c)?,guard_start_z:text(row,10,c)?,support_clearance:text(row,11,c)?,min_support:text(row,12,c)?,head_size:[text(row,13,c)?,text(row,14,c)?,text(row,15,c)?],head_offset:[text(row,16,c)?,text(row,17,c)?,text(row,18,c)?],handle_size:[text(row,19,c)?,text(row,20,c)?,text(row,21,c)?],handle_offset:[text(row,22,c)?,text(row,23,c)?,text(row,24,c)?]}}
        "chainBarCrosscut" => {let row=rows.one(74,parent,c)?;let family=crate::snapshot::ChainBarFamily::from_key(row.text(2)?).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"invalid chain family"))?;MeasureRecipe::ChainBarCrosscut {family,kerf:text(row,3,c)?,bar_length:text(row,4,c)?,max_cut_depth:text(row,5,c)?,bar_width:text(row,6,c)?,nose_radius:text(row,7,c)?,upper_clearance:text(row,8,c)?,lower_clearance:text(row,9,c)?,housing:[text(row,10,c)?,text(row,11,c)?,text(row,12,c)?],handle:[text(row,13,c)?,text(row,14,c)?,text(row,15,c)?]}}
        "horizontalBandCrosscut" => {let row=rows.one(72,parent,c)?;MeasureRecipe::HorizontalBandCrosscut {kerf:text(row,2,c)?,blade_width:text(row,3,c)?,throat_depth:text(row,4,c)?,max_cut_height:text(row,5,c)?,minimum_clamp_length:text(row,6,c)?,minimum_offcut_length:text(row,7,c)?,approach_clearance:text(row,8,c)?}}
        "plungeGroove" => {let row=rows.one(70,parent,c)?;MeasureRecipe::PlungeGroove {radius:text(row,2,c)?,kerf:text(row,3,c)?,depth:text(row,4,c)?,min_web:text(row,5,c)?,travel:text(row,6,c)?}}
        "throughProfile" => {
            let row=rows.one(57,parent,c)?;
            let process=crate::snapshot::ProfileProcess::from_key(row.text(2)?).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"invalid profile process"))?;
            let edge_start=match row.integer(3)? {0=>false,1=>true,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid edgeStart"))};
            MeasureRecipe::ThroughProfile {process,edge_start,kerf:text(row,4,c)?,nozzle_diameter:text(row,5,c)?,standoff:text(row,6,c)?,max_standoff:text(row,7,c)?,max_thickness:text(row,8,c)?,max_length:text(row,9,c)?}
        }
        "annularDrill" => {
            let row = rows.one(55, parent, c)?;
            let required_material = match row.text(5)? { "concrete" => crate::snapshot::StockMaterial::Concrete, "mildSteel" => crate::snapshot::StockMaterial::MildSteel, _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid annular material")) };
            MeasureRecipe::AnnularDrill { diameter:text(row,2,c)?,wall_thickness:text(row,3,c)?,stroke_depth:text(row,4,c)?,required_material }
        }
        "bandSawCurve" => {
            let row = rows.one(53, parent, c)?;
            MeasureRecipe::BandSawCurve { kerf:text(row,2,c)?, blade_width:text(row,3,c)?, minimum_radius:text(row,4,c)?, throat_depth:text(row,5,c)?, max_cut_height:text(row,6,c)? }
        }
        "airBend" => {
            let row = rows.one(51, parent, c)?;
            MeasureRecipe::AirBend { die_opening: text(row, 2, c)?, bend_length: text(row, 3, c)?, max_stroke: text(row, 4, c)?, bend_radius: text(row, 5, c)?, bend_angle: text(row, 6, c)?, max_thickness: text(row, 7, c)?, table_length: text(row, 8, c)? }
        }
        "shearSheet" => {
            let row = rows.one(49, parent, c)?;
            MeasureRecipe::ShearSheet { gap: text(row, 2, c)?, length: text(row, 3, c)?, max_thickness: text(row, 4, c)?, rake: text(row, 5, c)? }
        }
        "vibrateConcrete" => {
            let row = rows.one(47, parent, c)?;
            MeasureRecipe::VibrateConcrete { needle_radius: text(row, 2, c)?, needle_length: text(row, 3, c)?, immersion_depth: text(row, 4, c)?, action_radius: text(row, 5, c)?, duration: text(row, 6, c)? }
        }
        "toolChange" => {
            let row = rows.one(44, parent, c)?;
            MeasureRecipe::ToolChange { tool_index: text(row, 2, c)?, probe_radius: text(row, 3, c)?, flange_offset: text(row, 4, c)?, change_time: text(row, 5, c)?, reach: text(row, 6, c)? }
        }
        _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown recipe")),
    })
}

#[path="📐️measures/🦀️.rs"]
pub mod measures;
