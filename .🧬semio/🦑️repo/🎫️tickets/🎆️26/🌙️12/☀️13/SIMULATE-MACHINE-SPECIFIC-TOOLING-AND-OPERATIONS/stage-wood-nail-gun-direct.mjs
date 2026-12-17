import assert from "node:assert/strict";import {commands} from "./stage-wood-nail-gun-editor-commands.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.woodNailGunPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
 const a="        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive { .. })";
 const line=s.split("\n").find(x=>x.startsWith(a));assert(line);
 s=once(s,line,'        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.nail-gun.fixture-required"),if ctx.labels().is_de(){"Unterlage, Auflagen und Auslösung angeben."}else{"Specify backing, fixtures and trigger."}));}\n'+line);
 return once(s,"/// 🔩️ Commits a certified piloted screw gun",commands+"\n/// 🔩️ Commits a certified piloted screw gun");
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{const a="            if matches!(step.measure, ProcessMeasure::ScrewGunDrive { .. }) { return None; }";return once(s,a,a+"\n            if matches!(step.measure, ProcessMeasure::NailGunContact { .. }) { return None; }")});
await edit("🦀️.rs",s=>{
 s=once(s,"add_screw_gun_drive, arm_screw_gun_drive,","add_nail_gun_contact, arm_nail_gun_contact, add_screw_gun_drive, arm_screw_gun_drive,");
 let a='        "addScrewGunDrive" as "add-screw-gun-drive" => add_screw_gun_drive::AddScrewGunDrive,';
 s=once(s,a,'        "addNailGunContact" as "add-nail-gun-contact" => add_nail_gun_contact::AddNailGunContact,\n        "armNailGunContact" as "arm-nail-gun-contact" => arm_nail_gun_contact::ArmNailGunContact,\n'+a);
 a='            "addScrewGunDrive" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),';
 s=once(s,a,'            "addNailGunContact" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n            "armNailGunContact" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n'+a);
 a='            .mutation_command("addScrewGunDrive",';const line=s.split("\n").find(x=>x.startsWith(a));assert(line);
 s=once(s,line,'            .mutation_command("addNailGunContact", LocalizedLabel::native("Drive Contact Nail", "Kontaktnagel setzen"), "document")\n            .action_with(ActionDefinition::new("armNailGunContact", LocalizedLabel::native("Set Backing and Nail Gun Fixtures", "Unterlage und Naglerauflagen setzen"), ActionKind::View, "placement"))\n'+line);
 const vecs=[["tableMin","Table Minimum","Tischminimum"],["tableMax","Table Maximum","Tischmaximum"],["clampMin","Clamp Minimum","Spannminimum"],["clampMax","Clamp Maximum","Spannmaximum"]].map(([k,en,de])=>'ActionArgDef::vector("'+k+'",LocalizedLabel::native("'+en+'","'+de+'"),3).required()');
 const common=['ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required()','ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required()','ActionArgDef::text("backingInput",LocalizedLabel::native("Backing Revision","Unterlagenrevision")).required()',...vecs,'ActionArgDef::toggle("contactDepressed",LocalizedLabel::native("Contact Depressed","Kontaktsicherung gedrückt")).required()','ActionArgDef::toggle("triggerIntent",LocalizedLabel::native("Trigger Requested","Auslösung angefordert")).required()'];
 a='            .command_args("addScrewGunDrive",';const args=s.split("\n").find(x=>x.startsWith(a));assert(args);
 const line1='            .command_args("addNailGunContact", vec!['+[...common,'ActionArgDef::vector("position",LocalizedLabel::native("Board Top Station","Position auf dem Brett"),3).required()'].join(",")+'])';
 const line2='            .action_args("armNailGunContact", vec!['+common.join(",")+'])';
 return once(s,args,line1+"\n"+line2+"\n"+args);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
 const a='            "addScrewGunDrive" => {';
 const block=`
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
`;
 s=once(s,a,block+a);return once(s,'| "armScrewGunDrive"','| "armNailGunContact" | "armScrewGunDrive"');
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
 let a='    "addScrewGunDrive",';s=once(s,a,'    "addNailGunContact",\n    "armNailGunContact",\n'+a);
 a='        semio_plugin::ArtifactToolPublicationContract { tool_id: "addScrewGunDrive", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },';
 s=once(s,a,'        semio_plugin::ArtifactToolPublicationContract { tool_id: "addNailGunContact", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },\n'+a);
 a='        semio_plugin::ArtifactToolPublicationContract { tool_id: "armScrewGunDrive", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },';
 return once(s,a,'        semio_plugin::ArtifactToolPublicationContract { tool_id: "armNailGunContact", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },\n'+a);
});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Nail direct and arm commands staged.");
