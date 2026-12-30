import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./wfc-run-effect-lifecycle.schema.json" with { type: "json" };
import cases from "./wfc-run-effect-lifecycle-cases.json" with { type: "json" };
const validate=new Ajv2020({strict:false}).compile(schema);
assert.ok(validate(cases),JSON.stringify(validate.errors));
for(const event of [{kind:"settle-fault"},{kind:"claim-partial",partial:true},{kind:"queue",owner:"run",role:"completion"},{kind:"queue",owner:"mounted",role:"completion",admitted:true}]){assert.equal(validate([{id:"invalid",events:[event],accepted:[]}]),false,JSON.stringify(event));}
console.log(JSON.stringify({cases:cases.length,invalid:4,oracle:"ajv",result:"passed"}));
