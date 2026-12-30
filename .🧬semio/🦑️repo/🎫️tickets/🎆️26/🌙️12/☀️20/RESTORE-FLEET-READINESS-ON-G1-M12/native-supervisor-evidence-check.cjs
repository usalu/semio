const assert = require("node:assert/strict");
const {readFileSync} = require("node:fs");
const {join} = require("node:path");
const Ajv = require("ajv");
const {baseline, cases} = require("./native-supervisor-evidence-cases.json");

const schema = JSON.parse(readFileSync(join(__dirname,"🗑️generated","native-supervisor-attestation","resilience-self-check.json"),"utf8"));
const validate = new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/SelfCheck"});
const expected = baseline.nativeReadinessPolicy.policies;
for (const {name, operations, schema: valid, qualified} of cases) {
 const report = structuredClone(baseline);
 for (const [action, path, value] of operations) {
  const parent = path.slice(0,-1).reduce((object,key)=>object[key],report);
  if(action==="remove")delete parent[path.at(-1)];
  else parent[path.at(-1)] = value;
 }
 const validSchema=validate(report);
 assert.equal(validSchema,valid,name);
 const measured=report.nativeReadinessPolicy;
 const accepts=validSchema&&report.ok&&report.digest===baseline.digest&&measured?.version===1&&
   Object.keys(expected).every(owner=>measured.policies[owner]===expected[owner]);
 assert.equal(accepts,qualified,name);
}
console.log(JSON.stringify({cases:cases.length,allMatched:true}));
