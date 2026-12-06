/** 📋 Validates the native ledger transition records against the authoritative host schema. */
import assert from "node:assert/strict";
import fs from "node:fs";
import {createRequire} from "node:module";
import {resolve,join} from "node:path";
const require=createRequire(resolve("package.json"));
const Ajv=require("ajv");
const root=resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const read=p=>JSON.parse(fs.readFileSync(join(root,p),"utf8"));
const schema=read("🧬️schema/🔣️.json");
const cases=read("🎫️gate/🧪️tests/transitions.json");
const ajv=new Ajv({strict:false});
ajv.addSchema(schema);
for(const kind of ["Waiter","Grant"]){
 const check=ajv.getSchema(schema.$id+"#/definitions/"+kind);
 assert.ok(check(cases[kind.toLowerCase()]),JSON.stringify(check.errors));
}
const id=cases.waiter.request.id;
assert.equal(cases.grant.id,id);
assert.equal(cases.queueFile,String(cases.waiter.arrivedAtMs).padStart(15,"0")+"-"+id+".json");
assert.equal(cases.grantFile,id+".json");
assert.equal(cases.formatFile,id+schema.definitions.Protocol.const.formatSuffix);
console.log("Verified waiter, grant, and three public store paths.");
