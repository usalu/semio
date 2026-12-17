import assert from "node:assert/strict";
import { readFile as disk } from "node:fs/promises";
import { helpers } from "./stage-wood-nail-gun-replay-adapter.mjs";
const path="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌳tree/🧮️evaluation/🦀️.rs";
const before=await (globalThis.woodNailGunPrefix?.get(path)??disk(path,"utf8"));
let s=before;
function once(a,b) { assert.equal(s.split(a).length,2,"missing or ambiguous anchor: "+a.slice(0,100)); s=s.replace(a,b); }
once("fn rivet_result(",helpers+"\nfn rivet_result(");
once('        if let Some((producer, output)) = piece_producer(&step.input) {', '        if let Some((producer, output)) = step.measure.lower_input().and_then(piece_producer) {\n            let highest = referenced.entry(producer).or_insert(0);\n            *highest = (*highest).max(output);\n        }\n        if let Some((producer, output)) = piece_producer(&step.input) {');
once("let step = consumer.map(|step| Box::new(self.step_node(step, StepState::Pending)));",
     "let step = consumer.filter(|step| self.scene.steps[*step].input == id).map(|step| Box::new(self.step_node(step, StepState::Pending)));");
once('let expected = if step.enabled && matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ScrewGunDrive { .. }) { 2 } else { 1 };',
     'let expected = if step.enabled && matches!(step.measure, ProcessMeasure::NailGunContact { .. }) { 3 } else if step.enabled && matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ScrewGunDrive { .. }) { 2 } else { 1 };');
once('let (state, signatures, results, attachment) = if step.enabled {',
     'let mut nail_backing: Option<(usize, Arc<str>)> = None;\n        let (state, signatures, results, attachment) = if step.enabled {');
once('            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));',
`            let nailing = (|| {
                let ProcessMeasure::NailGunContact { backing_input, .. } = &step.measure else { return Ok(None); };
                let backing_index=by_id.get(backing_input).copied()
                    .filter(|&slot| assembly.slots[slot].consumer.is_none())
                    .ok_or("nail backing is not a live member")?;
                let board=&assembly.slots[input]; let backing=&assembly.slots[backing_index];
                let board_member=board.member_id.as_ref().ok_or("nail board has no physical identity")?;
                let backing_member=backing.member_id.as_ref().ok_or("nail backing has no physical identity")?;
                let distinct=input!=backing_index && board_member!=backing_member;
                if joined_member(board_member,&spot_joints,&rivet_joints) || joined_member(backing_member,&spot_joints,&rivet_joints) {
                    return Err("joined members cannot be nailed individually");
                }
                let occupied=assembly.slots.iter().enumerate()
                    .filter(|(i,slot)|*i!=input && *i!=backing_index && slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                let (plan,nail)=certified_nail_gun(&board.record,&backing.record,distinct,&step.measure,occupied)?;
                Ok(Some((plan,nail,backing_index,backing.signature,Arc::clone(backing_member))))
            })();
            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));
            let step_signature = match &nailing { Ok(Some((_,_,_,signature,_)))=>combine(step_signature,*signature), _=>step_signature };`);
once('let validation = validation.and_then(|()| rivet.as_ref().map(|_| ()).map_err(|reason| *reason));',
     'let validation = validation.and_then(|()| rivet.as_ref().map(|_| ()).map_err(|reason| *reason));\n            let validation = validation.and_then(|()| nailing.as_ref().map(|_| ()).map_err(|reason| *reason));');
once('                        let executed = if let Ok(Some((plan, _, _))) = &palletizing {',
`                        let executed = if let Ok(Some((plan,nail,backing,_,_))) = &nailing {
                            nail_gun_result(session.kernel_mut(), &input_record, &assembly.slots[*backing].record, &step.measure, plan, *nail)
                        } else if let Ok(Some((plan, _, _))) = &palletizing {`);
once('            if let Some(error) = &result.failure {',
`            if result.failure.is_none() {
                if let Ok(Some((_,_,backing,_,member))) = &nailing {
                    nail_backing=Some((*backing,Arc::clone(member)));
                }
            }
            if let Some(error) = &result.failure {`);
const failed=s.split("\n").find(line=>line.includes("if state==StepState::Failed") && line.includes("CuringCompoundSpray") && line.includes("consumer=None")); assert(failed);
once(failed,failed.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::NailGunContact { .. }")+"\n        if let Some((backing,_))=&nail_backing { assembly.slots[*backing].consumer=Some(index); }");
once('let carries_member = results.len() == 1 || matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ScrewGunDrive { .. });',
     'let carries_member = results.len() == 1 || matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::NailGunContact { .. });');
once('let member_id = if output == 0 && carries_member { input_member.clone() } else { Some(Arc::from(id.as_str())) };',
     'let member_id = if output == 0 && carries_member { input_member.clone() } else if output == 1 && nail_backing.is_some() { nail_backing.as_ref().map(|(_,member)|Arc::clone(member)) } else { Some(Arc::from(id.as_str())) };');
export const plannedEdits=[[path,before,s]];
assert(!Bun.argv.includes("--apply"));
console.log("Nail replay candidate staged; requires linked planner, boundary and tree review.");
