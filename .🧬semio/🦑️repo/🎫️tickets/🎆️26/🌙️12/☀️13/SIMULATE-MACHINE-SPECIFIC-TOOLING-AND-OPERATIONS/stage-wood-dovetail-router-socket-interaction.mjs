import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let p=root+part,b=globalThis.dovetailRouterPrefix?.get(p)??await Bun.file(p).text();edits.push([p,b,fn(b)])}
await edit("🫧️transient/👆️placement/🦀️.rs",s=>{
 s=once(s,"    screw_gun_fixture: Option<[[[f64;3];2];2]>,","    dovetail_fixture: Option<[[[f64;3];2];5]>,\n    dovetail_feed: Option<f64>,\n    dovetail_entry: Option<f64>,\n    dovetail_lift: Option<f64>,\n    dovetail_bottom: Option<f64>,\n    dovetail_member: Option<String>,\n    dovetail_signature: Option<String>,\n    screw_gun_fixture: Option<[[[f64;3];2];2]>,");
 s=once(s,"screw_gun_fixture, screw_gun_member, screw_gun_signature,","dovetail_fixture, dovetail_feed, dovetail_entry, dovetail_lift, dovetail_bottom, dovetail_member, dovetail_signature, screw_gun_fixture, screw_gun_member, screw_gun_signature,");
 const helper=`
    pub(super) fn dovetail_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<(&[[[f64;3];2];5],f64,f64,f64,f64)>{
      let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.dovetail_member.as_deref()!=ids.first().map(String::as_str){return None}
      let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);
      let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&source)?;
      let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;
      let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.dovetail_fixture.as_ref()?;let feed=fixtures.dovetail_feed?;let entry=fixtures.dovetail_entry?;let lift=fixtures.dovetail_lift?;let bottom=fixtures.dovetail_bottom?;
      if fixtures.dovetail_signature.as_deref()!=Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:{feed}:{entry}:{lift}:{bottom}").as_str()){return None}Some((fixture,feed,entry,lift,bottom))
    }
`;
 s=once(s,"    pub(super) fn screw_gun_fixture_for(",helper+"    pub(super) fn screw_gun_fixture_for(");
 let a=" | Process3dCommand::ArmScrewGunDrive(_)";assert.equal(s.split(a).length,3);s=s.replaceAll(a," | Process3dCommand::ArmDovetailRouterSocket(_)"+a);
 const arm=`
            Process3dCommand::ArmDovetailRouterSocket(target) => {
              let candidate=(||{
                let fixture=*target.fixture;let feed=target.feed;let entry=target.entry_offset;let lift=target.lift_offset;let bottom=target.body_bottom;
                if !feed.is_finite()||feed<=0.0||![entry,lift,bottom].into_iter().all(f64::is_finite)||!target.clamped||!target.jig_registered||!target.exit_retraced||!fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])){return None}
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}
                let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DovetailRouterSocket{..}){return None}
                let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&source)?;
                let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);
                Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{dovetail_fixture:Some(fixture),dovetail_feed:Some(feed),dovetail_entry:Some(entry),dovetail_lift:Some(lift),dovetail_bottom:Some(bottom),dovetail_member:Some(ids[0].clone()),dovetail_signature:Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:{feed}:{entry}:{lift}:{bottom}")),..Default::default()})),..Default::default()})
              })();
              candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }
`;
 return once(s,"            Process3dCommand::ArmScrewGunDrive(target) => {",arm+"            Process3dCommand::ArmScrewGunDrive(target) => {");
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
 let a='    "addScrewGunDrive",';s=once(s,a,'    "addDovetailRouterSocket",\n    "armDovetailRouterSocket",\n'+a);
 a=s.split("\n").find(x=>x.includes('tool_id: "armScrewGunDrive"'));s=once(s,a,a+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armDovetailRouterSocket", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "addDovetailRouterSocket", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },');
 a=s.split("\n").find(x=>x.includes("MeasureRecipe::ScrewGunDrive")&&x.includes("find_capability"));
 const b=`
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DovetailRouterSocket { .. })) {
                let Some((fixture,feed,entry,lift,bottom))=hover.dovetail_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_dovetail_router_socket::AddDovetailRouterSocket{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,feed,entry_offset:entry,lift_offset:lift,body_bottom:bottom,clamped:true,jig_registered:true,exit_retraced:true,fixture:Box::new(*fixture)};
                let Ok(mut emit)=step::add_dovetail_router_socket::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
`;return once(s,a,b+a);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{const call=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));return once(s,call,call.replace("view_state.locale","hover.dovetail_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"))});
export const plannedEdits=edits;console.log("Dovetail exact member and fixture bound pointer stage prepared.");
