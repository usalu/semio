import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { strict as assert } from "node:assert";
const { Validator }=createRequire(process.cwd()+"/package.json")("jsonschema");
const root=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/";
const f=JSON.parse(readFileSync(root+"🧪️puzzle5d-publication-guard.json")); const schema=JSON.parse(readFileSync(root+"🔣️puzzle5d-publication-guard.json"));
assert.ok(new Validator().validate(f,schema).valid);
for(const x of f.cases) { const result=x.captured===x.live && x.opRevisionPrefix===x.live.slice(0,16) && x.opGeneration===x.liveGeneration; assert.equal(result,x.accepted,x.name); }
assert.equal(f.cases[2].captured,f.cases[2].live);assert.equal(f.cases[3].captured.slice(0,16),f.cases[3].live.slice(0,16));
console.log("Publication frontier reference: unchanged, concurrent removal, changed-away/back and same-prefix mismatch passed; host not executed");
