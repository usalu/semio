import assert from "node:assert/strict";
import Ajv from "ajv";
import {measure} from "./milling-machine-face-mill-contract.mjs";
const {plannedEdits}=await import("./compose-milling-machine-face-mill-editor.mjs");
const find=suffix=>{
    const row=plannedEdits.find(([path])=>path.endsWith(suffix));
    assert(row,suffix);
    return row[2];
};
const fixture=JSON.parse(find("🫧️transient/👆️placement/🧬️schema/🔣️.json"));
const properties=fixture.$defs.PlacementFixtures.properties,keys=["millingFixture","millingMember","millingSignature"];
for(const key of keys)assert(properties[key],key);
const ref=properties.millingFixture.anyOf[1].allOf[0].$ref;
const measureSchema=JSON.parse(find("🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json"));
measureSchema.$id=ref.split("#")[0];
const ajv=new Ajv({strict:false,strictNumbers:true});
ajv.addSchema(measureSchema);
const validate=ajv.compile({type:"object",properties:Object.fromEntries(keys.map(k=>[k,properties[k]])),additionalProperties:false});
const accepted={millingFixture:measure,millingMember:"stock",millingSignature:"bound"};
assert(validate(accepted),JSON.stringify(validate.errors));
for(const invalid of [{...measure,measure:"finishingBoothSprayFan"},{...measure,jawLowMin:[0,1]},{...measure,inserts:2.5},{...measure,jawsLocked:1}]){assert(!validate({...accepted,millingFixture:invalid}));}
assert(!validate({...accepted,extra:true}));
const state=find("🫧️transient/👆️placement/🦀️.rs");
assert(state.includes("{signature}:{cursor}:{machine}:{capability_id}:{settings:?}:{fixture:?}"));
assert(state.includes("target.machine_id,target.capability_id"));
for(const name of ["milling_fixture","milling_member","milling_signature"])assert(state.includes(name));
assert(state.includes('add_milling_machine_face_mill::apply(&mut fixture,target.fixture,target.jaws_locked,target.coolant_flow,target.chip_guard)'));const preview=find('/👁️preview/🛠️mill/🦀️.rs');for(const role of ['removed-skim','table','support','jaw-low','jaw-high','spindle-travel','engage','retract','face-pass','step-across','return','cutter','arbor'])assert(preview.includes(role));
console.log("Face Mill closed grouped fixture, retained identity and physical preview roles verified.");
