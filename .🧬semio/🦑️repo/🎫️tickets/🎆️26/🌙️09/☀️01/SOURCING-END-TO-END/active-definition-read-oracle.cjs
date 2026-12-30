const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const Ajv=require("ajv");
const f=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/active-definition-read-dec29.json","utf8"));
const validate=new Ajv().compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["source","generation","lease","funded","result"],properties:{source:{enum:["same","equal-copy"]},generation:{enum:["same","stale"]},lease:{enum:["live","retired"]},funded:{type:"boolean"},result:{enum:["read","changed","stale","retired","pending"]}},additionalProperties:false}}},additionalProperties:false});
assert.ok(validate(f),JSON.stringify(validate.errors));
for(const c of f.cases)assert.equal(c.result,!c.funded?"pending":c.lease==="retired"?"retired":c.generation==="stale"?"stale":c.source!=="same"?"changed":"read");
console.log(`validated ${f.cases.length} active definition reference cases with Ajv`);
