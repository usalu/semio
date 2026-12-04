/** 🧪 Validate shared candidate custody vectors with an independent JSON Schema implementation. */
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname,"process-candidate-custody.fixture.json"),"utf8"));
const i = fixture.identity;
const required = {status:"published status=0",source:i.source,provenance:i.provenance,receiptWasm:i.wasm,wasm:i.wasm,stagedWasm:i.wasm,receiptDescriptor:i.descriptor,descriptor:i.descriptor};
const properties = Object.fromEntries(Object.entries(required).map(([key,value]) => [key,{const:value}]));
const valid = new Ajv().compile({type:"object",required:Object.keys(required),additionalProperties:false,properties});
for (const test of fixture.cases) {
 const row = {...required};
 if (test.field) row[test.field] = "tampered";
 if (valid(row) !== test.accepted) throw Error(`Custody vector disagrees: ${test.name}`);
}
console.log(`AJV independently accepted/rejected ${fixture.cases.length} custody vectors`);
