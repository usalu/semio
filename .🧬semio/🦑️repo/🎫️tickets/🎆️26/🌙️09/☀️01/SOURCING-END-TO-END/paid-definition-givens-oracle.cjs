const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const Ajv=require("ajv");
const fixture=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/paid-definition-givens-dec29.json","utf8"));
const validate=new Ajv().compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["definition","binding","givens","funded","result"],properties:{definition:{enum:["original","foreign"]},binding:{enum:["original","missing"]},givens:{enum:["original","foreign"]},funded:{type:"boolean"},result:{enum:["advance","refuse","pending"]}},additionalProperties:false}}},additionalProperties:false});
assert.ok(validate(fixture),JSON.stringify(validate.errors));
for(const c of fixture.cases){const expected=!c.funded?"pending":c.definition!==c.binding||c.givens!=="original"?"refuse":"advance";assert.equal(expected,c.result);}
console.log(`validated ${fixture.cases.length} source and grant cases with Ajv`);
