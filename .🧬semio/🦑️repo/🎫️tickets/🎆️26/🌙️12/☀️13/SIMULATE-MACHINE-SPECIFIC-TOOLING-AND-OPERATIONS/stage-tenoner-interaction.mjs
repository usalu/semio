import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let p=root+part,b=globalThis.tenonerCenteredPrefix?.get(p)??await Bun.file(p).text();edits.push([p,b,fn(b)])}
await edit("🫧️transient/👆️placement/🦀️.rs",s=>{
 s=once(s,"    screw_gun_fixture: Option<[[[f64;3];2];2]>,","    tenoner_fixture: Option<[[[f64;3];2];8]>,\n    tenoner_feed: Option<f64>,\n    tenoner_member: Option<String>,\n    tenoner_signature: Option<String>,\n    screw_gun_fixture: Option<[[[f64;3];2];2]>,");
 s=once(s,"screw_gun_fixture, screw_gun_member, screw_gun_signature,","tenoner_fixture, tenoner_feed, tenoner_member, tenoner_signature, screw_gun_fixture, screw_gun_member, screw_gun_signature,");
 const helper=`
    pub(super) fn tenoner_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<(&[[[f64;3];2];8],f64)>{
      let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.tenoner_member.as_deref()!=ids.first().map(String::as_str){return None}
      let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);
      let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&source)?;
      let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;
      let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.tenoner_fixture.as_ref()?;let feed=fixtures.tenoner_feed?;
      if fixtures.tenoner_signature.as_deref()!=Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:{feed}").as_str()){return None}Some((fixture,feed))
    }
`;
 s=once(s,"    pub(super) fn screw_gun_fixture_for(",helper+"    pub(super) fn screw_gun_fixture_for(");
 let a=" | Process3dCommand::ArmScrewGunDrive(_)";assert.equal(s.split(a).length,3);s=s.replaceAll(a," | Process3dCommand::ArmTenonerCentered(_)"+a);
 const arm=`
            Process3dCommand::ArmTenonerCentered(target) => {
              let candidate=(||{
                let fixture=*target.fixture;let feed=target.feed;
                if !feed.is_finite()||feed<=0.0||!fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])){return None}
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}
                let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TenonerCentered{..}){return None}
                let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&source)?;
                let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);
                Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{tenoner_fixture:Some(fixture),tenoner_feed:Some(feed),tenoner_member:Some(ids[0].clone()),tenoner_signature:Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:{feed}")),..Default::default()})),..Default::default()})
              })();
              candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }
`;
 return once(s,"            Process3dCommand::ArmScrewGunDrive(target) => {",arm+"            Process3dCommand::ArmScrewGunDrive(target) => {");
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
 let a='    "addScrewGunDrive",';s=once(s,a,'    "addTenonerCentered",\n    "armTenonerCentered",\n'+a);
 a=s.split("\n").find(x=>x.includes('tool_id: "armScrewGunDrive"'));s=once(s,a,a+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armTenonerCentered", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "addTenonerCentered", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },');
 a=s.split("\n").find(x=>x.includes("MeasureRecipe::ScrewGunDrive")&&x.includes("find_capability"));
 const b=`
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TenonerCentered { .. })) {
                let Some((fixture,feed))=hover.tenoner_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_tenoner_centered::AddTenonerCentered{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,feed,fixture:Box::new(*fixture)};
                let Ok(mut emit)=step::add_tenoner_centered::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
`;return once(s,a,b+a);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{const call=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));return once(s,call,call.replace("view_state.locale","hover.tenoner_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"))});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{let doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;for(const k of ["tenonerFixture","tenonerMember","tenonerSignature","tenonerFeed"])assert(!Object.hasOwn(fields,k),k);fields.tenonerFixture={anyOf:[{type:'null'},{type:'array',minItems:8,maxItems:8,items:{$ref:'#/$defs/Span3'}}]};fields.tenonerMember={type:['string','null']};fields.tenonerSignature={type:['string','null']};fields.tenonerFeed={type:['number','null']};assert.equal(doc.$defs.PlacementFixtures.additionalProperties,false);return JSON.stringify(doc,null,2)+'\n'});
export const plannedEdits=edits;console.log("Tenoner exact member and fixture bound pointer stage prepared.");
