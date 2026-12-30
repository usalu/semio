const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const Ajv=require("ajv");
const f=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/definition-lease-handoff-dec29.json","utf8"));
const valid=new Ajv().compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["input","destination","funded","result"],properties:{input:{enum:["live","retired","empty"]},destination:{enum:["empty","occupied"]},funded:{type:"boolean"},result:{enum:["staged","pending","refused"]}},additionalProperties:false}}},additionalProperties:false});
assert.ok(valid(f),JSON.stringify(valid.errors));
for(const c of f.cases) assert.equal(c.result,c.input!=="live"||c.destination!=="empty"?"refused":!c.funded?"pending":"staged");
console.log(`validated ${f.cases.length} lease handoff cases with Ajv`);
