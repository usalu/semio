import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { strict as assert } from "node:assert";
const { Validator } = createRequire(process.cwd()+"/package.json")("jsonschema");
const root=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/";
const fixture=JSON.parse(readFileSync(root+"🧪️puzzle5d-rope-admission.json"));
const schema=JSON.parse(readFileSync(root+"🔣️puzzle5d-rope-admission.json"));
const validator=new Validator(); assert.ok(validator.validate(fixture,schema).valid);
const resolve=(id,rows)=>{
 if(Buffer.byteLength(id,"utf8")>fixture.maxUtf8Bytes || [...id].length>fixture.maxCodepoints || rows.length>fixture.maxRopeKinds) return "limit";
 if(id==="") return "accepted";
 const n=rows.filter(x=>x===id).length;return n===0?"unresolved":n===1?"accepted":"ambiguous";
};
const patch=readFileSync(root+"🗑️generated/🧩️puzzle5d-rope-admission-incomplete.patch","utf8");
assert.ok(patch.includes('+            "type": "string",\n+            "maxLength": 256'));
const admittedId={type:"string",maxLength:fixture.maxCodepoints};
for(const c of fixture.cases) { assert.equal(resolve(c.reference,c.destination),c.outcome,c.id); assert.equal(validator.validate(c.reference,admittedId).valid,[...c.reference].length<=fixture.maxCodepoints,c.id); }
for(const c of fixture.closureCases) { assert.equal(resolve(c.ropeId,[c.ropeId]),"accepted"); assert.equal(resolve(c.fastenerId,c.destinationFasteners),c.outcome); }
let staged=[],published=[];for(const id of fixture.lateFailure.references){if(resolve(id,fixture.lateFailure.destination)!=="accepted"){staged=[];break}staged.push(id)}if(staged.length===fixture.lateFailure.references.length)published=staged;
assert.equal(published.length,fixture.lateFailure.published);
console.log("Proposed rope admission: bounded exact references, Unicode, ambiguity, limits and simulated all-or-nothing publication passed; native path unexecuted");
