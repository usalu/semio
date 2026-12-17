import assert from "node:assert/strict";import {commands} from "./stage-stud-welder-axial-editor-command.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.studWelderPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
 const a="        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive { .. })";const line=s.split("\n").find(x=>x.startsWith(a));assert(line);
 const readonly=" | ProcessMeasure::FloorSawCrosscut { .. }";s=once(s,readonly," | ProcessMeasure::StudWelderAxial { .. }"+readonly);
 s=once(s,line,'        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::StudWelderAxial { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.stud-welder.fixture-required"),if ctx.labels().is_de(){"Kontakt, Oberfläche und Aufspannung angeben."}else{"Specify contact, surface and fixture."}));}\n'+line);
 let clip=s.split("\n").find(x=>x.includes("Floor saw")&&x.includes("ClipboardError"));assert(clip);s=once(s,clip,clip+'\n        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::StudWelderAxial { .. })) {return Err(ClipboardError::ParseFailed("Stud welding requires a new steel contact and fixture".into()));}');
 return once(s,"/// 🔩️ Commits a certified piloted screw gun",commands+"\n/// 🔩️ Commits a certified piloted screw gun");
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{const a="            if matches!(step.measure, ProcessMeasure::ScrewGunDrive { .. }) { return None; }";return once(s,a,a+"\n            if matches!(step.measure, ProcessMeasure::StudWelderAxial { .. }) { return None; }")});
await edit("🦀️.rs",s=>{
 s=once(s,"add_screw_gun_drive, arm_screw_gun_drive,","add_stud_welder_axial, arm_stud_welder_axial, add_screw_gun_drive, arm_screw_gun_drive,");
 let a='        "addScrewGunDrive" as "add-screw-gun-drive" => add_screw_gun_drive::AddScrewGunDrive,';
 s=once(s,a,'        "addStudWelderAxial" as "add-stud-welder-axial" => add_stud_welder_axial::AddStudWelderAxial,\n        "armStudWelderAxial" as "arm-stud-welder-axial" => arm_stud_welder_axial::ArmStudWelderAxial,\n'+a);
 a='            "addScrewGunDrive" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),';
 s=once(s,a,'            "addStudWelderAxial" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n            "armStudWelderAxial" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n'+a);
 let line=s.split("\n").find(x=>x.includes('.action_with(ActionDefinition::new("armScrewGunDrive"'));assert(line);
 s=once(s,line,line+'\n            .mutation_command("addStudWelderAxial", LocalizedLabel::native("Weld Steel Stud", "Stahlbolzen schweißen"), "document")\n            .action_with(ActionDefinition::new("armStudWelderAxial", LocalizedLabel::native("Set Stud Welding Fixture", "Bolzenschweißvorrichtung setzen"), ActionKind::View, "placement"))');
 const common=['ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required()','ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required()',...([["tableMin","Table Minimum","Tischminimum"],["tableMax","Table Maximum","Tischmaximum"],["clampMin","Clamp Minimum","Spannminimum"],["clampMax","Clamp Maximum","Spannmaximum"]].map(([k,en,de])=>'ActionArgDef::vector("'+k+'",LocalizedLabel::native("'+en+'","'+de+'"),3).required()')),'ActionArgDef::toggle("contactConfirmed",LocalizedLabel::native("Contact Confirmed","Kontakt bestätigt")).required()','ActionArgDef::toggle("cleanSurfaceConfirmed",LocalizedLabel::native("Clean Surface Confirmed","Saubere Oberfläche bestätigt")).required()','ActionArgDef::toggle("clampConfirmed",LocalizedLabel::native("Clamp Confirmed","Spannung bestätigt")).required()'];
 line=s.split("\n").find(x=>x.includes('.action_args("armScrewGunDrive"'));assert(line);
 return once(s,line,line+'\n            .command_args("addStudWelderAxial", vec!['+[...common,'ActionArgDef::vector("position",LocalizedLabel::native("Steel Top Position","Position auf Stahl"),3).required()'].join(",")+'])\n            .action_args("armStudWelderAxial", vec!['+common.join(",")+'])');
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
 const a='            "addScrewGunDrive" => {';
 const block=`
            "addStudWelderAxial" | "armStudWelderAxial" => {
                let arm=action=="armStudWelderAxial";
                let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
                let fixture=[point("tableMin"),point("tableMax"),point("clampMin"),point("clampMax")];
                let witness=|key:&str|field(key).and_then(DslValue::as_bool).unwrap_or(false);
                let machine_id=if arm{string_field("machineId").unwrap_or_default()}else{required_text(&["machineId"])?};
                let capability_id=if arm{string_field("capabilityId").unwrap_or_default()}else{required_text(&["capabilityId"])?};
                if arm{
                    let valid=fixture.iter().all(Option::is_some);
                    Ok(Process3dCommand::ArmStudWelderAxial(arm_stud_welder_axial::ArmStudWelderAxial{machine_id,capability_id,fixture:[[fixture[0].unwrap_or([0.0;3]),fixture[1].unwrap_or([0.0;3])],[fixture[2].unwrap_or([0.0;3]),fixture[3].unwrap_or([0.0;3])]],contact_confirmed:valid&&witness("contactConfirmed"),clean_surface_confirmed:witness("cleanSurfaceConfirmed"),clamp_confirmed:witness("clampConfirmed")}))
                }else{
                    let [Some(table_min),Some(table_max),Some(clamp_min),Some(clamp_max)]=fixture else{return Err(process3d_action_fault(action,"requires finite table and clamp corners"))};
                    if !witness("contactConfirmed")||!witness("cleanSurfaceConfirmed")||!witness("clampConfirmed"){return Err(process3d_action_fault(action,"requires contact, clean surface and clamp witnesses"))}
                    Ok(Process3dCommand::AddStudWelderAxial(add_stud_welder_axial::AddStudWelderAxial{machine_id,capability_id,position:position()?,table_min,table_max,clamp_min,clamp_max,contact_confirmed:true,clean_surface_confirmed:true,clamp_confirmed:true}))
                }
            }
`;
 s=once(s,a,block+a);return once(s,'| "armScrewGunDrive"','| "armStudWelderAxial" | "armScrewGunDrive"');
});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Stud Welder direct commands, localized actions and strict witness decoding staged.");
