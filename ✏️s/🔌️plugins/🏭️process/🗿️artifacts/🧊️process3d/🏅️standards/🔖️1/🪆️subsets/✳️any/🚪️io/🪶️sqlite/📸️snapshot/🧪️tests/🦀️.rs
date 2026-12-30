//! 🏭️ Genuine Process3d parent capability and complete persisted-state baselines.
#![recursion_limit = "256"]
extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as framework_schema;
extern crate semio_os_kernel as store;
use semio_framework_test_original_snapshot_owners as original_owners;
use ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot as _;
use semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::sqlite::snapshot::Process3dSnapshot;
use semio_s_artifact_process_process3d_model::snapshot::*;
use protocol::{Identified, Patchable};
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_brep::{schema::snapshot::BrepCurve, schema::snapshot::BrepEdge, schema::snapshot::BrepFace, schema::snapshot::BrepLoop, schema::snapshot::BrepLoopEdge, schema::snapshot::BrepShell, schema::snapshot::BrepShellFace, schema::snapshot::BrepSolid, schema::snapshot::BrepSolidShell, schema::snapshot::BrepSurface, schema::snapshot::BrepVertex, schema::snapshot::STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_flow::{schema::snapshot::FlowEdge, schema::snapshot::FlowNode, schema::snapshot::FlowParam, schema::snapshot::PortRef, schema::snapshot::STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};
use framework_schema::ArtifactSchema;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};
fn laws() -> serde_json::Value {
    serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json").leak()).unwrap()
}
fn words() -> Vec<u64> {
    laws()["binary64Bits"].as_array().unwrap().iter().map(|v| u64::from_str_radix(v.as_str().unwrap(), 16).unwrap()).collect()
}
fn pose(v: f64) -> Pose {
    Pose { position: [v; 3], axis: [v; 3], angle: v }
}
fn child<S>(n: usize) -> store::os_store::artifact_child::ArtifactChild<S> {
    let l = laws();
    let v = &l["childAddresses"][n];
    store::os_store::artifact_child::ArtifactChild::new(
        v["childId"].as_str().unwrap().into(),
        semio_framework_artifact_reference::ArtifactRef {
            artifact_id: v["artifactId"].as_str().unwrap().into(),
            dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: v["artifactKind"].as_str().unwrap().into(), standard: v["standard"].as_str().unwrap().into(), subset: v["subset"].as_str().unwrap().into() },
        },
    )
}
fn full(word: u64) -> Process3dSnapshot {
    let f = f64::from_bits(word);
    let l = laws();
    let literal = l["literal"].as_str().unwrap();
    let recipes = vec![
        MeasureRecipe::DiscCut { diameter: literal.into(), kerf: String::new(), orientation: DiscOrientation::Bevel { angle: literal.into() } },
        MeasureRecipe::BladeCut { kerf: String::new(), length: literal.into(), depth: String::new() },
        MeasureRecipe::PocketCut { diameter: literal.into(), depth: String::new() },
        MeasureRecipe::CountersinkCut { bore: literal.into(), cutter: literal.into(), depth: literal.into(), angle: literal.into() },
        MeasureRecipe::SlotCut { width: literal.into(), length: String::new(), depth: String::new() },
        MeasureRecipe::SphereCut { radius: literal.into() },
        MeasureRecipe::BoreDrill { radius: String::new(), depth: literal.into() },
        MeasureRecipe::CylinderAttach { radius: literal.into(), length: String::new() },
        MeasureRecipe::BoxAttach { width: String::new(), depth: literal.into(), height: String::new() },
        MeasureRecipe::SphereAttach { radius: String::new() },
        MeasureRecipe::WetCure { duration: literal.into(), width: literal.into(), depth: literal.into() },
        MeasureRecipe::RoutedPass { diameter: literal.into(), depth: literal.into() },
    ];
    let text = |en: &str, de: &str| CatalogText { en: en.into(), de: de.into() };
    let rule = |id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, severity: RuleSeverity, message: CatalogText| CapabilityRule { id: id.into(), left, comparison, right, factor: f, margin: f, severity, message };
    let mut rules = Vec::new();
    for quantity in [StockQuantity::Width, StockQuantity::Depth, StockQuantity::Height, StockQuantity::MaxDimension, StockQuantity::MinDimension] {
        rules.push(rule(literal, RuleOperand::Stock { quantity }, Comparison::AtLeast, RuleOperand::Parameter { id: literal.into() }, RuleSeverity::Error, text(literal, "")));
    }
    rules.push(rule("", RuleOperand::Placement { quantity: PlacementQuantity::EdgeDistance }, Comparison::AtMost, RuleOperand::Constant { value: f }, RuleSeverity::Warning, text("", literal)));
    rules.push(rule(literal, RuleOperand::Constant { value: f }, Comparison::AtLeast, RuleOperand::Parameter { id: String::new() }, RuleSeverity::Error, text(literal, literal)));
    let units = [ParameterUnit::Length, ParameterUnit::Angle, ParameterUnit::Count, ParameterUnit::Ratio, ParameterUnit::Duration];
    let capabilities = recipes
        .into_iter()
        .enumerate()
        .map(|(index, recipe)| semio_s_artifact_process_process3d_model::snapshot::Capability {
            id: String::new(),
            label: text(literal, ""),
            description: text("", literal),
            icon_id: String::new(),
            recipe,
            parameters: vec![CapabilityParameter { id: literal.into(), label: text("", literal), value: f, unit: units[index % units.len()], min: f, max: f, step: f }],
            rules: rules.clone(),
            duration: CapabilityDuration { setup_seconds: f, seconds_per_cubic_meter: f },
        })
        .collect();
    let solids = vec![
        WorkingSolid::Box { width: f, depth: f, height: f },
        WorkingSolid::Cylinder { radius: f, height: f },
        WorkingSolid::Frustum { bottom_radius: f, top_radius: f, height: f },
        WorkingSolid::Sphere { radius: f },
        WorkingSolid::ImportedMesh { mesh_url: literal.into() },
        WorkingSolid::ImportedSolid { brep_pack: literal.into() },
        WorkingSolid::Reference { reference_id: literal.into() },
    ];
    let mut steps = Vec::new();
    for solid in solids {
        steps.push(ProcessStep { id: String::new(), label: literal.into(), input: String::new(), enabled: false, origin: Some(StepOrigin { machine_id: String::new(), capability_id: literal.into() }), measure: ProcessMeasure::Cut { tool: solid.clone(), pose: pose(f) } });
        steps.push(ProcessStep { id: String::new(), label: literal.into(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::Attach { component: solid, pose: pose(f) } });
    }
    steps.push(ProcessStep { id: literal.into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: f, depth: f, pose: pose(f) } });
    steps.push(ProcessStep { id: "wet-cure".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::WetCure { duration_seconds: f, blanket_width: f, blanket_depth: f, pose: pose(f) } });
    steps.push(ProcessStep { id: "routed-pass".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::RoutedPass { diameter: f, depth: f, path: [[f, f], [f, f]], pose: pose(f) } });
    let mut input: String = l["rootStock"]["id"].as_str().unwrap().into();
    for (index, step) in steps.iter_mut().enumerate() {
        if step.id.is_empty() {
            step.id = format!("step-{index}");
        }
        step.input = std::mem::replace(&mut input, piece_id(&step.id, 0));
    }
    Process3dSnapshot {
        workshop: Workshop {
            machines: vec![
                WorkshopMachine { id: String::new(), label: text(literal, ""), description: text("", literal), icon_id: String::new(), catalog_id: Some(String::new()), capabilities },
                WorkshopMachine { id: String::new(), label: text("", ""), description: text(literal, literal), icon_id: literal.into(), catalog_id: None, capabilities: Vec::new() },
            ],
        },
        stock_id: l["rootStock"]["id"].as_str().unwrap().into(),
        stock_label: l["rootStock"]["label"].as_str().unwrap().into(),
        stock_pose: pose(f),
        stock_payload: Stock { material: Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete), id: l["payloadStock"]["id"].as_str().unwrap().into(), label: l["payloadStock"]["label"].as_str().unwrap().into(), solid: WorkingSolid::Box { width: f, depth: f, height: f }, pose: pose(f) },
        stock_solid: child(0),
        steps: child(1),
        step_payloads: steps,
        tool_solids: vec![child(0), child(0)],
    }
}
fn assert_pose(v: &Pose, w: u64) {
    for f in v.position.into_iter().chain(v.axis).chain([v.angle]) {
        assert_eq!(f.to_bits(), w);
    }
}
fn assert_solid(v: &WorkingSolid, w: u64) {
    match v {
        WorkingSolid::Box { width, depth, height } => {
            for f in [width, depth, height] {
                assert_eq!(f.to_bits(), w)
            }
        }
        WorkingSolid::Cylinder { radius, height } => {
            for f in [radius, height] {
                assert_eq!(f.to_bits(), w)
            }
        }
        WorkingSolid::Frustum { bottom_radius, top_radius, height } => { for f in [bottom_radius, top_radius, height] { assert_eq!(f.to_bits(), w) } }
        WorkingSolid::Sphere { radius } => assert_eq!(radius.to_bits(), w),
        _ => {}
    }
}
fn assert_full(actual: &Process3dSnapshot, expected: &Process3dSnapshot, w: u64) {
    assert_eq!(actual.stock_id, expected.stock_id);
    assert_eq!(actual.stock_label, expected.stock_label);
    assert_eq!(actual.stock_payload.id, expected.stock_payload.id);
    assert_eq!(actual.stock_payload.label, expected.stock_payload.label);
    assert_eq!(actual.stock_payload.material, expected.stock_payload.material);
    assert_ne!(actual.stock_id, actual.stock_payload.id);
    assert_pose(&actual.stock_pose, w);
    assert_pose(&actual.stock_payload.pose, w);
    assert_solid(&actual.stock_payload.solid, w);
    assert_eq!(actual.stock_solid, expected.stock_solid);
    assert_eq!(actual.steps, expected.steps);
    assert_eq!(actual.tool_solids, expected.tool_solids);
    assert_eq!(actual.print_dsl(), expected.print_dsl());
    for machine in &actual.workshop.machines {
        for c in &machine.capabilities {
            assert_eq!(c.duration.setup_seconds.to_bits(), w);
            assert_eq!(c.duration.seconds_per_cubic_meter.to_bits(), w);
            for p in &c.parameters {
                for value in [p.value, p.min, p.max, p.step] {
                    assert_eq!(value.to_bits(), w);
                }
            }
            for r in &c.rules {
                assert_eq!(r.factor.to_bits(), w);
                assert_eq!(r.margin.to_bits(), w);
                for operand in [&r.left, &r.right] {
                    if let RuleOperand::Constant { value } = operand {
                        assert_eq!(value.to_bits(), w);
                    }
                }
            }
        }
    }
    for step in &actual.step_payloads {
        if let Some(pose)=step.measure.pose(){assert_pose(pose,w);}
        match &step.measure {
            ProcessMeasure::Cut { tool, .. } => assert_solid(tool, w),
            ProcessMeasure::Attach { component, .. } => assert_solid(component, w),
            ProcessMeasure::Drill { radius, depth, .. } => {
                assert_eq!(radius.to_bits(), w);
                assert_eq!(depth.to_bits(), w);
            }
            ProcessMeasure::RoutedPass { diameter, depth, path, .. } => {
                for value in [diameter, depth, &path[0][0], &path[0][1], &path[1][0], &path[1][1]] { assert_eq!(value.to_bits(), w); }
            }
            ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => {
                for value in [duration_seconds, blanket_width, blanket_depth] { assert_eq!(value.to_bits(), w); }
            }
            ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => {
                for value in [bore_radius, top_radius, depth] { assert_eq!(value.to_bits(), w); }
            }
            ProcessMeasure::SpotWeld {electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach,..} => {for value in [electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::BlindRivet {shank_radius,body_length,min_grip,max_grip,min_radial_clearance,max_radial_clearance,head_radius,head_height,upset_radius,upset_height,nose_radius,nose_length,mandrel_radius,..} => {for value in [shank_radius,body_length,min_grip,max_grip,min_radial_clearance,max_radial_clearance,head_radius,head_height,upset_radius,upset_height,nose_radius,nose_length,mandrel_radius] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::TwistDrill {radius,point_angle,fluted_depth,stroke,bore_depth,remaining_web,clearance,..} => {for value in [radius,point_angle,fluted_depth,stroke,bore_depth,remaining_web,clearance] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::MoveMember {offset} => {for value in offset {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::DadoCut {radius,width,exposure,remaining_web,travel,feed,fence} => {for value in [radius,width,exposure,remaining_web,travel,&feed[0],&feed[1],fence] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,pivot_size,slot_x,station} => {for value in [blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,&pivot_size[0],&pivot_size[1],&pivot_size[2],&slot_x[0],&slot_x[1],station] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::ThicknesserPass {radius,width,depth,travel,remaining_web,maximum_depth,axis_x,bed_half_width,base_support,roller_offsets,roller_radius,roller_width,roller_travel,hood_clearance,hood_height,hood_width,hood_length,feed} => {for value in [radius,width,depth,travel,remaining_web,maximum_depth,axis_x,bed_half_width,base_support,&roller_offsets[0],&roller_offsets[1],roller_radius,roller_width,roller_travel,hood_clearance,hood_height,hood_width,hood_length,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::OrbitalSand {pad_radius,orbit_radius,abrasion_depth,min_remaining,row_pitch,head_radius,head_height,grit,grain_angle,orbit_hz,feed_speed,hold,coverage} => {for value in [pad_radius,orbit_radius,abrasion_depth,min_remaining,row_pitch,head_radius,head_height,grit,grain_angle,orbit_hz,feed_speed,&hold.centers[0][0],&hold.centers[0][1],&hold.centers[1][0],&hold.centers[1][1],&hold.cup_radius,&hold.pressure_delta,&hold.friction,&hold.lateral_load,&hold.upward_load,&hold.safety_factor,&coverage[0][0],&coverage[0][1],&coverage[1][0],&coverage[1][1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,drive_housing,station} => {for value in [wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,&drive_housing[0],&drive_housing[1],&drive_housing[2],station] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::PocketJigDrill {angle,pocket_radius,pilot_radius,shoulder_depth,stop_depth,web,guide_inside,guide_outside,guide_near,guide_length,collar_radius,collar_length,pad_spacing,pad_half_width,pad_half_length,pad_offset,pad_height,minimum_stock,entry} => {for value in [angle,pocket_radius,pilot_radius,shoulder_depth,stop_depth,web,guide_inside,guide_outside,guide_near,guide_length,collar_radius,collar_length,pad_spacing,pad_half_width,pad_half_length,pad_offset,pad_height,minimum_stock,&entry[0],&entry[1],&entry[2]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::DiamondPowerCrosscut {radius,kerf,exposure,max_depth,max_travel,min_side,guard_half_width,guard_thickness,guard_start_z,support_clearance,min_support,head_size,head_offset,handle_size,handle_offset,station,feed,supports} => {for value in [radius,kerf,exposure,max_depth,max_travel,min_side,guard_half_width,guard_thickness,guard_start_z,support_clearance,min_support,&head_size[0],&head_size[1],&head_size[2],&head_offset[0],&head_offset[1],&head_offset[2],&handle_size[0],&handle_size[1],&handle_size[2],&handle_offset[0],&handle_offset[1],&handle_offset[2],station,&feed[0],&feed[1],&supports[0][0][0],&supports[0][0][1],&supports[0][0][2],&supports[0][1][0],&supports[0][1][1],&supports[0][1][2],&supports[1][0][0],&supports[1][0][1],&supports[1][0][2],&supports[1][1][0],&supports[1][1][1],&supports[1][1][2]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::JointerPass {radius,width,depth,travel,remaining_web,maximum_depth,axis_x,bed_half_width,table_clearance,table_lengths,minimum_support,fence_x,fence_thickness,fence_height,guard_overhang,guard_height,guard_length,feed} => {for value in [radius,width,depth,travel,remaining_web,maximum_depth,axis_x,bed_half_width,table_clearance,&table_lengths[0],&table_lengths[1],minimum_support,fence_x,fence_thickness,fence_height,guard_overhang,guard_height,guard_length,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::WallSawPanel {blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height,front,station,feed,rail,anchors,left_support_min,left_support_max,right_support_min,right_support_max} => {for value in [blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height,front,station,&feed[0],&feed[1],&rail[0],&rail[1],&anchors[0],&anchors[1],&left_support_min[0],&left_support_min[1],&left_support_min[2],&left_support_max[0],&left_support_max[1],&left_support_max[2],&right_support_min[0],&right_support_min[1],&right_support_min[2],&right_support_max[0],&right_support_max[1],&right_support_max[2]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::AngleGrinderParting {wheel_radius,kerf,max_cut_depth,exposure,max_travel,min_clamp,min_offcut,approach_clearance,guard_thickness,guard_half_width,spindle_radius,spindle_reach,body_size,body_offset,handle_size,handle_offset,clamp_length,clamp_height,clamp_overhang,station,feed} => {for value in [wheel_radius,kerf,max_cut_depth,exposure,max_travel,min_clamp,min_offcut,approach_clearance,guard_thickness,guard_half_width,spindle_radius,spindle_reach,&body_size[0],&body_size[1],&body_size[2],&body_offset[0],&body_offset[1],&body_offset[2],&handle_size[0],&handle_size[1],&handle_size[2],&handle_offset[0],&handle_offset[1],&handle_offset[2],clamp_length,clamp_height,clamp_overhang,station,&feed[0],&feed[1]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::BiscuitJoinerSlot {radius,thickness,depth,travel,approach,edge_web,bottom_web,guard_width,guard_depth,guard_height,fence_width,fence_depth,fence_height,datum} => {for value in [radius,thickness,depth,travel,approach,edge_web,bottom_web,guard_width,guard_depth,guard_height,fence_width,fence_depth,fence_height,&datum[0],&datum[1],&datum[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::PillarCounterbore {diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge,station,table_min,table_max,clamp_min,clamp_max} => {for value in [diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge,&station[0],&station[1],&station[2],&table_min[0],&table_min[1],&table_min[2],&table_max[0],&table_max[1],&table_max[2],&clamp_min[0],&clamp_min[1],&clamp_min[2],&clamp_max[0],&clamp_max[1],&clamp_max[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::WallChaserTwinKerf {width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,motor_size,motor_offset,dust_size,dust_offset,datum} => {for value in [width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,&motor_size[0],&motor_size[1],&motor_size[2],&motor_offset[0],&motor_offset[1],&motor_offset[2],&dust_size[0],&dust_size[1],&dust_size[2],&dust_offset[0],&dust_offset[1],&dust_offset[2],&datum[0],&datum[1],&datum[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::HollowChiselMortise {width,length,depth,chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,stroke,approach,index_travel,min_web,min_edge,head_size,head_bottom_offset,datum,table_min,table_max,fence_min,fence_max,clamp_min,clamp_max} => {for value in [width,length,depth,chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,stroke,approach,index_travel,min_web,min_edge,&head_size[0],&head_size[1],&head_size[2],head_bottom_offset,&datum[0],&datum[1],&datum[2],&table_min[0],&table_min[1],&table_min[2],&table_max[0],&table_max[1],&table_max[2],&fence_min[0],&fence_min[1],&fence_min[2],&fence_max[0],&fence_max[1],&fence_max[2],&clamp_min[0],&clamp_min[1],&clamp_min[2],&clamp_max[0],&clamp_max[1],&clamp_max[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::CuringCompoundSpray {width,length,film,delay,standoff,fan,flow,speed,efficiency,nozzle_radius,chassis_size,traverse,datum,..} => {for value in [width,length,film,delay,standoff,fan,flow,speed,efficiency,nozzle_radius,&chassis_size[0],&chassis_size[1],&chassis_size[2],traverse,&datum[0],&datum[1],&datum[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::FloorSawCrosscut {radius,kerf,max_depth,exposure,exit_clearance,feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,wheelbase,motor_size,motor_offset,datum,support_left_min,support_left_max,support_right_min,support_right_max} => {for value in [radius,kerf,max_depth,exposure,exit_clearance,feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,wheelbase,&motor_size[0],&motor_size[1],&motor_size[2],&motor_offset[0],&motor_offset[1],&motor_offset[2],&datum[0],&datum[1],&datum[2],&support_left_min[0],&support_left_min[1],&support_left_max[0],&support_left_max[1],&support_right_min[0],&support_right_min[1],&support_right_max[0],&support_right_max[1]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::ScrewGunDrive {shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,bit_radius,bit_engagement,bit_length,nose_radius,nose_length,approach,body_size,body_offset,handle_size,handle_offset,min_web,min_edge,datum,table_min,table_max,clamp_min,clamp_max} => {for value in [shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,bit_radius,bit_engagement,bit_length,nose_radius,nose_length,approach,&body_size[0],&body_size[1],&body_size[2],&body_offset[0],&body_offset[1],&body_offset[2],&handle_size[0],&handle_size[1],&handle_size[2],&handle_offset[0],&handle_offset[1],&handle_offset[2],min_web,min_edge,&datum[0],&datum[1],&datum[2],&table_min[0],&table_min[1],&table_min[2],&table_max[0],&table_max[1],&table_max[2],&clamp_min[0],&clamp_min[1],&clamp_min[2],&clamp_max[0],&clamp_max[1],&clamp_max[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::CncRouterSlotRoute {width,length,depth,bed_width,bed_depth,flute_length,stroke,approach,feed_travel,minimum_web,minimum_edge,spindle_radius,spindle_height,spindle_bottom_offset,head_size,head_offset,cup_radius,datum,bed_min,bed_max,cup_one,cup_two,cup_three,..} => {for value in [width,length,depth,bed_width,bed_depth,flute_length,stroke,approach,feed_travel,minimum_web,minimum_edge,spindle_radius,spindle_height,spindle_bottom_offset,&head_size[0],&head_size[1],&head_size[2],&head_offset[0],&head_offset[1],&head_offset[2],cup_radius,&datum[0],&datum[1],&datum[2],&bed_min[0],&bed_min[1],&bed_min[2],&bed_max[0],&bed_max[1],&bed_max[2],&cup_one[0],&cup_one[1],&cup_two[0],&cup_two[1],&cup_three[0],&cup_three[1]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::NailGunContact {radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset,datum,table_min,table_max,clamp_min,clamp_max,..} => {for value in [radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,&body_size[0],&body_size[1],&body_size[2],&body_offset[0],&body_offset[1],&body_offset[2],&handle_size[0],&handle_size[1],&handle_size[2],&handle_offset[0],&handle_offset[1],&handle_offset[2],&magazine_size[0],&magazine_size[1],&magazine_size[2],&magazine_offset[0],&magazine_offset[1],&magazine_offset[2],&datum[0],&datum[1],&datum[2],&table_min[0],&table_min[1],&table_min[2],&table_max[0],&table_max[1],&table_max[2],&clamp_min[0],&clamp_min[1],&clamp_min[2],&clamp_max[0],&clamp_max[1],&clamp_max[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::RotaryHammerAnchorBore {radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset,datum,table_min,table_max,clamp_min,clamp_max,..} => {for value in [radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,&body_size[0],&body_size[1],&body_size[2],&body_offset[0],&body_offset[1],&body_offset[2],&datum[0],&datum[1],&datum[2],&table_min[0],&table_min[1],&table_min[2],&table_max[0],&table_max[1],&table_max[2],&clamp_min[0],&clamp_min[1],&clamp_min[2],&clamp_max[0],&clamp_max[1],&clamp_max[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::ForstnerBore {radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web,entry} => {for value in [radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web,&entry[0],&entry[1],&entry[2]]{assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::PalletizeLayer {workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance,payload_mass,lift_z,station,workcell_origin,..} => {for value in [workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance,payload_mass,lift_z,&station[0],&station[1],&workcell_origin[0],&workcell_origin[1],&workcell_origin[2]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::SlidingMiter {radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,clamp_size,station,fence,angle,feed} => {for value in [radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,&clamp_size[0],&clamp_size[1],&clamp_size[2],station,fence,angle,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::CircularCrosscut {radius,kerf,exposure,tilt,travel,min_side,shoe_length,shoe_width,shoe_thickness,slot_length,slot_width,guard_thickness,guard_start_z,guard_half_width,min_shoe_bearing,motor_size,motor_offset,station,feed} => {for value in [radius,kerf,exposure,tilt,travel,min_side,shoe_length,shoe_width,shoe_thickness,slot_length,slot_width,guard_thickness,guard_start_z,guard_half_width,min_shoe_bearing,&motor_size[0],&motor_size[1],&motor_size[2],&motor_offset[0],&motor_offset[1],&motor_offset[2],station,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::TableRip {radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width,station,fence,feed} => {for value in [radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width,station,fence,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::ChainBarCrosscut {kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,station,feed,..} => {for value in [kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,&housing[0],&housing[1],&housing[2],&handle[0],&handle[1],&handle[2],station,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::HorizontalBandCrosscut {kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,station} => { for value in [kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,station] { assert_eq!(value.to_bits(),w); } },
            ProcessMeasure::PlungeGroove {radius,kerf,depth,min_web,travel,start,end} => {for value in [radius,kerf,depth,min_web,travel,&start[0],&start[1],&start[2],&end[0],&end[1],&end[2]] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::PlaceMember {width,depth,height,..} => {for value in [width,depth,height] {assert_eq!(value.to_bits(),w);}}
            ProcessMeasure::ThroughProfile { kerf,nozzle_diameter,standoff,max_standoff,max_thickness,max_length,path,.. } => { for value in [kerf,nozzle_diameter,standoff,max_standoff,max_thickness,max_length].into_iter().chain(path.iter().flatten()) { assert_eq!(value.to_bits(),w); } }
            ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => { for value in [outer_radius,wall_thickness,stroke_depth] { assert_eq!(value.to_bits(),w); } }
            ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, path, .. } => { for value in [kerf,blade_width,minimum_radius,throat_depth,max_cut_height].into_iter().chain(path.iter().flatten()) { assert_eq!(value.to_bits(), w); } }
            ProcessMeasure::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length, .. } => {
                for value in [die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length] { assert_eq!(value.to_bits(), w); }
            }
            ProcessMeasure::ShearSheet { gap, length, max_thickness, rake, .. } => {
                for value in [gap, length, max_thickness, rake] { assert_eq!(value.to_bits(), w); }
            }
            ProcessMeasure::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration_seconds, .. } => {
                for value in [needle_radius, needle_length, immersion_depth, action_radius, duration_seconds] { assert_eq!(value.to_bits(), w); }
            }
            ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, reach, .. } => {
                for value in [tool_index, probe_radius, flange_offset, change_seconds, reach] { assert_eq!(value.to_bits(), w); }
            }
        }
    }
}
#[test]
fn sqlite_snapshot_process3d_actual_parent_bare_capability_is_present() {
    assert!(<Process3dSnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().is_some());
}
#[test]
fn sqlite_snapshot_process3d_complete_parent_native_formats_preserve_all_fields_and_words() {
    for word in words() {
        let expected = full(word);
        let actual = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&actual, &expected, word);
        let actual = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&actual, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_countersink_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word);
        let f = f64::from_bits(word);
        expected.step_payloads.push(ProcessStep { id: "countersink".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::Countersink { bore_radius: f, top_radius: f, depth: f, pose: pose(f) } });
        let text = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&text, &expected, word);
        let binary = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&binary, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_vibration_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word);
        let f = f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::VibrateConcrete { needle_radius: "needle".into(), needle_length: "length".into(), immersion_depth: "depth".into(), action_radius: "radius".into(), duration: "duration".into() };
        expected.stock_payload.material = Some(StockMaterial::FreshConcrete);
        expected.step_payloads.push(ProcessStep { id: "vibrate".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::VibrateConcrete { needle_radius: f, needle_length: f, immersion_depth: f, action_radius: f, duration_seconds: f, pose: pose(f) } });
        let text = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&text, &expected, word);
        let binary = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&binary, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_shear_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word);
        let f = f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::ShearSheet { gap: "gap".into(), length: "length".into(), max_thickness: "rating".into(), rake: "rake".into() };
        expected.stock_payload.material = Some(StockMaterial::MildSteel);
        expected.step_payloads.push(ProcessStep { id: "shear".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::ShearSheet { gap: f, length: f, max_thickness: f, rake: f, pose: pose(f) } });
        let text = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&text, &expected, word);
        let binary = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&binary, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_air_bend_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word);
        let f = f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::AirBend { die_opening: "die".into(), bend_length: "length".into(), max_stroke: "stroke".into(), bend_radius: "radius".into(), bend_angle: "angle".into(), max_thickness: "rating".into(), table_length: "table".into() };
        expected.stock_payload.material = Some(StockMaterial::MildSteel);
        expected.step_payloads.push(ProcessStep { id: "bend".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::AirBend { die_opening: f, bend_length: f, max_stroke: f, bend_radius: f, bend_angle: f, max_thickness: f, table_length: f, pose: pose(f) } });
        let text = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&text, &expected, word);
        let binary = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&binary, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_band_saw_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word); let f = f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::BandSawCurve { kerf:"kerf".into(), blade_width:"width".into(), minimum_radius:"radius".into(), throat_depth:"throat".into(), max_cut_height:"height".into() };
        expected.stock_payload.material = Some(StockMaterial::Timber);
        expected.step_payloads.push(ProcessStep { id:"band".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::BandSawCurve { kerf:f,blade_width:f,minimum_radius:f,throat_depth:f,max_cut_height:f,path:[[f;2];3],pose:pose(f) } });
        let text=Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();assert_full(&text,&expected,word);
        let binary=Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();assert_full(&binary,&expected,word);
    }
}
#[test]
fn sqlite_snapshot_process3d_annular_drill_native_formats_round_trip() {
    for word in words() { for material in [StockMaterial::Concrete,StockMaterial::MildSteel] {
        let mut expected=full(word);let f=f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::AnnularDrill {diameter:"diameter".into(),wall_thickness:"wall".into(),stroke_depth:"stroke".into(),required_material:material};
        expected.step_payloads.push(ProcessStep {id:"annular".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::AnnularDrill {outer_radius:f,wall_thickness:f,stroke_depth:f,required_material:material,pose:pose(f)}});
        let text=Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();assert_full(&text,&expected,word);
        let binary=Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();assert_full(&binary,&expected,word);
    }}
}
#[test]
fn sqlite_snapshot_process3d_tool_change_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word);
        let f = f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::ToolChange { tool_index: "index".into(), probe_radius: "radius".into(), flange_offset: "offset".into(), change_time: "time".into(), reach: "reach".into() };
        expected.step_payloads.push(ProcessStep { id: "tool-change".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::ToolChange { tool_index: f, probe_radius: f, flange_offset: f, change_seconds: f, reach: f, pose: pose(f) } });
        let text = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&text, &expected, word);
        let binary = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&binary, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_parent_child_addresses_are_independent_literals() {
    let expected = full(0);
    assert_ne!(expected.stock_solid.child_id, expected.stock_solid.target.artifact_id);
    assert_ne!(expected.steps.child_id, expected.steps.target.artifact_id);
    for actual in [Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap(), Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap()] {
        assert_full(&actual, &expected, 0);
    }
}
#[test]
fn sqlite_snapshot_process3d_genuine_controlled_metadata_and_typed_construction_cover_every_variant() {
    for word in words() {
        let expected = full(word);
        let mut accepted = |_| true;
        let mut encode = semio_framework_value::NativeEncodeControl::new(16 << 20, &mut accepted);
        let producer = Process3dSnapshot::__dsl_spec_producer();
        (producer.encoding)(&mut encode).unwrap();
        let record = expected.__dsl_to_record_controlled(&mut encode).unwrap();
        let mut accepted = |_| true;
        let mut decode = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(16 << 20, &mut accepted);
        (producer.decoding)(&mut decode).unwrap();
        let actual = Process3dSnapshot::__dsl_from_record_controlled(&record, &mut decode).unwrap();
        assert_full(&actual, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_actual_erased_parent_both_encodings_have_queryable_domain_fields() {
    use store::sqlite_snapshot::*;
    let codec = store::bare_artifact_codec::<Process3dSnapshot, semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
    let capability = codec.snapshot_sqlite.expect("Process3d parent owned relational capability");
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.process.process3d".into(), standard: "1".into(), subset: "*".into() };
    for word in words() {
        let expected = full(word);
        for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
            let input = match encoding {
                SnapshotEncoding::Binary => store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),
                SnapshotEncoding::Text => store::io_schema::IoPayload::Text(expected.print_dsl()),
            };
            let mut exported = None;
            assert!(original_owners::with_decoding(|native_owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA, &dialect, &input, &mut exported, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.is_ok(), "native export turn");
            let database = exported.expect("export output").unwrap().value;
            let corpus = laws();
            let expected_tables = corpus["tableWidths"].as_object().expect("independent table census");
            assert_eq!(database.tables.len(), expected_tables.len());
            let actual_names: std::collections::BTreeSet<_> = database.tables.iter().map(|table| table.name.as_str()).collect();
            let expected_names: std::collections::BTreeSet<_> = expected_tables.keys().map(String::as_str).collect();
            assert_eq!(actual_names, expected_names);
            assert_eq!(database.table("process3_document").unwrap().single_row().unwrap().text(1).unwrap(), expected.stock_id);
            assert_eq!(database.table("process3_stock_payload").unwrap().single_row().unwrap().text(2).unwrap(), expected.stock_payload.id);
            let mut imported = None;
            assert!(original_owners::with_encoding(|native_owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA, &dialect, &mut Some(database), encoding, &mut imported, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.is_ok(), "native import turn");
            let output = imported.expect("import output").unwrap().value;
            let actual = match output {
                store::io_schema::IoPayload::Text(v) => Process3dSnapshot::parse_dsl(&v).unwrap(),
                store::io_schema::IoPayload::Binary(v) => Process3dSnapshot::decode_pack(&v).unwrap(),
            };
            assert_full(&actual, &expected, word);
        }
    }
}
#[test]
fn sqlite_snapshot_process3d_independent_sqlite_knows_every_handwritten_table_and_scalar_width() {
    let script = r#"import{Database}from'bun:sqlite';const d=new Database(':memory:',{safeIntegers:true});d.exec(process.argv[1]);const l=JSON.parse(process.argv[2]);const tables=d.query('SELECT name FROM sqlite_schema WHERE type=\'table\'').all();if(tables.length!==Object.keys(l.tableWidths).length)throw Error('count');for(const{name}of tables)if(d.query('PRAGMA table_info('+name+')').all().length!==l.tableWidths[name])throw Error(name);d.exec("INSERT INTO process3_document VALUES(1,'root','root');INSERT INTO process3_stock_payload VALUES(1,1,'payload','payload',NULL)");for(const hex of l.binary64Bits){const word=BigInt('0x'+hex),bits=BigInt.asIntN(64,word),data=new DataView(new ArrayBuffer(8));data.setBigUint64(0,word);const v=data.getFloat64(0),kind=Number.isNaN(v)?'nan':v===Infinity?'positiveInfinity':v===-Infinity?'negativeInfinity':'finite';const cells=[1n,1n,...Array(7).fill(Number.isNaN(v)?null:v),...Array.from({length:7},()=>[bits,kind]).flat()];d.query('INSERT OR REPLACE INTO process3_stock_pose VALUES('+Array(23).fill('?').join(',')+')').run(...cells);const row=d.query('SELECT position_x_ieee754_bits,position_x_numeric_class FROM process3_stock_pose').get();if(BigInt.asUintN(64,row.position_x_ieee754_bits).toString(16).padStart(16,'0')!==hex||row.position_x_numeric_class!==kind)throw Error('word')}if(d.query('PRAGMA foreign_key_check').all().length)throw Error('fk');d.close();"#;
    let output = std::process::Command::new("bun").args(["-e", script, std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql")).expect("../../../🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql").leak(), &laws().to_string()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

use semio_plugin::{plugin_app_close_prelude::*, EditorApp, PluginApp, VcsArtifactApp};
use semio_plugin_reactor_app::__semio_dispatch_PluginApp;
semio_framework_dispatch_macros::dyn_enum_close! {
 /// 📝️ The actual Process3d declared editor app.
 enum SqliteProcessApps:PluginApp{Editor(VcsArtifactApp<EditorApp<semio_s_artifact_process_process3d_editor::Process3dPlayApp>,semio_s_artifact_process_process3d_host::Process3dMembers>)}
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_process3d_actual_document_declaration_exposes_parent_capability() {
    semio_plugin::PluginBuilder::<semio_plugin::app::NeedsLabel, SqliteProcessApps>::new("process").label(semio_plugin::LocalizedLabel::native("Process owned SQLite", "Eigenes Prozess-SQLite")).version("0.0.1").package_id("semio:process").artifact(semio_s_artifact_process_process3d::declaration().unwrap()).try_build().unwrap();
    let codec = store::os_store::codec_registry::document_codec(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA).await.unwrap().unwrap();
    assert!(codec.snapshot_sqlite.is_some(), "Actual Process3d declared document has no parent SQLite capability");
}
#[test]
fn sqlite_snapshot_process3d_owned_native_large_fields_have_real_interior_controls() {
    let mut expected = full(0);
    expected.stock_label = "😀".repeat(32768);
    let mut reached = false;
    let mut callback = |event: semio_framework_value::native_encoding::NativeEncodeProgress| {
        if event.total >= 65536 && event.completed >= 65536 && event.completed < event.total {
            reached = true;
            false
        } else {
            true
        }
    };
    let mut encode = semio_framework_value::NativeEncodeControl::new(16 << 20, &mut callback);
    assert!(expected.__dsl_to_record_controlled(&mut encode).is_err());
    drop(encode);
    assert!(reached);
    let record = expected.__dsl_to_record();
    let mut reached = false;
    let mut callback = |event: semio_framework_value_native_owned::native_decoding::NativeDecodeProgress| {
        if event.total >= 65536 && event.completed >= 65536 && event.completed < event.total {
            reached = true;
            false
        } else {
            true
        }
    };
    let mut decode = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(16 << 20, &mut callback);
    assert!(Process3dSnapshot::__dsl_from_record_controlled(&record, &mut decode).is_err());
    drop(decode);
    assert!(reached);
}

#[path = "🚦️public/🦀️.rs"]
mod public_cohort;

#[path="🧮️census/🦀️.rs"]
mod native_semantic_census;

#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_process3d_actual_public_file_preserves_complete_parent_owner() {
    semio_plugin::PluginBuilder::<semio_plugin::app::NeedsLabel, SqliteProcessApps>::new("process").label(semio_plugin::LocalizedLabel::native("Process owned SQLite", "Eigenes Prozess-SQLite")).version("0.0.1").package_id("semio:process").artifact(semio_s_artifact_process_process3d::declaration().unwrap()).try_build().unwrap();
    let corpus = laws();
    let declared = &corpus["dialect"];
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: declared["artifactKind"].as_str().unwrap().into(), standard: declared["standard"].as_str().unwrap().into(), subset: declared["subset"].as_str().unwrap().into() };
    for word in words() {
        let expected = public_cohort::Owned::new(full(word));
        for encoding in [store::sqlite_snapshot::SnapshotEncoding::Binary, store::sqlite_snapshot::SnapshotEncoding::Text] {
            let limits = store::sqlite_snapshot::SqliteDatabaseLimits::default();
            let file = async{let original_file_dialect=&dialect;let original_file_input=&*expected;let original_file_encoding=encoding;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_| true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|store::io::io_mechanism::io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;
            assert!(file.starts_with(b"SQLite format 3\0"));
            let actual = public_cohort::Owned::new(async{let original_file_dialect=&dialect;let original_file_input=&file;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_| true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|store::io::io_mechanism::io_import_sqlite_snapshot::<Process3dSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value);
            public_cohort::inspect(&file, word, encoding);
            assert_full(&actual, &expected, word);
            assert_eq!(actual.encode_pack(), expected.encode_pack());
            assert_eq!(actual.print_dsl(), expected.print_dsl());
            let edited = public_cohort::edit(&file);
            let actual = public_cohort::Owned::new(async{let original_file_dialect=&dialect;let original_file_input=&edited;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_| true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|store::io::io_mechanism::io_import_sqlite_snapshot::<Process3dSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value);
            let mut literal = public_cohort::Owned::new(full(word));
            let public: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🚦️public/🔣️.json")).expect("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🚦️public/🔣️.json").leak()).unwrap();
            assert_eq!(public["retirement"], "explicit");
            literal.stock_payload.label = public["independentEdit"]["value"].as_str().unwrap().into();
            assert_full(&actual, &literal, word);
            assert_eq!(actual.encode_pack(), literal.encode_pack());
            assert_eq!(actual.print_dsl(), literal.print_dsl());
        }
    }
}
#[test]
fn sqlite_snapshot_process3d_annular_drill_sqlite_both_native_encodings() {
    use store::sqlite_snapshot::*;
    let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
    let capability=codec.snapshot_sqlite.unwrap();
    let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
    for word in words() { for material in [StockMaterial::Concrete,StockMaterial::MildSteel] {
        let mut expected=full(word);let f=f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::AnnularDrill {diameter:"diameter".into(),wall_thickness:"wall".into(),stroke_depth:"stroke".into(),required_material:material};
        expected.step_payloads.push(ProcessStep {id:"annular".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::AnnularDrill {outer_radius:f,wall_thickness:f,stroke_depth:f,required_material:material,pose:pose(f)}});
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};
            let mut exported=None;
            assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let database=exported.unwrap().unwrap().value;
            assert_eq!(database.table("process3_measure_annular_drill").unwrap().single_row().unwrap().text(5).unwrap(),material.key());
            let mut imported=None;
            assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};
            assert_full(&actual,&expected,word);
        }
    }}
}
#[test]
fn sqlite_snapshot_process3d_profile_sqlite_both_native_encodings() {
    use store::sqlite_snapshot::*;
    use ProfileProcess;
    let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
    let capability=codec.snapshot_sqlite.unwrap();
    let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
    for word in words() { for process in [ProfileProcess::Plasma,ProfileProcess::FiberLaser,ProfileProcess::OxyFuel,ProfileProcess::AbrasiveWaterjet] {
        let mut expected=full(word);let f=f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::ThroughProfile {process,edge_start:true,kerf:"kerf".into(),nozzle_diameter:"nozzle".into(),standoff:"standoff".into(),max_standoff:"maxStandoff".into(),max_thickness:"maxThickness".into(),max_length:"maxLength".into()};
        expected.step_payloads.push(ProcessStep {id:"profile".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::ThroughProfile {process,edge_start:true,kerf:f,nozzle_diameter:f,standoff:f,max_standoff:f,max_thickness:f,max_length:f,path:[[f;2];2],pose:pose(f)}});
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};
            let mut exported=None;
            assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let database=exported.unwrap().unwrap().value;
            assert_eq!(database.table("process3_measure_through_profile").unwrap().single_row().unwrap().text(2).unwrap(),process.key());
            let mut imported=None;
            assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};
            assert_full(&actual,&expected,word);
        }
    }}
}
#[test]
fn sqlite_snapshot_process3d_member_sqlite_both_native_encodings() {
    use store::sqlite_snapshot::*;
    use StockMaterial;
    let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
    let capability=codec.snapshot_sqlite.unwrap();
    let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
    for word in words() { for material in [StockMaterial::MildSteel] {
        let mut expected=full(word);expected.stock_payload.material=Some(StockMaterial::MildSteel);let f=f64::from_bits(word);
        expected.step_payloads.push(ProcessStep {id:"member".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::PlaceMember {width:f,depth:f,height:f,material,pose:pose(f)}});
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};
            let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_place_member").unwrap().single_row().unwrap().text(5).unwrap(),material.key());
            let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);
        }
    }}
}
#[test]
fn sqlite_snapshot_process3d_spot_weld_sqlite_both_native_encodings() {
    use store::sqlite_snapshot::*;
    let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
    let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
    for word in words() {let mut expected=full(word);let f=f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::SpotWeld {electrode_radius:"electrode".into(),nugget_radius:"nugget".into(),lower_penetration:"lower".into(),upper_penetration:"upper".into(),stroke:"stroke".into(),max_stack:"stack".into(),throat_reach:"throat".into()};
        expected.step_payloads.push(ProcessStep {id:"weld".into(),label:String::new(),input:"upper".into(),enabled:true,origin:None,measure:ProcessMeasure::SpotWeld {lower_input:"lower".into(),electrode_radius:f,nugget_radius:f,lower_penetration:f,upper_penetration:f,stroke:f,max_stack:f,throat_reach:f,pose:pose(f)}});
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};
            let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_spot_weld").unwrap().single_row().unwrap().text(2).unwrap(),"lower");
            let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);
        }
    }
}
#[test]
fn sqlite_snapshot_process3d_blind_rivet_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::BlindRivet {shank_radius:"shank_radius".into(),body_length:"body_length".into(),min_grip:"min_grip".into(),max_grip:"max_grip".into(),min_radial_clearance:"min_radial_clearance".into(),max_radial_clearance:"max_radial_clearance".into(),head_radius:"head_radius".into(),head_height:"head_height".into(),upset_radius:"upset_radius".into(),upset_height:"upset_height".into(),nose_radius:"nose_radius".into(),nose_length:"nose_length".into(),mandrel_radius:"mandrel_radius".into()};expected.step_payloads.push(ProcessStep {id:"rivet".into(),label:String::new(),input:"upper".into(),enabled:true,origin:None,measure:ProcessMeasure::BlindRivet {lower_input:"lower".into(),shank_radius:f,body_length:f,min_grip:f,max_grip:f,min_radial_clearance:f,max_radial_clearance:f,head_radius:f,head_height:f,upset_radius:f,upset_height:f,nose_radius:f,nose_length:f,mandrel_radius:f,pose:pose(f)}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_blind_rivet").unwrap().single_row().unwrap().text(2).unwrap(),"lower");let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_process3d_twist_drill_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::TwistDrill {radius:"radius".into(),point_angle:"point_angle".into(),fluted_depth:"fluted_depth".into(),stroke:"stroke".into(),bore_depth:"bore_depth".into(),remaining_web:"remaining_web".into(),clearance:"clearance".into(),through:true,required_material:StockMaterial::MildSteel};expected.step_payloads.push(ProcessStep {id:"drill".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::TwistDrill {radius:f,point_angle:f,fluted_depth:f,stroke:f,bore_depth:f,remaining_web:f,clearance:f,through:true,required_material:StockMaterial::MildSteel,pose:pose(f)}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_twist_drill").unwrap().single_row().unwrap().text(3).unwrap(),"mildSteel");let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_process3d_move_member_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.step_payloads.push(ProcessStep {id:"move".into(),label:String::new(),input:"upper".into(),enabled:true,origin:None,measure:ProcessMeasure::MoveMember {offset:[f;3]}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_move_member").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_process3d_dado_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::DadoCut {radius:"radius".into(),width:"width".into(),exposure:"exposure".into(),remaining_web:"web".into(),travel:"travel".into()};expected.step_payloads.push(ProcessStep {id:"dado".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::DadoCut {radius:f,width:f,exposure:f,remaining_web:f,travel:f,feed:[f;2],fence:f}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_dado_cut").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
/// 💎️ Preserves a selected-station wire setup under both native archive encodings.
#[test]
fn sqlite_snapshot_table_rip_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::TableRip {radius:"radius".into(),kerf:"kerf".into(),exposure:"exposure".into(),maximum_cut_height:"maximum_cut_height".into(),fence_capacity:"fence_capacity".into(),max_travel:"max_travel".into(),minimum_strip:"minimum_strip".into(),knife_thickness:"knife_thickness".into(),knife_gap:"knife_gap".into(),knife_length:"knife_length".into(),guard_clearance:"guard_clearance".into(),guard_thickness:"guard_thickness".into(),fence_thickness:"fence_thickness".into(),slot_length:"slot_length".into(),slot_width:"slot_width".into(),slot_clearance:"slot_clearance".into(),knife_height:"knife_height".into(),table_length:"table_length".into(),table_width:"table_width".into()};
 expected.step_payloads.push(ProcessStep {id:"rip".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::TableRip {radius:f,kerf:f,exposure:f,maximum_cut_height:f,fence_capacity:f,max_travel:f,minimum_strip:f,knife_thickness:f,knife_gap:f,knife_length:f,guard_clearance:f,guard_thickness:f,fence_thickness:f,slot_length:f,slot_width:f,slot_clearance:f,knife_height:f,table_length:f,table_width:f,station:f,fence:f,feed:[f;2]}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_table_rip").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}
#[test]
fn sqlite_snapshot_thicknesser_pass_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::ThicknesserPass {radius:"radius".into(),width:"width".into(),depth:"depth".into(),travel:"travel".into(),remaining_web:"remainingWeb".into(),maximum_depth:"maximumDepth".into(),bed_half_width:"bedHalfWidth".into(),base_support:"baseSupport".into(),roller_offsets:["rollerOffsets0".into(),"rollerOffsets1".into()],roller_radius:"rollerRadius".into(),roller_width:"rollerWidth".into(),roller_travel:"rollerTravel".into(),hood_clearance:"hoodClearance".into(),hood_height:"hoodHeight".into(),hood_width:"hoodWidth".into(),hood_length:"hoodLength".into()};expected.step_payloads.push(ProcessStep {id:"thicknesserPass".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::ThicknesserPass {radius:f,width:f,depth:f,travel:f,remaining_web:f,maximum_depth:f,axis_x:f,bed_half_width:f,base_support:f,roller_offsets:[f;2],roller_radius:f,roller_width:f,roller_travel:f,hood_clearance:f,hood_height:f,hood_width:f,hood_length:f,feed:[f;2]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_thicknesser_pass").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_jointer_pass_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::JointerPass {radius:"radius".into(),width:"width".into(),depth:"depth".into(),travel:"travel".into(),remaining_web:"remainingWeb".into(),maximum_depth:"maximumDepth".into(),bed_half_width:"bedHalfWidth".into(),table_clearance:"tableClearance".into(),table_lengths:["tableLengths0".into(),"tableLengths1".into()],minimum_support:"minimumSupport".into(),fence_thickness:"fenceThickness".into(),fence_height:"fenceHeight".into(),guard_overhang:"guardOverhang".into(),guard_height:"guardHeight".into(),guard_length:"guardLength".into()};expected.step_payloads.push(ProcessStep {id:"jointerPass".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::JointerPass {radius:f,width:f,depth:f,travel:f,remaining_web:f,maximum_depth:f,axis_x:f,bed_half_width:f,table_clearance:f,table_lengths:[f;2],minimum_support:f,fence_x:f,fence_thickness:f,fence_height:f,guard_overhang:f,guard_height:f,guard_length:f,feed:[f;2]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_jointer_pass").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_sliding_miter_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::SlidingMiter {radius:"radius".into(),kerf:"kerf".into(),max_cut_depth:"max_cut_depth".into(),max_cut_width:"max_cut_width".into(),max_miter_angle:"max_miter_angle".into(),slide_travel:"slide_travel".into(),arm_length:"arm_length".into(),pivot_height:"pivot_height".into(),lower_angle:"lower_angle".into(),raise_angle:"raise_angle".into(),min_clamp:"min_clamp".into(),min_offcut:"min_offcut".into(),blade_clearance:"blade_clearance".into(),guard_thickness:"guard_thickness".into(),guard_clearance:"guard_clearance".into(),fence_thickness:"fence_thickness".into(),fence_height:"fence_height".into(),arm_width:"arm_width".into(),bed_length:"bed_length".into(),bed_width:"bed_width".into(),slot_length:"slot_length".into(),slot_width:"slot_width".into(),slot_clearance:"slot_clearance".into(),fence_opening:"fence_opening".into(),clamp_size:["cx".into(),"cy".into(),"cz".into()]};
 expected.step_payloads.push(ProcessStep {id:"miter".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::SlidingMiter {radius:f,kerf:f,max_cut_depth:f,max_cut_width:f,max_miter_angle:f,slide_travel:f,arm_length:f,pivot_height:f,lower_angle:f,raise_angle:f,min_clamp:f,min_offcut:f,blade_clearance:f,guard_thickness:f,guard_clearance:f,fence_thickness:f,fence_height:f,arm_width:f,bed_length:f,bed_width:f,slot_length:f,slot_width:f,slot_clearance:f,fence_opening:f,clamp_size:[f;3],station:f,fence:f,angle:f,feed:[f;2]}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_sliding_miter").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}
#[test]
fn sqlite_snapshot_diamond_wire_both_native_encodings() {
    use store::sqlite_snapshot::*;
    let codec = store::bare_artifact_codec::<Process3dSnapshot, semio_s_artifact_process_process3d_mutations::Process3dMutation>(PROCESS_3D_SCHEMA);
    let capability = codec.snapshot_sqlite.unwrap();
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.process.process3d".into(), standard: "1".into(), subset: "*".into() };
    for word in words() {
        let scalar = f64::from_bits(word);
        let mut expected = full(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::DiamondWireCrosscut {
            wire_diameter: "wire_diameter".into(), wire_span: "wire_span".into(), max_section: "max_section".into(), guide_offset: "guide_offset".into(), return_offset: "return_offset".into(), approach_clearance: "approach_clearance".into(), exit_clearance: "exit_clearance".into(), guide_pitch_radius: "guide_pitch_radius".into(), drive_pitch_radius: "drive_pitch_radius".into(), guide_width: "guide_width".into(), drive_width: "drive_width".into(), side_clearance: "side_clearance".into(), rail_half_width: "rail_half_width".into(),
            drive_housing: ["motorX".into(), "motorY".into(), "motorZ".into()],
        };
        expected.step_payloads.push(ProcessStep {
            id: "wire".into(), label: "Wire".into(), input: "stock".into(), enabled: true, origin: None,
            measure: ProcessMeasure::DiamondWireCrosscut {
                wire_diameter: scalar, wire_span: scalar, max_section: scalar, guide_offset: scalar, return_offset: scalar, approach_clearance: scalar, exit_clearance: scalar, guide_pitch_radius: scalar, drive_pitch_radius: scalar, guide_width: scalar, drive_width: scalar, side_clearance: scalar, rail_half_width: scalar,
                drive_housing: [scalar; 3], station: scalar,
            },
        });
        for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
            let input = match encoding {
                SnapshotEncoding::Binary => store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),
                SnapshotEncoding::Text => store::io_schema::IoPayload::Text(expected.print_dsl()),
            };
            let mut exported = None;
            let mut accept = |_| true;
            let control = &mut SqliteSnapshotControl::new(&mut accept, SqliteDatabaseLimits::default());
            assert!(original_owners::with_decoding(|owner| (capability.export)(PROCESS_3D_SCHEMA, &dialect, &input, &mut exported, control, owner)).result.is_ok());
            let database = exported.unwrap().unwrap().value;
            assert!(database.table("process3_measure_diamond_wire_crosscut").unwrap().single_row().is_ok());
            let mut imported = None;
            assert!(original_owners::with_encoding(|owner| (capability.import)(PROCESS_3D_SCHEMA, &dialect, &mut Some(database), encoding, &mut imported, control, owner)).result.is_ok());
            let actual = match imported.unwrap().unwrap().value {
                store::io_schema::IoPayload::Text(value) => Process3dSnapshot::parse_dsl(&value).unwrap(),
                store::io_schema::IoPayload::Binary(value) => Process3dSnapshot::decode_pack(&value).unwrap(),
            };
            assert_full(&actual, &expected, word);
        }
    }
}

#[test]
fn sqlite_snapshot_cold_saw_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::ColdSawCrosscut {blade_radius:"blade_radius".into(),kerf:"kerf".into(),arm_length:"arm_length".into(),spindle_radius:"spindle_radius".into(),spindle_width:"spindle_width".into(),guard_width:"guard_width".into(),guard_height:"guard_height".into(),arm_width:"arm_width".into(),max_width:"max_width".into(),max_height:"max_height".into(),min_clamp_length:"min_clamp_length".into(),min_offcut_length:"min_offcut_length".into(),vise_clearance:"vise_clearance".into(),jaw_thickness:"jaw_thickness".into(),jaw_length:"jaw_length".into(),slot_width:"slot_width".into(),slot_clearance:"slot_clearance".into(),pivot_height:"pivot_height".into(),pivot_offset_x:"pivot_offset_x".into(),start_angle:"start_angle".into(),end_angle:"end_angle".into(),pivot_size:["px".into(),"py".into(),"pz".into()],slot_x:["min".into(),"max".into()]};expected.step_payloads.push(ProcessStep {id:"cold".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::ColdSawCrosscut {blade_radius:f,kerf:f,arm_length:f,spindle_radius:f,spindle_width:f,guard_width:f,guard_height:f,arm_width:f,max_width:f,max_height:f,min_clamp_length:f,min_offcut_length:f,vise_clearance:f,jaw_thickness:f,jaw_length:f,slot_width:f,slot_clearance:f,pivot_height:f,pivot_offset_x:f,start_angle:f,end_angle:f,pivot_size:[f;3],slot_x:[f;2],station:f}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_cold_saw_crosscut").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_chain_bar_both_native_encodings() {
 use store::sqlite_snapshot::*;use semio_s_artifact_process_process3d_model::snapshot::ChainBarFamily;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for family in [ChainBarFamily::Timber,ChainBarFamily::DiamondConcrete] {for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::ChainBarCrosscut {family,kerf:"kerf".into(),bar_length:"bar_length".into(),max_cut_depth:"max_cut_depth".into(),bar_width:"bar_width".into(),nose_radius:"nose_radius".into(),upper_clearance:"upper_clearance".into(),lower_clearance:"lower_clearance".into(),housing:["hx".into(),"hy".into(),"hz".into()],handle:["ax".into(),"ay".into(),"az".into()]};expected.step_payloads.push(ProcessStep {id:"chain".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::ChainBarCrosscut {family,kerf:f,bar_length:f,max_cut_depth:f,bar_width:f,nose_radius:f,upper_clearance:f,lower_clearance:f,housing:[f;3],handle:[f;3],station:f,feed:[f;2]}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_chain_bar_crosscut").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}}
#[test]
fn sqlite_snapshot_horizontal_band_crosscut_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::HorizontalBandCrosscut {kerf:"kerf".into(),blade_width:"blade_width".into(),throat_depth:"throat_depth".into(),max_cut_height:"max_cut_height".into(),minimum_clamp_length:"minimum_clamp_length".into(),minimum_offcut_length:"minimum_offcut_length".into(),approach_clearance:"approach_clearance".into()};expected.step_payloads.push(ProcessStep {id:"band".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::HorizontalBandCrosscut {kerf:f,blade_width:f,throat_depth:f,max_cut_height:f,minimum_clamp_length:f,minimum_offcut_length:f,approach_clearance:f,station:f}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_horizontal_band_crosscut").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_process3d_plunge_groove_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::PlungeGroove {radius:"radius".into(),kerf:"kerf".into(),depth:"depth".into(),min_web:"web".into(),travel:"travel".into()};expected.step_payloads.push(ProcessStep {id:"groove".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::PlungeGroove {radius:f,kerf:f,depth:f,min_web:f,travel:f,start:[f;3],end:[f;3]}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_plunge_groove").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}}
#[test]
fn sqlite_snapshot_process3d_tagged_variant_fields_project_retained_statements() {
    use semio_framework_dsl_record::{native_encoding::FieldProjectionView as V, DslField};
    let recipe = MeasureRecipe::DiscCut { diameter: "1".into(), kerf: "2".into(), orientation: Default::default() };
    assert!(matches!(DslField::projection_view(&recipe, &[]).unwrap(), V::Statements(1)));
    assert!(matches!(DslField::projection_view(&recipe, &[0]).unwrap(), V::Record(_)));
    assert_eq!(DslField::projection_key(&recipe, &[], 0).unwrap(), "disc-cut");
    assert!(DslField::projection_view(&recipe, &[1]).is_err());
}

#[test]
fn sqlite_snapshot_process3d_grinder_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::AngleGrinderParting {wheel_radius:"wheelRadius".into(),kerf:"kerf".into(),max_cut_depth:"maxCutDepth".into(),exposure:"exposure".into(),max_travel:"maxTravel".into(),min_clamp:"minClamp".into(),min_offcut:"minOffcut".into(),approach_clearance:"approachClearance".into(),guard_thickness:"guardThickness".into(),guard_half_width:"guardHalfWidth".into(),spindle_radius:"spindleRadius".into(),spindle_reach:"spindleReach".into(),body_size:["x".into(),"y".into(),"z".into()],body_offset:["x".into(),"y".into(),"z".into()],handle_size:["x".into(),"y".into(),"z".into()],handle_offset:["x".into(),"y".into(),"z".into()],clamp_length:"clampLength".into(),clamp_height:"clampHeight".into(),clamp_overhang:"clampOverhang".into()};expected.step_payloads.push(ProcessStep{id:"grinder".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::AngleGrinderParting {wheel_radius:f,kerf:f,max_cut_depth:f,exposure:f,max_travel:f,min_clamp:f,min_offcut:f,approach_clearance:f,guard_thickness:f,guard_half_width:f,spindle_radius:f,spindle_reach:f,body_size:[f;3],body_offset:[f;3],handle_size:[f;3],handle_offset:[f;3],clamp_length:f,clamp_height:f,clamp_overhang:f,station:f,feed:[f;2]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_angle_grinder_parting").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_biscuit_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::BiscuitJoinerSlot {radius:"radius".into(),thickness:"thickness".into(),depth:"depth".into(),travel:"travel".into(),approach:"approach".into(),edge_web:"edgeWeb".into(),bottom_web:"bottomWeb".into(),guard_width:"guardWidth".into(),guard_depth:"guardDepth".into(),guard_height:"guardHeight".into(),fence_width:"fenceWidth".into(),fence_depth:"fenceDepth".into(),fence_height:"fenceHeight".into()};expected.step_payloads.push(ProcessStep{id:"biscuit".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::BiscuitJoinerSlot {radius:f,thickness:f,depth:f,travel:f,approach:f,edge_web:f,bottom_web:f,guard_width:f,guard_depth:f,guard_height:f,fence_width:f,fence_depth:f,fence_height:f,datum:[f;3]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_biscuit_joiner_slot").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_counterbore_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::PillarCounterbore {diameter:"diameter".into(),depth:"depth".into(),pilot_radius:"pilotRadius".into(),pilot_length:"pilotLength".into(),usable_flute:"usableFlute".into(),stroke:"stroke".into(),approach:"approach".into(),head_radius:"headRadius".into(),head_height:"headHeight".into(),head_bottom_offset:"headBottomOffset".into(),min_web:"minWeb".into(),min_edge:"minEdge".into()};expected.step_payloads.push(ProcessStep{id:"counterbore".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::PillarCounterbore {diameter:f,depth:f,pilot_radius:f,pilot_length:f,usable_flute:f,stroke:f,approach:f,head_radius:f,head_height:f,head_bottom_offset:f,min_web:f,min_edge:f,station:[f;3],table_min:[f;3],table_max:[f;3],clamp_min:[f;3],clamp_max:[f;3]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_pillar_counterbore").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_wall_chaser_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::WallChaserTwinKerf {width:"width".into(),length:"length".into(),depth:"depth".into(),radius:"radius".into(),kerf:"kerf".into(),max_depth:"maxDepth".into(),feed_travel:"feedTravel".into(),edge_web:"edgeWeb".into(),bottom_web:"bottomWeb".into(),shoe_length:"shoeLength".into(),shoe_width:"shoeWidth".into(),shoe_offset:"shoeOffset".into(),guard_width:"guardWidth".into(),guard_height:"guardHeight".into(),motor_size:["x".into(),"y".into(),"z".into()],motor_offset:["x".into(),"y".into(),"z".into()],dust_size:["x".into(),"y".into(),"z".into()],dust_offset:["x".into(),"y".into(),"z".into()]};expected.step_payloads.push(ProcessStep{id:"wall_chaser".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::WallChaserTwinKerf {width:f,length:f,depth:f,radius:f,kerf:f,max_depth:f,feed_travel:f,edge_web:f,bottom_web:f,shoe_length:f,shoe_width:f,shoe_offset:f,guard_width:f,guard_height:f,motor_size:[f;3],motor_offset:[f;3],dust_size:[f;3],dust_offset:[f;3],datum:[f;3]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_wall_chaser_twin_kerf").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_mortiser_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::HollowChiselMortise {width:"width".into(),length:"length".into(),depth:"depth".into(),chisel_side:"chiselSide".into(),chisel_inner:"chiselInner".into(),chisel_length:"chiselLength".into(),auger_diameter:"augerDiameter".into(),auger_length:"augerLength".into(),pilot_inset:"pilotInset".into(),tip_height:"tipHeight".into(),stroke:"stroke".into(),approach:"approach".into(),index_travel:"indexTravel".into(),min_web:"minWeb".into(),min_edge:"minEdge".into(),head_size:["x".into(),"y".into(),"z".into()],head_bottom_offset:"headBottomOffset".into()};expected.step_payloads.push(ProcessStep{id:"mortiser".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::HollowChiselMortise {width:f,length:f,depth:f,chisel_side:f,chisel_inner:f,chisel_length:f,auger_diameter:f,auger_length:f,pilot_inset:f,tip_height:f,stroke:f,approach:f,index_travel:f,min_web:f,min_edge:f,head_size:[f;3],head_bottom_offset:f,datum:[f;3],table_min:[f;3],table_max:[f;3],fence_min:[f;3],fence_max:[f;3],clamp_min:[f;3],clamp_max:[f;3]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_hollow_chisel_mortise").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_curing_compound_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {for ready in [false,true] {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::CuringCompoundSpray {width:"width".into(),length:"length".into(),film:"film".into(),delay:"delay".into(),standoff:"standoff".into(),fan:"fan".into(),flow:"flow".into(),speed:"speed".into(),efficiency:"efficiency".into(),nozzle_radius:"nozzleRadius".into(),chassis_size:["x".into(),"y".into(),"z".into()],traverse:"traverse".into()};expected.step_payloads.push(ProcessStep{id:"curing_compound".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::CuringCompoundSpray {width:f,length:f,film:f,delay:f,standoff:f,fan:f,flow:f,speed:f,efficiency:f,nozzle_radius:f,chassis_size:[f;3],traverse:f,datum:[f;3],surface_ready:ready}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_curing_compound_spray").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);assert!(matches!(&actual.step_payloads.last().unwrap().measure,ProcessMeasure::CuringCompoundSpray{surface_ready,..} if *surface_ready==ready));}}}
}

#[test]
fn sqlite_snapshot_process3d_floor_saw_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::FloorSawCrosscut {radius:"radius".into(),kerf:"kerf".into(),max_depth:"maxDepth".into(),exposure:"exposure".into(),exit_clearance:"exitClearance".into(),feed_travel:"feedTravel".into(),minimum_side:"minimumSide".into(),guard_width:"guardWidth".into(),guard_height:"guardHeight".into(),axle_radius:"axleRadius".into(),axle_reach:"axleReach".into(),wheel_radius:"wheelRadius".into(),wheel_width:"wheelWidth".into(),wheel_track:"wheelTrack".into(),wheelbase:"wheelbase".into(),motor_size:["x".into(),"y".into(),"z".into()],motor_offset:["x".into(),"y".into(),"z".into()]};expected.step_payloads.push(ProcessStep{id:"floor_saw".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::FloorSawCrosscut {radius:f,kerf:f,max_depth:f,exposure:f,exit_clearance:f,feed_travel:f,minimum_side:f,guard_width:f,guard_height:f,axle_radius:f,axle_reach:f,wheel_radius:f,wheel_width:f,wheel_track:f,wheelbase:f,motor_size:[f;3],motor_offset:[f;3],datum:[f;3],support_left_min:[f;2],support_left_max:[f;2],support_right_min:[f;2],support_right_max:[f;2]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_floor_saw_crosscut").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_screw_gun_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::ScrewGunDrive {shaft_radius:"shaftRadius".into(),length:"length".into(),tip_length:"tipLength".into(),head_radius:"headRadius".into(),head_depth:"headDepth".into(),socket_radius:"socketRadius".into(),socket_depth:"socketDepth".into(),bit_radius:"bitRadius".into(),bit_engagement:"bitEngagement".into(),bit_length:"bitLength".into(),nose_radius:"noseRadius".into(),nose_length:"noseLength".into(),approach:"approach".into(),body_size:["x".into(),"y".into(),"z".into()],body_offset:["x".into(),"y".into(),"z".into()],handle_size:["x".into(),"y".into(),"z".into()],handle_offset:["x".into(),"y".into(),"z".into()],min_web:"minWeb".into(),min_edge:"minEdge".into()};expected.step_payloads.push(ProcessStep{id:"screw_gun".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::ScrewGunDrive {shaft_radius:f,length:f,tip_length:f,head_radius:f,head_depth:f,socket_radius:f,socket_depth:f,bit_radius:f,bit_engagement:f,bit_length:f,nose_radius:f,nose_length:f,approach:f,body_size:[f;3],body_offset:[f;3],handle_size:[f;3],handle_offset:[f;3],min_web:f,min_edge:f,datum:[f;3],table_min:[f;3],table_max:[f;3],clamp_min:[f;3],clamp_max:[f;3]}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_screw_gun_drive").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}

#[test]
fn sqlite_snapshot_process3d_cnc_router_slot_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {for ready in [false,true] {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::CncRouterSlotRoute {width:"width".into(),length:"length".into(),depth:"depth".into(),bed_width:"bedWidth".into(),bed_depth:"bedDepth".into(),flute_length:"fluteLength".into(),stroke:"stroke".into(),approach:"approach".into(),feed_travel:"feedTravel".into(),minimum_web:"minimumWeb".into(),minimum_edge:"minimumEdge".into(),spindle_radius:"spindleRadius".into(),spindle_height:"spindleHeight".into(),spindle_bottom_offset:"spindleBottomOffset".into(),head_size:["x".into(),"y".into(),"z".into()],head_offset:["x".into(),"y".into(),"z".into()],cup_radius:"cupRadius".into()};expected.step_payloads.push(ProcessStep{id:"cnc_router_slot".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::CncRouterSlotRoute {width:f,length:f,depth:f,bed_width:f,bed_depth:f,flute_length:f,stroke:f,approach:f,feed_travel:f,minimum_web:f,minimum_edge:f,spindle_radius:f,spindle_height:f,spindle_bottom_offset:f,head_size:[f;3],head_offset:[f;3],cup_radius:f,datum:[f;3],bed_min:[f;3],bed_max:[f;3],cup_one:[f;2],cup_two:[f;2],cup_three:[f;2],vacuum_confirmed:ready}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_cnc_router_slot_route").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);assert!(matches!(&actual.step_payloads.last().unwrap().measure,ProcessMeasure::CncRouterSlotRoute{vacuum_confirmed,..} if *vacuum_confirmed==ready));}}}
}

#[test]
fn sqlite_snapshot_process3d_nail_gun_contact_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {for ready in [false,true] {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::NailGunContact {radius:"radius".into(),length:"length".into(),tip_length:"tipLength".into(),head_radius:"headRadius".into(),head_height:"headHeight".into(),nose_radius:"noseRadius".into(),nose_opening_radius:"noseOpeningRadius".into(),nose_height:"noseHeight".into(),contact_travel:"contactTravel".into(),approach:"approach".into(),minimum_edge:"minimumEdge".into(),minimum_bottom_web:"minimumBottomWeb".into(),body_size:["x".into(),"y".into(),"z".into()],body_offset:["x".into(),"y".into(),"z".into()],handle_size:["x".into(),"y".into(),"z".into()],handle_offset:["x".into(),"y".into(),"z".into()],magazine_size:["x".into(),"y".into(),"z".into()],magazine_offset:["x".into(),"y".into(),"z".into()]};expected.step_payloads.push(ProcessStep{id:"nail_gun_contact".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::NailGunContact {radius:f,length:f,tip_length:f,head_radius:f,head_height:f,nose_radius:f,nose_opening_radius:f,nose_height:f,contact_travel:f,approach:f,minimum_edge:f,minimum_bottom_web:f,body_size:[f;3],body_offset:[f;3],handle_size:[f;3],handle_offset:[f;3],magazine_size:[f;3],magazine_offset:[f;3],datum:[f;3],table_min:[f;3],table_max:[f;3],clamp_min:[f;3],clamp_max:[f;3],backing_input:"backing".into(),contact_depressed:ready,trigger_intent:!ready}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_nail_gun_contact").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);assert!(matches!(&actual.step_payloads.last().unwrap().measure,ProcessMeasure::NailGunContact{backing_input,contact_depressed,trigger_intent,..} if backing_input=="backing" && *contact_depressed==ready && *trigger_intent==!ready));}}}
}

#[test]
fn sqlite_snapshot_process3d_rotary_hammer_anchor_bore_both_native_encodings_preserve_words() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {for ready in [false,true] {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::RotaryHammerAnchorBore {radius:"radius".into(),depth:"depth".into(),tip_length:"tipLength".into(),max_drill_depth:"maxDrillDepth".into(),usable_bit_length:"usableBitLength".into(),stop_depth:"stopDepth".into(),approach:"approach".into(),minimum_web:"minimumWeb".into(),minimum_edge:"minimumEdge".into(),collar_radius:"collarRadius".into(),collar_height:"collarHeight".into(),guard_radius:"guardRadius".into(),guard_height:"guardHeight".into(),body_size:["x".into(),"y".into(),"z".into()],body_offset:["x".into(),"y".into(),"z".into()]};expected.step_payloads.push(ProcessStep{id:"rotary_hammer_anchor_bore".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::RotaryHammerAnchorBore {radius:f,depth:f,tip_length:f,max_drill_depth:f,usable_bit_length:f,stop_depth:f,approach:f,minimum_web:f,minimum_edge:f,collar_radius:f,collar_height:f,guard_radius:f,guard_height:f,body_size:[f;3],body_offset:[f;3],datum:[f;3],table_min:[f;3],table_max:[f;3],clamp_min:[f;3],clamp_max:[f;3],dust_extraction_confirmed:ready}});for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_rotary_hammer_anchor_bore").unwrap().rows.len(),1);let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);assert!(matches!(&actual.step_payloads.last().unwrap().measure,ProcessMeasure::RotaryHammerAnchorBore{dust_extraction_confirmed,..} if *dust_extraction_confirmed==ready));}}}
}
