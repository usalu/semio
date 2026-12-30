const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const Ajv=require("ajv/dist/2020");
const root="✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const schema=JSON.parse(readFileSync(`${root}/🎮️commands/📷change-image-camera/capture-control.schema.json`,"utf8"));
const fixture=JSON.parse(readFileSync(`${root}/🧪️tests/🌉️actions/camera-control.json`,"utf8"));
const valid=new Ajv({strict:false}).compile(schema);
assert.ok(valid(fixture.declaration));
for(const key of Object.keys(fixture.declaration)){const wrong={...fixture.declaration,[key]:`${fixture.declaration[key]}-other`};assert.equal(valid(wrong),false);}
assert.equal(valid({...fixture.declaration,unrecognized:true}),false);
for(const row of fixture.cases) assert.equal(row.accepted,row.part!==fixture.declaration.part);
for(const row of fixture.bindings) assert.equal(row.reserved,row.action===fixture.declaration.action && row.part===fixture.declaration.part);
console.log(`validated declaration and ${fixture.cases.length} ordinary input cases with Ajv`);
