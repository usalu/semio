import assert from "node:assert/strict";
import Ajv from "ajv";
import {measure} from "./finishing-booth-spray-fan-contract.mjs";
const {plannedEdits}=await import("./compose-finishing-booth-spray-fan-editor.mjs");
const find=suffix=>{
    const row=plannedEdits.find(([path])=>path.endsWith(suffix));
    assert(row,suffix);
    return row[2];
};
const fixture=JSON.parse(find("🫧️transient/👆️placement/🧬️schema/🔣️.json"));
const properties=fixture.$defs.PlacementFixtures.properties,keys=["finishingSprayFixture","finishingSprayMember","finishingSpraySignature"];
for(const key of keys)assert(properties[key],key);
const ref=properties.finishingSprayFixture.anyOf[1].allOf[0].$ref;
const measureSchema=JSON.parse(find("🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json"));
measureSchema.$id=ref.split("#")[0];
const ajv=new Ajv({strict:false,strictNumbers:true});
ajv.addSchema(measureSchema);
const validate=ajv.compile({type:"object",properties:Object.fromEntries(keys.map(k=>[k,properties[k]])),additionalProperties:false});
const accepted={finishingSprayFixture:measure,finishingSprayMember:"stock",finishingSpraySignature:"bound"};
assert(validate(accepted),JSON.stringify(validate.errors));
for(const invalid of [{...measure,measure:"finishingBoothOilWipe"},{...measure,boothMin:[0,1]},{...measure,secondsSincePriorCoat:-1},{...measure,maskConfirmed:1}]){
    assert(!validate({...accepted,finishingSprayFixture:invalid}));
}
assert(!validate({...accepted,extra:true}));
const state=find("🫧️transient/👆️placement/🦀️.rs");
assert(state.includes("{signature}:{cursor}:{machine}:{capability_id}:{settings:?}:{fixture:?}"));
assert(state.includes("target.machine_id,target.capability_id"));
for(const name of ["finishing_spray_fixture","finishing_spray_member","finishing_spray_signature"])assert(state.includes(name));
assert(state.includes("(*support_min,*support_max,*booth_min,*booth_max,*seconds_since_prior_coat,*ventilated,*mask_confirmed,*surface_clean)=(target.support_min,target.support_max,target.booth_min,target.booth_max,target.seconds_since_prior_coat,target.ventilated,target.mask_confirmed,target.surface_clean);"));
const preview=find("/👆️placement/🎨️spray.rs");
for(const role of ["sprayGunSweep","sprayCupSweep","sprayBooth","spraySupport","sprayMask","sprayFilm","sprayTriggerPass","sprayFan","sprayDryReturn"])assert(preview.includes(role));
console.log("Spray Finish closed grouped fixture, retained identity and distinct preview roles verified.");
