import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const f=JSON.parse(readFileSync(new URL("./open-claim-cases.json",import.meta.url)));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv"), validate=new Ajv().compile(JSON.parse(readFileSync(new URL("./open-claim.schema.json",import.meta.url))));
assert.ok(validate(f),JSON.stringify(validate.errors));
for(const c of f.cases){assert.equal(true,c.release,c.id);assert.equal(c.track==="fail"?"failed":c.outcome,c.notice,c.id)}
console.log("open claim schema: "+f.cases.length+" cases passed");
