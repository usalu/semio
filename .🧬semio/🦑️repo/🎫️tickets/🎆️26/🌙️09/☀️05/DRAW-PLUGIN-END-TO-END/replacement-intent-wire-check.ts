import Ajv2020 from "ajv/dist/2020.js";
import {strict as assert} from "node:assert";
import {wireHostEffect} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import {wireEffectToFriendly} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts";
const fixture=await Bun.file(new URL("./replacement-intent.json",import.meta.url)).json(),schema=await Bun.file(new URL("./replacement-intent.schema.json",import.meta.url)).json();
const validate=new Ajv2020({strict:true}).compile(schema);assert.equal(validate(fixture),true,JSON.stringify(validate.errors));
for(const row of fixture.cases){
 const payload={docPack:[1],spr:[],intent:row.intent};
 const raw=row.origin?{tag:"load-operation-document",val:{...payload,origin:{receiver:1,operation:19n,generation:7n,sequence:1,attempt:1}}}:{tag:"load-document",val:payload};
 const wire=wireHostEffect(raw);assert.equal((wire.val as any).intent,row.intent);
 const friendly=wireEffectToFriendly(wire,()=>null) as any;
 assert.ok(friendly?.loadDocument);
 assert.equal(friendly.loadDocument.intent,undefined);
 const shouldSave=row.origin&&row.intent==="replace-and-persist";assert.equal(shouldSave,row.save);
}
console.log("Actual wire parser preserves intent but current friendly converter drops it; schema scenarios pass.");
