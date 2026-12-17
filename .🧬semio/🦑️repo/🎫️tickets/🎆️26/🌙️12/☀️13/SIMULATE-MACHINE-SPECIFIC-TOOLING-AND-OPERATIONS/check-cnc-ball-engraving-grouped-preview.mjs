import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020";
import {measure} from "./cnc-router-ball-engraving-contract.mjs";

const {plannedEdits}=await import("./compose-cnc-ball-editor-preview-owner.mjs");
const staged=new Map(plannedEdits.map(([path,,after])=>[path,after]));
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const placement=JSON.parse(staged.get(root+"✏️editor/🫧️transient/👆️placement/🧬️schema/🔣️.json"));
const mutation=JSON.parse(staged.get(root+"🧬️schema/🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json"));
const transient=staged.get(root+"✏️editor/🫧️transient/👆️placement/🦀️.rs");
assert(transient.includes('format!("{machine}:{capability_id}:{signature}:{cursor}:{settings:?}:{fixture:?}")'));
assert(transient.includes('format!("{}:{}:{signature}:{cursor}:{settings:?}:{fixture:?}",target.machine_id,target.capability_id)'));
const ajv=new Ajv2020({strict:false,validateFormats:false,validateSchema:false});
ajv.addSchema(mutation);
const valid=ajv.compile(placement);
const fixture={ballFixture:measure,ballMember:"timber",ballSignature:"configured"};
assert(valid({fixtures:fixture}),JSON.stringify(valid.errors));
for(const [field,value] of [["measure","cncRouterPeckBore"],["axis",[0,-1]],["datum",[0,0]],["vacuumConfirmed",1]]) {
    assert(!valid({fixtures:{...fixture,ballFixture:{...measure,[field]:value}}}),field);
}
assert(!valid({fixtures:{...fixture,unknown:true}}));
const source=staged.get(root+"✏️editor/📌️panels/👁️preview/🦀️.rs");
const workpiece=staged.get(root+"✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs");
for(const name of ["cnc_router_slot_ghost_json","cnc_ball_ghost_json","cnc_peck_ghost_json","finishing_oil_ghost_json"]) {
    assert(source.includes("::"+name+";"),name);
    assert(workpiece.includes("::preview::"+name+";"),name);
}
console.log("Engraving grouped fixture, exact placement identity and four typed Preview exports verified.");
