const fs = require("node:fs");
const assert = require("node:assert/strict");
const Ajv = require("ajv");
const f = JSON.parse(fs.readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END/structured-contribution-cases.json", "utf8"));
const schema = {type:"object",required:["pluginId","topicContribution"],additionalProperties:false,properties:{pluginId:{type:"string"},topicContribution:{type:"object",required:["topic","payload"],additionalProperties:false,properties:{topic:{const:"process.machines"},payload:{type:"object",required:["appId","moduleId","label","iconId","machinesJson"],additionalProperties:false,properties:{appId:{const:"process3d-play"},moduleId:{type:"string"},label:{anyOf:[{type:"string"},{type:"object",minProperties:1,maxProperties:16,additionalProperties:{type:"string"}}]},iconId:{type:"string"},machinesJson:{type:"string"}}}}}}};
const valid = new Ajv().compile(schema);
for (const c of f.cases) {
  const entry = structuredClone(f.entry); entry.topicContribution.payload.machinesJson += "x".repeat(c.paddingBytes);
  assert.ok(valid(entry));
  const size = Buffer.byteLength(JSON.stringify([entry]));
  assert.equal(size <= f.maximumEntryBytes && size*c.count <= f.maximumTotalBytes ? "accept" : "refuse",c.expected,c.name);
}
const roster = Array.from({length:87}, () => ({pluginId:"process-tools",topicContribution:{topic:"process.machines",payload:{appId:"process3d-play",toolsJson:"[]"}}}));
roster.push(...Array.from({length:4},()=>structuredClone(f.entry)));
const selected = roster.filter(entry => valid(entry));
assert.equal(roster.length,91);
assert.equal(selected.length,4);
const maxFour = new Ajv().compile({type:"array",maxItems:4,items:schema});
assert.ok(maxFour(selected));
assert.ok(!maxFour([...selected,structuredClone(f.entry)]));
assert.ok(Buffer.byteLength(JSON.stringify(roster)) > Buffer.byteLength(JSON.stringify(selected)));
assert.ok(valid({...f.entry,topicContribution:{...f.entry.topicContribution,payload:{...f.entry.topicContribution.payload,label:"Wood"}}}));
const countNodes = value => {
  if (Array.isArray(value)) return 1 + value.reduce((sum, item) => sum + countNodes(item), 0);
  if (value !== null && typeof value === "object") return 1 + Object.keys(value).length + Object.values(value).reduce((sum, item) => sum + countNodes(item), 0);
  return 1;
};
const defs = {d0:{anyOf:[{type:"string"},{type:"number"},{type:"boolean"},{type:"null"}]}};
for (let depth=1;depth<=f.extent.maxDepth;depth++) defs["d"+depth]={anyOf:[{type:"string"},{type:"number"},{type:"boolean"},{type:"null"},{type:"array",items:{$ref:"#/definitions/d"+(depth-1)}},{type:"object",additionalProperties:{$ref:"#/definitions/d"+(depth-1)}}]};
const checkDepth = new Ajv().compile({definitions:defs,$ref:"#/definitions/d"+f.extent.maxDepth});
assert.ok(checkDepth(roster));
assert.ok(countNodes(roster)<=f.extent.maxItems);
const deep = structuredClone(roster);let nested=null;
for(let i=0;i<f.extent.deepContainers;i++)nested=[nested];
deep[0].topicContribution.payload.extra=nested;
assert.ok(!checkDepth(deep));
assert.ok(countNodes(roster)>f.extent.tightItems);
console.log("Ajv depth and JSON node oracle accepted 91 entries and rejected deep unselected input");

