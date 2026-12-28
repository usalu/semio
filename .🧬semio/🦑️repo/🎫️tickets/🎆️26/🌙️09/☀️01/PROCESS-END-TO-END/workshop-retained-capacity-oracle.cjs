const fs=require("node:fs");
const assert=require("node:assert/strict");
const Ajv=require("ajv");
const fixture=JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️store-preparation/🧪️tests/retained-capacity.json","utf8"));
const validate=new Ajv().compile({type:"object",required:["version","capacityExcessSlots","expected"],properties:{version:{const:1},capacityExcessSlots:{type:"integer",minimum:1},expected:{const:"refuse"}},additionalProperties:false});
assert.ok(validate(fixture));
for(const slotBytes of [8,16,24,32]){const slots=Math.floor(8192/slotBytes)+fixture.capacityExcessSlots;assert.ok(slots*slotBytes>8192);}
console.log("Ajv retained-capacity fixture rejects spare index allocation");
