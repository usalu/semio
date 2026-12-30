import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";
import Ajv from "ajv";
const root=dirname(fileURLToPath(import.meta.url));
const cases=JSON.parse(readFileSync(join(root,"retained-note-ingress-cases.json"),"utf8"));
const schema=JSON.parse(readFileSync(join(root,"retained-note-ingress.schema.json"),"utf8"));
const validate=new Ajv().compile(schema);assert(validate(cases),JSON.stringify(validate.errors));
for(const row of cases.cases){const accepted=row.store==="isolated"&&row.configuration==="release"&&row.offload==="never"&&row.capture&&row.sourceRoot&&row.sourceDigest&&row.sameLedger&&row.canonicalNoSymlinks&&row.workspaceExact&&row.requiredPresent&&row.absencesWitnessed&&JSON.stringify(row.cargo)===JSON.stringify(cases.canonicalCargo);assert.equal(accepted,row.allowed,row.name);}
console.log(JSON.stringify({cases:cases.cases.length,accepted:cases.cases.filter(row=>row.allowed).length}));
