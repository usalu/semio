const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const Ajv=require("ajv");
const file="✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🧩️contributed/🧪️tests/🔬️unit/📈️activation-epoch.json";
const fixture=JSON.parse(readFileSync(file,"utf8"));
const opt={anyOf:[{type:"string",pattern:"^(0|[1-9][0-9]*)$"},{type:"null"}]};
const valid=new Ajv().compile({type:"object",required:["cases","reactivation"],properties:{reactivation:{const:["A","B","A"]},cases:{type:"array",minItems:1,items:{type:"object",required:["initial","calls","expected"],properties:{initial:opt,calls:{type:"integer",minimum:1},expected:{type:"array",items:opt}},additionalProperties:false}}},additionalProperties:false});
assert.ok(valid(fixture),JSON.stringify(valid.errors));
const maximum=(1n<<64n)-1n;
for(const c of fixture.cases){let epoch=c.initial===null?null:BigInt(c.initial);const result=[];for(let i=0;i<c.calls;i++){epoch=epoch===null||epoch===maximum?null:epoch+1n;result.push(epoch===null?null:String(epoch));}assert.deepEqual(result,c.expected);}
console.log(`validated ${fixture.cases.length} epoch sequences with Ajv and BigInt`);
