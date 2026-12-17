import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.studWelderPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🫧️transient/👆️placement/🦀️.rs",s=>{
 s=once(s,"    screw_gun_fixture: Option<[[[f64;3];2];2]>,","    stud_fixture: Option<[[[f64;3];2];2]>,\n    stud_member: Option<String>,\n    stud_signature: Option<String>,\n    screw_gun_fixture: Option<[[[f64;3];2];2]>,");
 s=once(s,"screw_gun_fixture, screw_gun_member, screw_gun_signature,","stud_fixture, stud_member, stud_signature, screw_gun_fixture, screw_gun_member, screw_gun_signature,");
 const helper=`
    pub(super) fn stud_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;3];2];2]> {
      let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.stud_member.as_deref()!=ids.first().map(String::as_str){return None}
      let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);
      let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&source)?;
      let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;
      let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.stud_fixture.as_ref()?;
      if fixtures.stud_signature.as_deref()!=Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:true:true:true").as_str()){return None}Some(fixture)
    }
`;
 s=once(s,"    pub(super) fn screw_gun_fixture_for(",helper+"    pub(super) fn screw_gun_fixture_for(");
 let a=" | Process3dCommand::ArmScrewGunDrive(_)";assert.equal(s.split(a).length,3);s=s.replaceAll(a," | Process3dCommand::ArmStudWelderAxial(_)"+a);
 const arm=`
            Process3dCommand::ArmStudWelderAxial(target) => {
              let candidate=(||{
                let fixture=target.fixture;
                if !target.contact_confirmed||!target.clean_surface_confirmed||!target.clamp_confirmed||!fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])){return None}
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}
                let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::StudWelderAxial{..}){return None}
                let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&source)?;
                let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);
                Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{stud_fixture:Some(fixture),stud_member:Some(ids[0].clone()),stud_signature:Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:true:true:true")),..Default::default()})),..Default::default()})
              })();
              candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }
`;
 return once(s,"            Process3dCommand::ArmScrewGunDrive(target) => {",arm+"            Process3dCommand::ArmScrewGunDrive(target) => {");
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
 let a='    "addScrewGunDrive",';s=once(s,a,'    "addStudWelderAxial",\n    "armStudWelderAxial",\n'+a);
 a=s.split("\n").find(x=>x.includes('tool_id: "armScrewGunDrive"'));s=once(s,a,a+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armStudWelderAxial", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "addStudWelderAxial", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },');
 a=s.split("\n").find(x=>x.includes("MeasureRecipe::ScrewGunDrive")&&x.includes("find_capability"));
 const b=`
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::StudWelderAxial { .. })) {
                let Some(fixture)=hover.stud_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_stud_welder_axial::AddStudWelderAxial{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],clamp_min:fixture[1][0],clamp_max:fixture[1][1],contact_confirmed:true,clean_surface_confirmed:true,clamp_confirmed:true};
                let Ok(mut emit)=step::add_stud_welder_axial::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
`;return once(s,a,b+a);
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{let a=s.split("\n").find(x=>x.includes("FloorSawCrosscut")&&x.includes("return None"));return once(s,a,a+"\n            if matches!(step.measure,ProcessMeasure::StudWelderAxial { .. }) {return None;}")});
await edit("🪟️editor-impl/🦀️.rs",s=>{s=once(s,'| "armScrewGunDrive"','| "armStudWelderAxial" | "armScrewGunDrive"');const call=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));return once(s,call,call.replace("view_state.locale","hover.stud_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"))});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{let doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;for(const k of ["studFixture","studMember","studSignature"])assert(!Object.hasOwn(fields,k),k);fields.studFixture={anyOf:[{type:'null'},{type:'array',minItems:2,maxItems:2,items:{$ref:'#/$defs/Span3'}}]};fields.studMember={type:['string','null']};fields.studSignature={type:['string','null']};assert.equal(doc.$defs.PlacementFixtures.additionalProperties,false);return JSON.stringify(doc,null,2)+'\n'});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Stud Welder bound arm and pointer commit staged.");
