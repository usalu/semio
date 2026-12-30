const fs=require("node:fs");
const Ajv=require("ajv");
const assert=require("node:assert/strict");
const rows=JSON.parse(fs.readFileSync("🧰️framework/🔨️modules/🧵️job/⚠️failure/🧪️tests/🧫️fixtures/plain-refusal.json","utf8"));
const axes=["copiedItems","copiedBytes","retainedCapacityBytes","releasedBytes"];
const progress={type:"object",properties:Object.fromEntries(axes.map(key=>[key,{type:"integer",minimum:0}])),required:axes,additionalProperties:false};
const validate=new Ajv().compile({type:"array",minItems:12,items:{type:"object",properties:{name:{type:"string"},primaryProgress:progress,effects:progress,secondary:{enum:["none","receipt","context","work"]},borrowedPlain:{type:"boolean"},ownedPlain:{type:"boolean"}},required:["name","primaryProgress","effects","secondary","borrowedPlain","ownedPlain"],additionalProperties:false}});
assert.ok(validate(rows),JSON.stringify(validate.errors));
for(const row of rows){const clean=x=>axes.every(axis=>x[axis]===0);const borrowed=clean(row.effects)&&row.secondary==="none";assert.equal(row.borrowedPlain,borrowed,row.name);assert.equal(row.ownedPlain,borrowed&&clean(row.primaryProgress),row.name);}
assert.equal(new Set(rows.map(row=>row.name)).size,rows.length);
console.log("AJV validates 12 neutral refusal cases and their independent accounting law");
