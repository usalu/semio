import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const fixture=JSON.parse(readFileSync(new URL("./draft-held-cases.json",import.meta.url)));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv");
const valid=new Ajv().compile(JSON.parse(readFileSync(new URL("./draft-held.schema.json",import.meta.url))));
assert.ok(valid(fixture),JSON.stringify(valid.errors));
const validRecord=new Ajv().compile(JSON.parse(readFileSync(new URL("./draft-held-record.schema.json",import.meta.url))));
export const outcome = (record,published) => record.hold ? "conflict" : record.draft===published ? "discard" : record.base===published ? "restore" : "conflict";
for(const c of fixture.cases) { assert.ok(validRecord({base:c.base,draft:c.draft,hold:c.hold}),c.id); assert.equal(outcome(c,c.published),c.expect,c.id); }
console.log("held checkpoint: "+fixture.cases.length+" cases passed");
