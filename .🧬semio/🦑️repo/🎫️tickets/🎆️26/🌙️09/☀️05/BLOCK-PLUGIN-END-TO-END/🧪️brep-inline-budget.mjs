import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import * as base64 from "base64-js";
const root="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧪️tests/🧫️fixtures/🧊️brep-inline/";
const fixture=JSON.parse(readFileSync(root+"🔣️.json","utf8")),schema=JSON.parse(readFileSync(root+"🧬️.json","utf8"));
const validate=new Ajv({strict:false}).compile(schema);assert.ok(validate(fixture),JSON.stringify(validate.errors));
function reference(text,eventBytes){
 let bytes;try{bytes=base64.toByteArray(text)}catch{return ["source"]}
 if(!bytes.length||bytes.length>fixture.maxDecodedBytes||base64.fromByteArray(bytes)!==text)return ["source"];
 return eventBytes>fixture.eventLimitBytes?["event"]:["ok",bytes.length];
}
for(const c of fixture.cases){const [result,length]=reference(c.base64,c.eventBytes);assert.equal(result,c.result,c.name);if(result==="ok")assert.equal(length,c.decodedBytes,c.name)}
assert.deepEqual(reference(base64.fromByteArray(new Uint8Array(4096)),16),["ok",4096]);
assert.deepEqual(reference(base64.fromByteArray(new Uint8Array(4097)),16),["source"]);
console.log(`Ajv/base64-js: ${fixture.cases.length} source/event cases and decoded length boundaries agree`);
