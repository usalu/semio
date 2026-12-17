import assert from 'node:assert/strict';import {readFile} from 'node:fs/promises';import {resolve} from 'node:path';
const base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/',tree=base+'🌳tree/',evalp=tree+'🧮️evaluation/🦀️.rs',prefix=globalThis.gluePressPrefix,out=[];const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};async function edit(p,f){let s=prefix?.get(p)??await readFile(p,'utf8');out.push([p,s,f(s)])};let helper=await readFile(import.meta.dir+'/wood-glue-press-replay-helper.rs','utf8'),placement=await readFile(import.meta.dir+'/wood-glue-press-placement.rs','utf8');
await edit(base+'🦀️.rs',s=>once(s,'pub use evaluation::{','pub use evaluation::{GluePressJoint,glue_press_placement_at,glue_press_revision_at,'));
await edit(tree+'🦀️.rs',s=>once(s,'    WallChaserTwinKerf,','    WallChaserTwinKerf,\n    GluePressLamination,'));
await edit(evalp,s=>{
 s=once(s,'fn certified_nail_gun(',helper+'\nfn certified_nail_gun(');
 s=once(s,'/// 🔗️ Derives the relationship between the retained sheets and the formed sleeve.',`/// 🪵️ Exact geometric adhesive layer connecting two retained timber members, without a bond strength claim.
#[derive(Clone,Debug)]
pub struct GluePressJoint {pub step_id:String,pub upper_member:Arc<str>,pub lower_member:Arc<str>,pub bounds:[[f64;3];2],pub volume:f64,pub clamp_seconds:f64}

`+'/// 🔗️ Derives the relationship between the retained sheets and the formed sleeve.');
 s=once(s,'fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint]) -> bool {','fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint], glue:&[GluePressJoint]) -> bool {');
 s=once(s,'        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)','        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)\n        || glue.iter().any(|joint|member==joint.upper_member.as_ref()||member==joint.lower_member.as_ref())');
 s=s.replaceAll('&spot_joints,&rivet_joints)','&spot_joints,&rivet_joints,&glue_joints)').replaceAll('&spot_joints, &rivet_joints)','&spot_joints, &rivet_joints, &glue_joints)').replaceAll('&tree.spot_joints,&tree.rivet_joints)','&tree.spot_joints,&tree.rivet_joints,&tree.glue_joints)').replaceAll('&tree.spot_joints, &tree.rivet_joints)','&tree.spot_joints, &tree.rivet_joints, &tree.glue_joints)');
 s=once(s,'    pub rivet_joints: Vec<RivetJoint>,','    pub rivet_joints: Vec<RivetJoint>,\n    pub glue_joints: Vec<GluePressJoint>,');s=once(s,'    let mut rivet_joints = Vec::new();','    let mut rivet_joints = Vec::new();\n    let mut glue_joints = Vec::new();');s=once(s,'failures, machine_tools, spot_joints, rivet_joints })','failures, machine_tools, spot_joints, rivet_joints, glue_joints })');
 s=once(s,'ProcessMeasure::ScrewGunDrive { .. }) { 2 }','ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::GluePressLamination { .. }) { 2 }');
 s=once(s,'let mut nail_backing: Option<(usize, Arc<str>)> = None;','let mut nail_backing: Option<(usize, Arc<str>)> = None;\n        let mut glue_lower: Option<(usize,Arc<str>)> = None;');
 let block=`            let gluing = (|| {
                let ProcessMeasure::GluePressLamination{lower_input,..}=&step.measure else{return Ok(None)};
                if lower_input.trim().is_empty(){return Err("glue lower input required")};
                let lower=by_id.get(lower_input).copied().filter(|&i|assembly.slots[i].consumer.is_none()).ok_or("glue lower member is not live")?;
                let upper=&assembly.slots[input];let below=&assembly.slots[lower];
                let a=upper.member_id.as_ref().ok_or("glue upper member has no physical identity")?;let b=below.member_id.as_ref().ok_or("glue lower member has no physical identity")?;
                if input==lower||a==b{return Err("glue members must be distinct")};
                if joined_member(a,&spot_joints,&rivet_joints,&glue_joints)||joined_member(b,&spot_joints,&rivet_joints,&glue_joints){return Err("joined members cannot be glued individually")};
                let occupied=assembly.slots.iter().enumerate().filter(|(i,slot)|*i!=input&&*i!=lower&&slot.consumer.is_none()).map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                let plan=certified_glue_press(&upper.record,&below.record,a,b,&step.measure,occupied)?;
                Ok(Some((plan,lower,below.signature,Arc::clone(a),Arc::clone(b))))
            })();
`;s=once(s,'            let nailing = (|| {',block+'            let nailing = (|| {');
 let anchor='            let step_signature = match &nailing { Ok(Some((_,_,_,signature,_)))=>combine(step_signature,*signature), _=>step_signature };';s=once(s,anchor,anchor+'\n            let step_signature=match &gluing {Ok(Some((_,_,signature,_,_)))=>combine(step_signature,*signature),_=>step_signature};');
 anchor='            let validation = validation.and_then(|()| nailing.as_ref().map(|_| ()).map_err(|reason| *reason));';s=once(s,anchor,anchor+'\n            let validation=validation.and_then(|()|gluing.as_ref().map(|_|()).map_err(|reason|*reason));\n            let validation=validation.and_then(|()|{for slot in std::iter::once(input).chain(step.measure.lower_input().and_then(|id|by_id.get(id).copied())){if let Some(member)=assembly.slots[slot].member_id.as_deref(){if glue_joints.iter().any(|joint:&GluePressJoint|member==joint.upper_member.as_ref()||member==joint.lower_member.as_ref()){return Err("glued members cannot be processed independently")}}}Ok(())});');
 anchor='let executed = if let Ok(Some((plan,nail,backing,_,_))) = &nailing {';s=once(s,anchor,'let executed = if let Ok(Some((_,lower,_,_,_)))=&gluing {\n                            Ok(StepResult{outputs:vec![input_record.clone(),assembly.slots[*lower].record.clone()],component:None,failure:None})\n                        } else if let Ok(Some((plan,nail,backing,_,_))) = &nailing {');
 anchor='            if result.failure.is_none() {\n                if let Ok(Some((_,_,backing,_,member))) = &nailing {';s=once(s,anchor,`            if result.failure.is_none() {if let Ok(Some((plan,lower,_,upper_member,lower_member)))=&gluing {
                glue_joints.push(GluePressJoint{step_id:step.id.clone(),upper_member:Arc::clone(upper_member),lower_member:Arc::clone(lower_member),bounds:plan.glue,volume:plan.adhesive_volume,clamp_seconds:plan.clamp_seconds});
                glue_lower=Some((*lower,Arc::clone(lower_member)));
            }}
`+anchor);
 let failed=s.split('\n').find(x=>x.includes('if state==StepState::Failed')&&x.includes('ProcessMeasure::NailGunContact'));assert(failed);s=once(s,failed,failed.replace('ProcessMeasure::NailGunContact { .. }','ProcessMeasure::NailGunContact { .. } | ProcessMeasure::GluePressLamination { .. }'));
 anchor='if let Some((backing,_))=&nail_backing { assembly.slots[*backing].consumer=Some(index); }';s=once(s,anchor,anchor+'\n        if let Some((lower,_))=&glue_lower {assembly.slots[*lower].consumer=Some(index);}');
 anchor='| ProcessMeasure::NailGunContact { .. });\n        let input_member';s=once(s,anchor,'| ProcessMeasure::NailGunContact { .. } | ProcessMeasure::GluePressLamination { .. });\n        let input_member');
 anchor='else if output == 1 && nail_backing.is_some() { nail_backing.as_ref().map(|(_,member)|Arc::clone(member)) }';s=once(s,anchor,anchor+' else if output==1 && glue_lower.is_some(){glue_lower.as_ref().map(|(_,member)|Arc::clone(member))}');
 anchor='        ProcessMeasure::WallChaserTwinKerf { .. } => TreeMeasureKind::WallChaserTwinKerf,';s=once(s,anchor,anchor+'\n        ProcessMeasure::GluePressLamination { .. } => TreeMeasureKind::GluePressLamination,');return s+'\n'+placement;
});
for(const[p,,s]of out){assert(Buffer.byteLength(resolve(p))<=256,p);let r=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT,'--edition','2024','--config','skip_children=true','--emit','stdout'],{stdin:Buffer.from(s),stdout:'ignore',stderr:'pipe'});assert.equal(r.exitCode,0,p+' '+r.stderr.toString())}export{out as plannedEdits};console.log('Glue Press two-member atomic replay staged.');