import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const fixture=JSON.parse(readFileSync(new URL("./archive-open-cases.json",import.meta.url)));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv");
const valid=new Ajv().compile(JSON.parse(readFileSync(new URL("./archive-open.schema.json",import.meta.url))));
assert.ok(valid(fixture),JSON.stringify(valid.errors));
for(const c of fixture.cases){
 const result=c.cancelled?"import-cancelled":c.size>c.limit?"import-size-limit":c.size===0?"import-empty":c.read==="error"?"import-read-failed":c.decode==="error"?"import-unreadable":"imported";
 assert.equal(result,c.expect,c.id);
}
console.log("archive notice schema: "+fixture.cases.length+" cases passed");
