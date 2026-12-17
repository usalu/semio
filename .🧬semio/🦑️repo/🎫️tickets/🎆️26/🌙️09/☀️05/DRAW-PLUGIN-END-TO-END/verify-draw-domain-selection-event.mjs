/** 🧪 Validate the one-domain event shape against the independent schema validator and production Pack. */
import Ajv from "ajv";
import assert from "node:assert/strict";
import { encodePackValue, decodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
const stage=".cache/drdelta", paths=Object.keys((await Bun.file(stage+"/stage.json").json()).bases);
const leaf=await Bun.file(stage+"/tree/"+paths.find(p=>p.endsWith("🎯️set-domain-selection/🔣️.json"))).json();
const union=await Bun.file(stage+"/tree/"+paths.find(p=>p.endsWith("/🧬️mutations/🔣️.json"))).json();
const ajv=new Ajv({strict:true});
ajv.addSchema(leaf);
const validate=ajv.compile(union.oneOf.find(branch=>branch.required.includes("setDomainSelection")));
const root={setDomainSelection:{domain:"layers",selection:{granularity:"layer",anchorId:"layer-a",ids:["layer-a","layer-z"]}}};
const cases=[
  [root,true],
  [{setDomainSelection:{domain:"layers"}},true],
  [{setDomainSelection:{...root.setDomainSelection,hover:{}}},false],
  [{setDomainSelection:{...root.setDomainSelection,selection:{...root.setDomainSelection.selection,ids:[1]}}},false],
  [{setDomainSelection:{...root.setDomainSelection,selection:null}},false],
];
for(const [input,expected] of cases){
 const decoded=decodePackValue(encodePackValue(input));
 assert.deepEqual(decoded,input);assert.equal(validate(decoded),expected);
}
console.log(cases.length+" sparse interaction event cases through Pack and Ajv");
