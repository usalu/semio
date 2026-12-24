//! 🧭️ The host-action bridge: manifest action ids plus JSON arguments into the closed `Process3dCommand` enum.

use super::*;

/// 🎯️ Exhaustive host-action bridge into the closed `Process3dCommand` enum. React and wgpu still
/// emit manifest action ids plus JSON arguments; only this boundary interprets that transport shape.
pub(super) fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Process3dCommand, Fault> {
    if let Some(fault) = original_fault.take() { return Err(fault); }
    let args = args.as_ref();
    let field = |key: &str| args.and_then(|value| value.get(key));
    let string_field = |key: &str| field(key).and_then(DslValue::as_str).map(str::to_string);
    let number_field = |key: &str| field(key).and_then(DslValue::as_f64);
    let unsigned_field = |key: &str| field(key).and_then(|value| value.as_f64()).filter(|number| number.is_finite() && *number >= 0.0).map(|number| number as u64);
    let signed_field = |key: &str| field(key).and_then(|value| value.as_f64()).filter(|number| number.is_finite()).map(|number| number as i64);
    let vec3_field = |key: &str| -> Option<[f64; 3]> {
        let values = field(key)?.as_array()?;
        if values.len() != 3 {
            return None;
        }
        Some([values[0].as_f64()?, values[1].as_f64()?, values[2].as_f64()?])
    };
    let required_text = |keys: &[&str]| keys.iter().find_map(|key| string_field(key)).filter(|value| !value.is_empty()).ok_or_else(|| process3d_action_fault(action, format!("requires the non-empty '{}'", keys[0])));
    let id = || required_text(&["id"]);
    let required_number = |key: &str| number_field(key).filter(|value| value.is_finite()).ok_or_else(|| process3d_action_fault(action, format!("requires the finite number '{key}'")));
    let position = || vec3_field("position").filter(|value| value.iter().all(|coordinate| coordinate.is_finite())).ok_or_else(|| process3d_action_fault(action, "requires three finite position coordinates"));
    match action {
        "setSnapshot" => {
            let json = string_field("json").or_else(|| field("document").map(semio_framework_pack_json::to_json_string)).filter(|json| !json.is_empty()).ok_or_else(|| process3d_action_fault(action, "requires 'json' or 'document'"))?;
            Ok(Process3dCommand::SetDocument(set_snapshot::SetDocument { json }))
        }
        "setActiveExample" => Ok(Process3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: string_field("exampleId").or_else(|| string_field("example_id")).or_else(|| string_field("id")).unwrap_or_else(|| PROCESS3D_EXAMPLE_DEMO.into()) })),
        "moveMember" => {
            let offset = vec3_field("offset")
                .filter(|value| value.iter().all(|v| v.is_finite()) && value.iter().any(|v| *v != 0.0))
                .ok_or_else(|| process3d_action_fault(action, "requires a finite nonzero world-axis offset"))?;
            Ok(Process3dCommand::MoveMember(move_member::MoveMember { offset }))
        }
        "placeMember" => {
            let dimensions = vec3_field("dimensions")
                .filter(|value| value.iter().all(|dimension| dimension.is_finite() && *dimension > 0.0))
                .ok_or_else(|| process3d_action_fault(action, "requires three positive finite dimensions"))?;
            let material_name = required_text(&["material"])?;
            let material = semio_s_artifact_process_process3d_model::snapshot::StockMaterial::from_key(&material_name)
                .ok_or_else(|| process3d_action_fault(action, "requires a valid member material"))?;
            Ok(Process3dCommand::PlaceMember(place_member::PlaceMember { dimensions, position: position()?, material }))
        }
        "addDiamondWireCrosscut" => Ok(Process3dCommand::AddDiamondWireCrosscut(add_diamond_wire_crosscut::AddDiamondWireCrosscut {
            machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,
        })),
        "addSlidingMiter" => Ok(Process3dCommand::AddSlidingMiter(add_sliding_miter::AddSlidingMiter {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,angle:required_number("angle")?})),
        "addOrbitalSand" => {
            let point=|key:&str| field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite coordinates in '{key}'")));
            let hold=semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold {centers:[point("cup0")?,point("cup1")?],cup_radius:required_number("cupRadius")?,pressure_delta:required_number("pressureDelta")?,friction:required_number("friction")?,lateral_load:required_number("lateralLoad")?,upward_load:required_number("upwardLoad")?,safety_factor:required_number("safetyFactor")?};
            Ok(Process3dCommand::AddOrbitalSand(add_orbital_sand::AddOrbitalSand {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,hold}))
        }
        "armOrbitalSand" => {
            let point=|key:&str| field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite coordinates in '{key}'")));
            let hold=semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold {centers:[point("cup0")?,point("cup1")?],cup_radius:required_number("cupRadius")?,pressure_delta:required_number("pressureDelta")?,friction:required_number("friction")?,lateral_load:required_number("lateralLoad")?,upward_load:required_number("upwardLoad")?,safety_factor:required_number("safetyFactor")?};
            Ok(Process3dCommand::ArmOrbitalSand(arm_orbital_sand::ArmOrbitalSand {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,hold}))
        }
        "addPalletizeLayer" => {
            let origin=field("workcellOrigin").and_then(DslValue::as_array).and_then(|v|{let [x,y,z]=v else{return None};Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,"requires three finite workcell origin coordinates"))?;
            let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer {workcell_width:1.0,workcell_depth:1.0,workcell_height:1.0,minimum_lift:1.0,maximum_opening:1.0,jaw_thickness:1.0,jaw_length:1.0,jaw_elevation:1.0,jaw_height:1.0,release_gap:1.0,head_half_width:1.0,head_half_depth:1.0,head_height:1.0,head_clearance:1.0,maximum_mass:1.0,maximum_stack:1.0,clearance:1.0,payload_mass:required_number("payloadMass")?,lift_z:required_number("liftZ")?,station:[0.0;2],workcell_origin:origin,pickup_bed:required_text(&["pickupBed"])?,destination_pallet:required_text(&["destinationPallet"])?};
            Ok(Process3dCommand::AddPalletizeLayer(add_palletize_layer::AddPalletizeLayer {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,measure}))
        }
        "armPalletizeLayer" => {
            let origin=field("workcellOrigin").and_then(DslValue::as_array).and_then(|v|{let [x,y,z]=v else{return None};Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,"requires three finite workcell origin coordinates"))?;
            let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer {workcell_width:1.0,workcell_depth:1.0,workcell_height:1.0,minimum_lift:1.0,maximum_opening:1.0,jaw_thickness:1.0,jaw_length:1.0,jaw_elevation:1.0,jaw_height:1.0,release_gap:1.0,head_half_width:1.0,head_half_depth:1.0,head_height:1.0,head_clearance:1.0,maximum_mass:1.0,maximum_stack:1.0,clearance:1.0,payload_mass:required_number("payloadMass")?,lift_z:required_number("liftZ")?,station:[0.0;2],workcell_origin:origin,pickup_bed:required_text(&["pickupBed"])?,destination_pallet:required_text(&["destinationPallet"])?};
            Ok(Process3dCommand::ArmPalletizeLayer(arm_palletize_layer::ArmPalletizeLayer {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,measure}))
        }
        "addWallSawPanel" => {
            let point=|key:&str,n:usize| field(key).and_then(DslValue::as_array).filter(|v|v.len()==n).and_then(|v|v.iter().map(DslValue::as_f64).collect::<Option<Vec<_>>>()).filter(|v|v.iter().all(|x|x.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires {n} finite coordinates in {key}")));
            let feed=point("feed",2)?;
            let rail=point("rail",2)?;
            let anchors=point("anchors",2)?;
            let left_support_min=point("leftSupportMin",3)?;
            let left_support_max=point("leftSupportMax",3)?;
            let right_support_min=point("rightSupportMin",3)?;
            let right_support_max=point("rightSupportMax",3)?;
            let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel {blade_radius:1.0,kerf:1.0,max_cut_depth:1.0,exposure:1.0,rail_length:1.0,rail_offset:1.0,rail_width:1.0,rail_stand_off:1.0,carriage_width:1.0,carriage_depth:1.0,carriage_height:1.0,guard_width:1.0,guard_clearance:1.0,guard_thickness:1.0,spindle_radius:1.0,minimum_side:1.0,bracket_offset:1.0,bracket_width:1.0,bracket_height:1.0,minimum_support_width:1.0,minimum_support_height:1.0,front:0.0,station:0.0,feed:[feed[0],feed[1]],rail:[rail[0],rail[1]],anchors:[anchors[0],anchors[1]],left_support_min:[left_support_min[0],left_support_min[1],left_support_min[2]],left_support_max:[left_support_max[0],left_support_max[1],left_support_max[2]],right_support_min:[right_support_min[0],right_support_min[1],right_support_min[2]],right_support_max:[right_support_max[0],right_support_max[1],right_support_max[2]]};
            Ok(Process3dCommand::AddWallSawPanel(add_wall_saw_panel::AddWallSawPanel {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,measure}))
        }
        "armWallSawPanel" => {
            let point=|key:&str,n:usize| field(key).and_then(DslValue::as_array).filter(|v|v.len()==n).and_then(|v|v.iter().map(DslValue::as_f64).collect::<Option<Vec<_>>>()).filter(|v|v.iter().all(|x|x.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires {n} finite coordinates in {key}")));
            let feed=point("feed",2)?;
            let rail=point("rail",2)?;
            let anchors=point("anchors",2)?;
            let left_support_min=point("leftSupportMin",3)?;
            let left_support_max=point("leftSupportMax",3)?;
            let right_support_min=point("rightSupportMin",3)?;
            let right_support_max=point("rightSupportMax",3)?;
            let measure=semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel {blade_radius:1.0,kerf:1.0,max_cut_depth:1.0,exposure:1.0,rail_length:1.0,rail_offset:1.0,rail_width:1.0,rail_stand_off:1.0,carriage_width:1.0,carriage_depth:1.0,carriage_height:1.0,guard_width:1.0,guard_clearance:1.0,guard_thickness:1.0,spindle_radius:1.0,minimum_side:1.0,bracket_offset:1.0,bracket_width:1.0,bracket_height:1.0,minimum_support_width:1.0,minimum_support_height:1.0,front:0.0,station:0.0,feed:[feed[0],feed[1]],rail:[rail[0],rail[1]],anchors:[anchors[0],anchors[1]],left_support_min:[left_support_min[0],left_support_min[1],left_support_min[2]],left_support_max:[left_support_max[0],left_support_max[1],left_support_max[2]],right_support_min:[right_support_min[0],right_support_min[1],right_support_min[2]],right_support_max:[right_support_max[0],right_support_max[1],right_support_max[2]]};
            Ok(Process3dCommand::ArmWallSawPanel(arm_wall_saw_panel::ArmWallSawPanel {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,measure}))
        }
        "addAngleGrinderParting" => Ok(Process3dCommand::AddAngleGrinderParting(add_angle_grinder_parting::AddAngleGrinderParting {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,clamp_confirmed:field("clampConfirmed").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires clamp confirmation"))?})),
        "addCuringCompoundSpray" => Ok(Process3dCommand::AddCuringCompoundSpray(add_curing_compound_spray::AddCuringCompoundSpray {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,surface_ready:field("surfaceReady").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires a ready surface observation"))?})),
        "armAngleGrinderParting" => Ok(Process3dCommand::ArmAngleGrinderParting(arm_angle_grinder_parting::ArmAngleGrinderParting {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,clamp_confirmed:field("clampConfirmed").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires clamp confirmation"))?})),
        "armCuringCompoundSpray" => Ok(Process3dCommand::ArmCuringCompoundSpray(arm_curing_compound_spray::ArmCuringCompoundSpray {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,surface_ready:field("surfaceReady").and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,"requires a ready surface observation"))?})),
        "addPillarCounterbore" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
            Ok(Process3dCommand::AddPillarCounterbore(add_pillar_counterbore::AddPillarCounterbore {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?}))
        }
        "armPillarCounterbore" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner {key}")));
            Ok(Process3dCommand::ArmPillarCounterbore(arm_pillar_counterbore::ArmPillarCounterbore {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,fixture:[[point("tableMin")?,point("tableMax")?],[point("clampMin")?,point("clampMax")?]]}))
        }
        "addHollowChiselMortise" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
            Ok(Process3dCommand::AddHollowChiselMortise(add_hollow_chisel_mortise::AddHollowChiselMortise {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,fence_min:point("fenceMin")?,fence_max:point("fenceMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?}))
        }
        "armHollowChiselMortise" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner {key}")));
            Ok(Process3dCommand::ArmHollowChiselMortise(arm_hollow_chisel_mortise::ArmHollowChiselMortise {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,fixture:[[point("tableMin")?,point("tableMax")?],[point("fenceMin")?,point("fenceMax")?],[point("clampMin")?,point("clampMax")?]]}))
        }
        "addFloorSawCrosscut" | "armFloorSawCrosscut" => {
            let point=|key|field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite numbers in '{key}'")));
            let machine_id=required_text(&["machineId"])?;let capability_id=required_text(&["capabilityId"])?;let supports=[[point("support0Min")?,point("support0Max")?],[point("support1Min")?,point("support1Max")?]];
            if action=="addFloorSawCrosscut"{Ok(Process3dCommand::AddFloorSawCrosscut(add_floor_saw_crosscut::AddFloorSawCrosscut{machine_id,capability_id,position:position()?,supports}))}else{Ok(Process3dCommand::ArmFloorSawCrosscut(arm_floor_saw_crosscut::ArmFloorSawCrosscut{machine_id,capability_id,supports}))}
        }

        "addNailGunContact" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
            let witness=|key:&str|field(key).and_then(DslValue::as_bool).ok_or_else(||process3d_action_fault(action,format!("requires '{key}' witness")));
            Ok(Process3dCommand::AddNailGunContact(add_nail_gun_contact::AddNailGunContact {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,backing_input:required_text(&["backingInput"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?,contact_depressed:witness("contactDepressed")?,trigger_intent:witness("triggerIntent")?}))
        }
        "armNailGunContact" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).unwrap_or([0.0;3]);
            let witness=|key:&str|field(key).and_then(DslValue::as_bool).unwrap_or(false);
            let valid=["tableMin","tableMax","clampMin","clampMax"].into_iter().all(|key|vec3_field(key).is_some_and(|p|p.into_iter().all(f64::is_finite)));
            Ok(Process3dCommand::ArmNailGunContact(arm_nail_gun_contact::ArmNailGunContact {machine_id:string_field("machineId").unwrap_or_default(),capability_id:string_field("capabilityId").unwrap_or_default(),backing_input:string_field("backingInput").unwrap_or_default(),fixture:[[point("tableMin"),point("tableMax")],[point("clampMin"),point("clampMax")]],contact_depressed:valid&&witness("contactDepressed"),trigger_intent:witness("triggerIntent")}))
        }
        "addScrewGunDrive" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner '{key}'")));
            Ok(Process3dCommand::AddScrewGunDrive(add_screw_gun_drive::AddScrewGunDrive {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,table_min:point("tableMin")?,table_max:point("tableMax")?,clamp_min:point("clampMin")?,clamp_max:point("clampMax")?}))
        }
        "armScrewGunDrive" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite fixture corner {key}")));
            Ok(Process3dCommand::ArmScrewGunDrive(arm_screw_gun_drive::ArmScrewGunDrive {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,fixture:[[point("tableMin")?,point("tableMax")?],[point("clampMin")?,point("clampMax")?]]}))
        }
        "addCncRouterSlotRoute" | "armCncRouterSlotRoute" => {
            let arm=action=="armCncRouterSlotRoute";let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));let point2=|key:&str|field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))});
            let machine_id=required_text(&["machineId"])?;let capability_id=required_text(&["capabilityId"])?;
            let values=(point3("bedMin"),point3("bedMax"),point2("cupOne"),point2("cupTwo"),point2("cupThree"));let confirmed=matches!(field("vacuumConfirmed"),Some(DslValue::Bool(true)));
            if arm {let (bed_min,bed_max,cup_one,cup_two,cup_three)=(values.0.unwrap_or([0.;3]),values.1.unwrap_or([0.;3]),values.2.unwrap_or([0.;2]),values.3.unwrap_or([0.;2]),values.4.unwrap_or([0.;2]));Ok(Process3dCommand::ArmCncRouterSlotRoute(arm_cnc_router_slot_route::ArmCncRouterSlotRoute{machine_id,capability_id,bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed:confirmed&&values.0.is_some()&&values.1.is_some()&&values.2.is_some()&&values.3.is_some()&&values.4.is_some()}))}else{let (Some(bed_min),Some(bed_max),Some(cup_one),Some(cup_two),Some(cup_three))=values else{return Err(process3d_action_fault(action,"requires finite bed bounds and three cups"))};if !confirmed{return Err(process3d_action_fault(action,"requires confirmed vacuum"))}Ok(Process3dCommand::AddCncRouterSlotRoute(add_cnc_router_slot_route::AddCncRouterSlotRoute{machine_id,capability_id,position:position()?,bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed:true}))}
        }
        "addRotaryHammerAnchorBore" | "armRotaryHammerAnchorBore" => {
            let arm=action=="armRotaryHammerAnchorBore";let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
            let machine_id=if arm {string_field("machineId").unwrap_or_default()} else {required_text(&["machineId"])?};let capability_id=if arm {string_field("capabilityId").unwrap_or_default()} else {required_text(&["capabilityId"])?};
            let values=(point3("tableMin"),point3("tableMax"),point3("clampMin"),point3("clampMax"));let confirmed=matches!(field("dustExtractionConfirmed"),Some(DslValue::Bool(true)));
            if arm {let (table_min,table_max,clamp_min,clamp_max)=(values.0.unwrap_or([0.;3]),values.1.unwrap_or([0.;3]),values.2.unwrap_or([0.;3]),values.3.unwrap_or([0.;3]));Ok(Process3dCommand::ArmRotaryHammerAnchorBore(arm_rotary_hammer_anchor_bore::ArmRotaryHammerAnchorBore{machine_id,capability_id,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed:confirmed&&values.0.is_some()&&values.1.is_some()&&values.2.is_some()&&values.3.is_some()}))}else{let (Some(table_min),Some(table_max),Some(clamp_min),Some(clamp_max))=values else{return Err(process3d_action_fault(action,"requires finite table and clamp bounds"))};if !confirmed{return Err(process3d_action_fault(action,"requires confirmed dust extraction"))}Ok(Process3dCommand::AddRotaryHammerAnchorBore(add_rotary_hammer_anchor_bore::AddRotaryHammerAnchorBore{machine_id,capability_id,position:position()?,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed:true}))}
        }
        "addDiamondPowerCrosscut" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite support corner '{key}'")));
            Ok(Process3dCommand::AddDiamondPowerCrosscut(add_diamond_power_crosscut::AddDiamondPowerCrosscut {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,supports:[[point("support0Min")?,point("support0Max")?],[point("support1Min")?,point("support1Max")?]]}))
        }
        "armDiamondPowerCrosscut" => {
            let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite())).ok_or_else(||process3d_action_fault(action,format!("requires finite support corner '{key}'")));
            Ok(Process3dCommand::ArmDiamondPowerCrosscut(arm_diamond_power_crosscut::ArmDiamondPowerCrosscut {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,supports:[[point("support0Min")?,point("support0Max")?],[point("support1Min")?,point("support1Max")?]]}))
        }
        "addTableRip" => Ok(Process3dCommand::AddTableRip(add_table_rip::AddTableRip {
            machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,
        })),
        "addPlungeGroove" => {
            let point = |key| field(key).and_then(DslValue::as_array).and_then(|values| {
                let [x,y,z]=values else{return None;};
                Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|coords|coords.iter().all(|value|value.is_finite()))
            }).ok_or_else(||process3d_action_fault(action,format!("requires three finite numbers in '{key}'")));
            Ok(Process3dCommand::AddPlungeGroove(add_plunge_groove::AddPlungeGroove {
                machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,start:point("start")?,end:point("end")?,
            }))
        }
        "addRoutedPass" => {
            let offset = |key| {
                field(key).and_then(DslValue::as_array).and_then(|values| {
                    let [x, y] = values else { return None; };
                    Some([x.as_f64()?, y.as_f64()?]).filter(|coords| coords.iter().all(|value| value.is_finite()))
                }).ok_or_else(|| process3d_action_fault(action, format!("requires two finite numbers in '{key}'")))
            };
            Ok(Process3dCommand::AddRoutedPass(add_routed_pass::AddRoutedPass {
                machine_id: required_text(&["machineId"])?,
                capability_id: required_text(&["capabilityId"])?,
                position: position()?,
                path: [offset("start")?, offset("end")?],
            }))
        }
        "addStep" => Ok(Process3dCommand::AddStep(add_step::AddStep {
            machine_id: required_text(&["machineId"])?,
            capability_id: required_text(&["capabilityId"])?,
            position: match field("position") {
                None | Some(DslValue::Null) => None,
                Some(_) => Some(position()?),
            },
        })),
        "addWorkshopMachine" => Ok(Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine {
            catalog_id: required_text(&["catalogId", "catalog_id"])?,
            machine_id: required_text(&["machineId", "machine_id"])?,
        })),
        "removeWorkshopMachine" => Ok(Process3dCommand::RemoveWorkshopMachine(remove_workshop_machine::RemoveWorkshopMachine { id: required_text(&["id"])? })),
        "updateWorkshopMachine" => Ok(Process3dCommand::UpdateWorkshopMachine(update_workshop_machine::UpdateWorkshopMachine {
            machine: field("machine")
                .cloned()
                .ok_or_else(|| process3d_action_fault(action, "requires 'machine'"))
                .and_then(|machine| <WorkshopMachine as semio_framework_value::FromValue>::from_value(machine).map_err(|error| process3d_action_fault(action, format!("invalid 'machine': {error}"))))?,
        })),
        "removeStep" => Ok(Process3dCommand::RemoveStep(remove_step::RemoveStep { id: required_text(&["id"])? })),
        "removeSelectedStep" => Ok(Process3dCommand::RemoveSelectedStep(remove_selected_step::RemoveSelectedStep {})),
        "moveStep" => Ok(Process3dCommand::MoveStep(move_step::MoveStep { id: required_text(&["id"])?, index: unsigned_field("index").ok_or_else(|| process3d_action_fault(action, "requires the non-negative number 'index'"))? as usize })),
        "dropStep" => Ok(Process3dCommand::DropStep(drop_step::DropStep {
            document_id: required_text(&["documentId"])?,
            step_id: required_text(&["stepId"])?,
            target_id: required_text(&["targetId"])?,
            drop_position: required_text(&["dropPosition"])?,
        })),
        "updateStep" => {
            let step_json = string_field("stepJson").or_else(|| string_field("step_json")).or_else(|| field("step").map(semio_framework_pack_json::to_json_string)).filter(|json| !json.is_empty()).ok_or_else(|| process3d_action_fault(action, "requires 'stepJson' or 'step'"))?;
            Ok(Process3dCommand::UpdateStep(update_step::UpdateStep { step_json }))
        }
        "setStepEnabled" => Ok(Process3dCommand::SetStepEnabled(set_step_enabled::SetStepEnabled {
            id: required_text(&["id"])?,
            enabled: field("enabled").and_then(DslValue::as_bool).ok_or_else(|| process3d_action_fault(action, "requires the boolean 'enabled' it sets"))?,
        })),
        "setStock" => {
            let material = match field("material") {
                None | Some(DslValue::Null) => None,
                Some(value) => match value.as_str() {
                    Some("unspecified") => None,
                    Some(key) => Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::from_key(key)
                        .ok_or_else(|| process3d_action_fault(action, "unknown stock material"))?),
                    None => return Err(process3d_action_fault(action, "requires a stock material name")),
                },
            };
            Ok(Process3dCommand::SetStock(set_stock::SetStock { kind: string_field("kind").or_else(|| string_field("value")).unwrap_or_else(|| "box".into()), material }))
        },
        "patchInspector" => Ok(Process3dCommand::PatchInspector(patch_inspector::PatchInspector {
            target: required_text(&["target"])?,
            field: required_text(&["field"])?,
            number: number_field("number").or_else(|| number_field("value")),
            text: string_field("text").or_else(|| string_field("value")),
        })).and_then(|command| match &command {
            Process3dCommand::PatchInspector(patch) if patch.number.is_none() && patch.text.is_none() => Err(process3d_action_fault(action, "requires a 'number', 'text' or 'value'")),
            _ => Ok(command),
        }),
        "setCursor" => Ok(Process3dCommand::SetCursor(set_cursor::SetCursor { value: unsigned_field("value") })),
        "stepCursor" => Ok(Process3dCommand::StepCursor(step_cursor::StepCursor { delta: signed_field("delta").ok_or_else(|| process3d_action_fault(action, "requires the finite number 'delta'"))? })),
        "stepCursorBack" => Ok(Process3dCommand::StepCursorBack(step_cursor_back::StepCursorBack {})),
        "stepCursorForward" => Ok(Process3dCommand::StepCursorForward(step_cursor_forward::StepCursorForward {})),
        "engagementSubmit" => Ok(Process3dCommand::EngagementSubmit(engagement_submit::EngagementSubmit {})),
        "placeCapability" => {
            let required = |field| string_field(field).filter(|value| !value.is_empty()).ok_or_else(|| process3d_action_fault(action, format!("requires {field}")));
            Ok(Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: required("machineId")?, capability_id: required("capabilityId")?, piece_id: string_field("pieceId") }))
        }
        "worldPointerDown" => Ok(Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: position()? })),
        "worldPointerMove" => Ok(Process3dCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { position: position()? })),
        "importModelFile" => {
            use semio_s_artifact_process_process3d_io::{PROCESS3D_MODEL_DATA_URL_BYTES, Process3dImportError};
            let name = required_text(&["name"])?;
            let payload = required_text(&["payload"])?;
            if payload.len() > PROCESS3D_MODEL_DATA_URL_BYTES {
                return Err(semio_s_artifact_process_process3d_kit::process3d_notice_fault(Process3dImportError::InputTooLarge.code(), &Process3dImportError::InputTooLarge.params()));
            }
            Ok(Process3dCommand::ImportModelFile(import_model_file::ImportModelFile { name, payload }))
        },
        "engagementInput" => Ok(Process3dCommand::EngagementInput(engagement_input::EngagementInput { value: string_field("value").ok_or_else(|| process3d_action_fault(action, "requires the text 'value'"))? })),
        "engagementAbort" => Ok(Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {})),
        "setCamera" => field("camera").and_then(set_camera::SetCamera::from_viewport).map(Process3dCommand::SetCamera).ok_or_else(|| process3d_action_fault(action, "requires a camera with finite three-dimensional position and target")),
        "toggleSun" => Ok(Process3dCommand::ToggleSun(toggle_sun::ToggleSun {})),
        "setSunAzimuth" => Ok(Process3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: required_number("value")? })),
        "setSunElevation" => Ok(Process3dCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: required_number("value")? })),
        "setSunIntensity" => Ok(Process3dCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: required_number("value")? })),
        "setContributions" => Ok(Process3dCommand::SetContributions(set_contributions::SetContributions { json: required_text(&["json"])?, unit: unsigned_field("unit").unwrap_or(0), unit_count: unsigned_field("unitCount").unwrap_or(1) })),
        "exportModel" => {
            let format = string_field("format").unwrap_or_else(|| "step".into());
            if !semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().any(|choice| choice.format == format) {
                return Err(process3d_action_fault(action, format!("unknown export format '{format}', expected one of {}", semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().map(|choice| choice.format).collect::<Vec<_>>().join(", "))));
            }
            Ok(Process3dCommand::ExportModel(export_model::ExportModel { format }))
        }
        "loadModelRequest" => Ok(Process3dCommand::LoadModelRequest(load_model_request::LoadModelRequest {})),
        "selectPiece" => id().map(|id| Process3dCommand::SelectPiece(select_piece::SelectPiece { id })),
        "isolatePiece" => id().map(|id| Process3dCommand::IsolatePiece(isolate_piece::IsolatePiece { id })),
        "showAllPieces" => Ok(Process3dCommand::ShowAllPieces(show_all_pieces::ShowAllPieces {})),
        "renameStep" => Ok(Process3dCommand::RenameStepLabel(rename_step_label::RenameStepLabel { id: required_text(&["id"])?, label: required_text(&["label"])? })),
        "showStateAfterStep" => id().map(|id| Process3dCommand::ShowStateAfterStep(show_state_after_step::ShowStateAfterStep { id })),
        "deleteBranch" => id().map(|id| Process3dCommand::DeleteBranch(delete_branch::DeleteBranch { id })),
        other => Err(process3d_action_fault(other, "not declared by the process app's typed command vocabulary")),
    }
}
