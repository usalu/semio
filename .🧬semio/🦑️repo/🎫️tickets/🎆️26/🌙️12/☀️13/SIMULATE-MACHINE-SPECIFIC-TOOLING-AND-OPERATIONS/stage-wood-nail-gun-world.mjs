import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.woodNailGunPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🫧️transient/👆️placement/🦀️.rs",s=>{
 s=once(s,"    screw_gun_fixture: Option<[[[f64;3];2];2]>,","    nail_fixture: Option<[[[f64;3];2];2]>,\n    nail_board: Option<String>,\n    nail_backing: Option<String>,\n    nail_signature: Option<String>,\n    screw_gun_fixture: Option<[[[f64;3];2];2]>,");
 s=once(s,"screw_gun_fixture, screw_gun_member, screw_gun_signature,","nail_fixture, nail_board, nail_backing, nail_signature, screw_gun_fixture, screw_gun_member, screw_gun_signature,");
 s=once(s,"screw_gun_fixture: Option<[[[f64;3];2];2]>, screw_gun_member: Option<String>","nail_fixture: Option<[[[f64;3];2];2]>, nail_board: Option<String>, nail_backing: Option<String>, nail_signature: Option<String>, screw_gun_fixture: Option<[[[f64;3];2];2]>, screw_gun_member: Option<String>");
 const helper=`
    pub(super) fn nail_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<(&str,&[[[f64;3];2];2])> {
      if ids.len()!=1||self.nail_board.as_deref()!=ids.first().map(String::as_str){return None}
      let board=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let backing=self.nail_backing.as_deref()?;
      let (a,at)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&board)?;
      let (b,bt)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,backing)?;
      if at!=bt{return None}let (machine,capability)=self.capability()?;
      let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;
      let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=self.nail_fixture.as_ref()?;
      if self.nail_signature.as_deref()!=Some(format!("{a}:{b}:{at}:{board}:{backing}:{settings:?}:{fixture:?}:true:true").as_str()){return None}
      Some((backing,fixture))
    }
`;
 s=once(s,"    pub(super) fn screw_gun_fixture_for(",helper+"    pub(super) fn screw_gun_fixture_for(");
 let marker=" | Process3dCommand::ArmScrewGunDrive(_)";assert.equal(s.split(marker).length,3);s=s.replaceAll(marker," | Process3dCommand::ArmNailGunContact(_)"+marker);
 const arm=`
            Process3dCommand::ArmNailGunContact(target) => {
                let candidate=(|| {
                    if !target.contact_depressed||!target.trigger_intent||target.backing_input.is_empty()||
                        !target.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])) {return None}
                    let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                    if ids.len()!=1{return None}
                    let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                    if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact{..}){return None}
                    let board=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                    if board==target.backing_input{return None}
                    let (a,at)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&board)?;
                    let (b,bt)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&target.backing_input)?;
                    if at!=bt{return None}
                    let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);
                    Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),nail_fixture:Some(target.fixture),nail_board:Some(ids[0].clone()),nail_backing:Some(target.backing_input.clone()),nail_signature:Some(format!("{a}:{b}:{at}:{board}:{}:{settings:?}:{:?}:true:true",target.backing_input,target.fixture)),..Default::default()})
                })();
                candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.nail_fixture=None;cleared.nail_board=None;cleared.nail_backing=None;cleared.nail_signature=None;cleared})
            }
`;
 return once(s,"            Process3dCommand::ArmScrewGunDrive(target) => {",arm+"            Process3dCommand::ArmScrewGunDrive(target) => {");
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
 const a="            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive { .. })) {";
 const b=`
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact { .. })) {
                let Some((backing,fixture))=hover.nail_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_nail_gun_contact::AddNailGunContact{machine_id:machine.into(),capability_id:capability.into(),backing_input:backing.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],clamp_min:fixture[1][0],clamp_max:fixture[1][1],contact_depressed:true,trigger_intent:true};
                let Ok(mut emit)=step::add_nail_gun_contact::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
`;
 return once(s,a,b+a);
});
export const plannedEdits=out;
assert(!Bun.argv.includes("--apply"));
console.log("Nail board/backing fixture arm and pointer commit staged.");
