import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const [root, ajv] = process.argv.slice(2);
const capacity=resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const borrow=resolve(capacity,"🎫️gate/📜️receipt/🤝️borrow");
const load=path=>JSON.parse(readFileSync(path,"utf8"));
const { default:Ajv }=await import(pathToFileURL(ajv).href);
const { followHostGrantPlanV1 }=await import(pathToFileURL(resolve(capacity,"📏️decision/🟦️.ts")).href);
const ajvEngine=new Ajv({strict:true});
const validate=ajvEngine.compile({definitions:load(resolve(borrow,"🧬️schema/🔣️.json")).definitions,$ref:"#/definitions/PlanCustodyCase"});
const rows=load(resolve(borrow,"🧪️tests/🔣️.json"));
for(const row of rows){
  assert.equal(validate(row),true,JSON.stringify(validate.errors));
  const owner={id:"owned-1234",jobs:1,cpu:2,reservedMegabytes:row.booked};
  const derived={version:1,id:owner.id,jobs:1,cpu:2,memoryMegabytes:row.booked,fixedMegabytes:0,floorMegabytes:0};
  const chosen=row.issued??(row.retained?(row.carried??derived):null);
  const corresponding=chosen!==null&&Object.entries({id:owner.id,jobs:1,cpu:2,version:1}).every(([key,value])=>chosen[key]===value);
  const exact=!row.retained||chosen?.fixedMegabytes===0&&chosen?.memoryMegabytes===row.booked;
  const matches=row.carried===null||row.issued===null||JSON.stringify(row.issued)===JSON.stringify(row.carried);
  assert.equal(corresponding&&exact&&matches,row.expected,row.name);
  if(row.expected) assert.deepEqual(followHostGrantPlanV1(chosen,owner),chosen,row.name);
}
console.log("Inherited physical plan schema and retained plan projection: "+rows.length+" vectors.");
