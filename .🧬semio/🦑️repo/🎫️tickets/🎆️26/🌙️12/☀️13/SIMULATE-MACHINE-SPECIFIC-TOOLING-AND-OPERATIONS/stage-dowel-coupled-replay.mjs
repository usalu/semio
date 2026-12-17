import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",tree=root+"🌳tree/",evalp=tree+"🧮️evaluation/🦀️.rs",out=[],read=p=>globalThis.dowelJigPrefix?.get(p)??Bun.file(p).text();
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,"anchor "+a.slice(0,160));return s.replace(a,()=>b)};
async function edit(p,fn){let before=await read(p);out.push([p,before,fn(before)])}
const helpers=await Bun.file(import.meta.dir+"/dowel-replay-helpers.rs").text();
await edit(root+"🦀️.rs",s=>{s=once(s,"pub use evaluation::{","pub use evaluation::{dowel_jig_placement_at,dowel_jig_revision_at,DowelJoint,");return once(s,"pub use semio_s_artifact_process_process3d_machine_planning::{","pub use semio_s_artifact_process_process3d_machine_planning::{dowel_jig_mating,")});
await edit(tree+"🦀️.rs",s=>once(s,"    WallChaserTwinKerf,","    WallChaserTwinKerf,\n    DowelJigMating,"));
await edit(evalp,s=>{
 s=once(s,"    certified_stock: Option<StockMaterial>,","    certified_stock: Option<StockMaterial>,\n    dowel_socket: Option<semio_s_artifact_process_process3d_machine_planning::dowel_pair::SocketCertificate>,");
 s=once(s,"material, curing: None, certified_stock: None,","material, curing: None, certified_stock: None, dowel_socket: None,");
 s=once(s,"fn certified_nail_gun(",helpers+"\nfn certified_nail_gun(");
 s=once(s,"/// 🔗️ Derives the relationship between the retained sheets and the formed sleeve.",`/// 🪵️ Geometric coupling with retained member and socket evidence, without strength claims.
#[derive(Clone,Debug)]
pub struct DowelJoint {
 pub step_id:String,pub first_member:Arc<str>,pub second_member:Arc<str>,pub dowel_member:String,
 pub sockets:[semio_s_artifact_process_process3d_machine_planning::dowel_pair::SocketCertificate;2],
}

`+"/// 🔗️ Derives the relationship between the retained sheets and the formed sleeve.");
 const hasStud=s.includes("fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint], stud: &[StudJoint]) -> bool {");
 if(hasStud)s=once(s,"fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint], stud: &[StudJoint]) -> bool {","fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint], stud: &[StudJoint],dowel:&[DowelJoint]) -> bool {");else s=once(s,"fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint]) -> bool {","fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint],dowel:&[DowelJoint]) -> bool {");
 s=once(s,'        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)','        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)\n        || dowel.iter().any(|joint| member==joint.first_member.as_ref()||member==joint.second_member.as_ref()||member==joint.dowel_member)');
 s=s.replaceAll("&spot_joints,&rivet_joints)","&spot_joints,&rivet_joints,&dowel_joints)").replaceAll("&spot_joints, &rivet_joints)","&spot_joints, &rivet_joints, &dowel_joints)").replaceAll("&tree.spot_joints,&tree.rivet_joints)","&tree.spot_joints,&tree.rivet_joints,&tree.dowel_joints)").replaceAll("&tree.spot_joints, &tree.rivet_joints)","&tree.spot_joints, &tree.rivet_joints, &tree.dowel_joints)");
 if(hasStud){s=s.replaceAll("&stud_joints)","&stud_joints,&dowel_joints)").replaceAll("&tree.stud_joints)","&tree.stud_joints,&tree.dowel_joints)");}
 s=once(s,"    pub rivet_joints: Vec<RivetJoint>,","    pub rivet_joints: Vec<RivetJoint>,\n    pub dowel_joints: Vec<DowelJoint>,");
 s=once(s,"    let mut rivet_joints = Vec::new();","    let mut rivet_joints = Vec::new();\n    let mut dowel_joints = Vec::new();");
 if(hasStud)s=once(s,"failures, machine_tools, spot_joints, rivet_joints, stud_joints })","failures, machine_tools, spot_joints, rivet_joints, stud_joints, dowel_joints })");else s=once(s,"failures, machine_tools, spot_joints, rivet_joints })","failures, machine_tools, spot_joints, rivet_joints, dowel_joints })");
 s=once(s,"ProcessMeasure::NailGunContact { .. }) { 3 }","ProcessMeasure::NailGunContact { .. } | ProcessMeasure::DowelJigMating { .. }) { 3 }");
 s=once(s,"let mut nail_backing: Option<(usize, Arc<str>)> = None;","let mut nail_backing: Option<(usize, Arc<str>)> = None;\n        let mut dowel_secondary: Option<(usize,Arc<str>)> = None;");
 const anchor="            let nailing = (|| {";
 const block=`            let doweling = (|| {
                let ProcessMeasure::DowelJigMating{second_input,..}=&step.measure else{return Ok(None)};
                let second=by_id.get(second_input).copied().filter(|&i|assembly.slots[i].consumer.is_none()).ok_or("dowel second member is not live")?;
                let a=&assembly.slots[input];let b=&assembly.slots[second];
                let first_id=a.member_id.as_ref().ok_or("first dowel member has no physical identity")?;
                let second_id=b.member_id.as_ref().ok_or("second dowel member has no physical identity")?;
                if input==second||first_id==second_id{return Err("dowel members must be distinct")}
                if joined_member(first_id,&spot_joints,&rivet_joints,&dowel_joints)||joined_member(second_id,&spot_joints,&rivet_joints,&dowel_joints){return Err("already joined members cannot be mated individually")}
                let occupied=assembly.slots.iter().enumerate().filter(|(i,slot)|*i!=input&&*i!=second&&slot.consumer.is_none()).map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                let plan=certified_dowel_pair(&a.record,&b.record,first_id,second_id,&step.measure,occupied)?;
                Ok(Some((plan,second,b.signature,Arc::clone(first_id),Arc::clone(second_id))))
            })();
`;
 s=once(s,anchor,block+anchor);
 s=once(s,'            let step_signature = match &nailing { Ok(Some((_,_,_,signature,_)))=>combine(step_signature,*signature), _=>step_signature };','            let step_signature = match &nailing { Ok(Some((_,_,_,signature,_)))=>combine(step_signature,*signature), _=>step_signature };\n            let step_signature = match &doweling {Ok(Some((_,_,signature,_,_)))=>combine(step_signature,*signature),_=>step_signature};');
 s=once(s,'            let validation = validation.and_then(|()| nailing.as_ref().map(|_| ()).map_err(|reason| *reason));','            let validation = validation.and_then(|()| nailing.as_ref().map(|_| ()).map_err(|reason| *reason));\n            let validation = validation.and_then(|()| doweling.as_ref().map(|_| ()).map_err(|reason| *reason));\n            let validation = validation.and_then(|()| {for slot in std::iter::once(input).chain(step.measure.lower_input().and_then(|id|by_id.get(id).copied())){if let Some(member)=assembly.slots[slot].member_id.as_deref(){if dowel_joints.iter().any(|joint: &DowelJoint| member==joint.first_member.as_ref()||member==joint.second_member.as_ref()||member==joint.dowel_member){return Err("dowel-connected members cannot be processed independently")}}}Ok(())});');
 if(hasStud)s=once(s,'let executed = if let Ok(Some(plan))=&stud_plan {','let executed = if let Ok(Some((_,second,_,_,_))) = &doweling {\n                            dowel_pair_result(session.kernel_mut(),&input_record,&assembly.slots[*second].record,&step.measure)\n                        } else if let Ok(Some(plan))=&stud_plan {');else s=once(s,'let executed = if let Ok(Some((plan,nail,backing,_,_))) = &nailing {','let executed = if let Ok(Some((_,second,_,_,_))) = &doweling {\n                            dowel_pair_result(session.kernel_mut(),&input_record,&assembly.slots[*second].record,&step.measure)\n                        } else if let Ok(Some((plan,nail,backing,_,_))) = &nailing {');
 const done='            if result.failure.is_none() {\n                if let Ok(Some((_,_,backing,_,member))) = &nailing {';
 const prepend=`            if result.failure.is_none() {
                if let Ok(Some((_,second,_,first_member,second_member)))=&doweling {
                    let a=result.outputs[0].dowel_socket.as_ref().expect("successful dowel first socket");
                    let b=result.outputs[1].dowel_socket.as_ref().expect("successful dowel second socket");
                    debug_assert!(a.matches(&result.outputs[0].handle)&&b.matches(&result.outputs[1].handle));
                    dowel_joints.push(DowelJoint {step_id:step.id.clone(),first_member:Arc::clone(first_member),second_member:Arc::clone(second_member),dowel_member:piece_id(&step.id,2),sockets:[a.clone(),b.clone()]});
                    dowel_secondary=Some((*second,Arc::clone(second_member)));
                }
            }
`;
 s=once(s,done,prepend+done);
 const failed=s.split("\n").find(line=>line.includes("if state==StepState::Failed")&&line.includes("consumer=None")&&line.includes("ProcessMeasure::NailGunContact"));assert(failed);s=once(s,failed,failed.replace("ProcessMeasure::NailGunContact { .. }","ProcessMeasure::NailGunContact { .. } | ProcessMeasure::DowelJigMating { .. }"));
 s=once(s,"if let Some((backing,_))=&nail_backing { assembly.slots[*backing].consumer=Some(index); }","if let Some((backing,_))=&nail_backing { assembly.slots[*backing].consumer=Some(index); }\n        if let Some((second,_))=&dowel_secondary {assembly.slots[*second].consumer=Some(index);}");
 s=once(s,"| ProcessMeasure::NailGunContact { .. });\n        let input_member","| ProcessMeasure::NailGunContact { .. } | ProcessMeasure::DowelJigMating { .. });\n        let input_member");
 s=once(s,"else if output == 1 && nail_backing.is_some() { nail_backing.as_ref().map(|(_,member)|Arc::clone(member)) }","else if output == 1 && nail_backing.is_some() { nail_backing.as_ref().map(|(_,member)|Arc::clone(member)) } else if output==1 && dowel_secondary.is_some(){dowel_secondary.as_ref().map(|(_,member)|Arc::clone(member))}");
 s=once(s,"        ProcessMeasure::WallChaserTwinKerf { .. } => TreeMeasureKind::WallChaserTwinKerf,","        ProcessMeasure::WallChaserTwinKerf { .. } => TreeMeasureKind::WallChaserTwinKerf,\n        ProcessMeasure::DowelJigMating { .. } => TreeMeasureKind::DowelJigMating,");
 s+=`
/// 🪵️ Admits both live member revisions and their authored mating setup.
pub fn dowel_jig_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::dowel_jig_mating::Plan,BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;
  let ProcessMeasure::DowelJigMating{second_input,..}=measure else{return Err(BrepError::InvalidInput("expected dowel jig mating".into()))};
  let first=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("first dowel member is not live".into()))?;
  let second=tree.leaves().find(|p|p.id==*second_input).ok_or_else(||BrepError::InvalidInput("second dowel member is not live".into()))?;
  let a=first.member_id().ok_or_else(||BrepError::InvalidInput("first dowel member has no identity".into()))?;let b=second.member_id().ok_or_else(||BrepError::InvalidInput("second dowel member has no identity".into()))?;
  if a==b||joined_member(a,&tree.spot_joints,&tree.rivet_joints,&tree.dowel_joints)||joined_member(b,&tree.spot_joints,&tree.rivet_joints,&tree.dowel_joints){return Err(BrepError::InvalidInput("dowel members must be distinct and unjoined".into()))}
  let mut first_record=record_of(preview.replay.kernel(),first.handle.clone(),first.material)?;first_record.certified_stock=first.certified_stock.map(|(m,_)|m);
  let mut second_record=record_of(preview.replay.kernel(),second.handle.clone(),second.material)?;second_record.certified_stock=second.certified_stock.map(|(m,_)|m);
  let occupied=tree.leaves().filter(|p|p.id!=input&&p.id!=*second_input).map(|p|p.bounds);
  certified_dowel_pair(&first_record,&second_record,a,b,measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))
 });preview.replay.retire_unreferenced();result})
}
/// 🔑️ Binds the cursor and both selected live revisions.
pub fn dowel_jig_revision_at(snapshot:&semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot,cursor:Option<usize>,first:&str,measure:&ProcessMeasure)->Option<([u64;2],usize)>{
 let ProcessMeasure::DowelJigMating{second_input,..}=measure else{return None};let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
 let producer=|input:&str|semio_s_artifact_process_process3d_model::snapshot::piece_producer(input).and_then(|(id,_)|scene.steps.iter().position(|s|s.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len());if cursor<producer(first)||cursor<producer(second_input){return None}
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,&scene,Some(cursor)).ok().and_then(|tree|{tree.require_no_failure().ok()?;let a=tree.leaves().find(|p|p.id==first)?;let b=tree.leaves().find(|p|p.id==*second_input)?;if a.member_id()?==b.member_id()?||a.certified_stock.is_none()||b.certified_stock.is_none(){return None}Some(([a.signature,b.signature],cursor))});preview.replay.retire_unreferenced();result})
}
`;
 if(hasStud){s=s.replaceAll("joined_member(first_id,&spot_joints,&rivet_joints,&dowel_joints)","joined_member(first_id,&spot_joints,&rivet_joints,&stud_joints,&dowel_joints)").replaceAll("joined_member(second_id,&spot_joints,&rivet_joints,&dowel_joints)","joined_member(second_id,&spot_joints,&rivet_joints,&stud_joints,&dowel_joints)").replaceAll("joined_member(a,&tree.spot_joints,&tree.rivet_joints,&tree.dowel_joints)","joined_member(a,&tree.spot_joints,&tree.rivet_joints,&tree.stud_joints,&tree.dowel_joints)").replaceAll("joined_member(b,&tree.spot_joints,&tree.rivet_joints,&tree.dowel_joints)","joined_member(b,&tree.spot_joints,&tree.rivet_joints,&tree.stud_joints,&tree.dowel_joints)");}
 return s;
});
for(const[p,,s]of out){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export const plannedEdits=out;console.log("Dowel dual-member replay and mechanical coupling staged.");
