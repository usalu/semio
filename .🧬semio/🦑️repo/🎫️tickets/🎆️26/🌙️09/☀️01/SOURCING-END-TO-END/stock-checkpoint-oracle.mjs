import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any";
const contract = JSON.parse(readFileSync(`${root}/🧬️schema/🔁️transfer/stock-checkpoint.json`, "utf8"));
const fixture = JSON.parse(readFileSync(`${root}/🧪️tests/🧫️fixtures/📤️transfer/stock-checkpoint.json`, "utf8"));
const validate = new Ajv().compile({type:"object",required:["magic","progress","identityByte","cases"],properties:{magic:{const:contract.format},progress:{type:"integer",minimum:0,maximum:4294967295},identityByte:{type:"integer",minimum:0,maximum:255},cases:{type:"array",minItems:1,items:{type:"object",required:["storedLanguage","requestedLanguage","storedOrder","requestedOrder","accepted"],properties:{storedLanguage:{type:"integer",minimum:0,maximum:255},requestedLanguage:{enum:[0,1]},storedOrder:{type:"integer",minimum:0,maximum:255},requestedOrder:{enum:[0,1,2]},accepted:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false});
assert.ok(validate(fixture), JSON.stringify(validate.errors));
for (const c of fixture.cases) {
 const bytes=Buffer.alloc(contract.length, fixture.identityByte);
 bytes.write(fixture.magic,0,"ascii"); bytes.writeUInt32LE(fixture.progress,4); bytes[40]=c.storedOrder; bytes[41]=c.storedLanguage;
 const accepted=bytes.subarray(0,4).toString("ascii")===contract.format && bytes[40]===c.requestedOrder && bytes[41]===c.requestedLanguage;
 assert.equal(accepted,c.accepted); assert.equal(bytes.readUInt32LE(4),fixture.progress);
}
console.log(`validated ${fixture.cases.length} checkpoint cases with Ajv and Node Buffer`);
