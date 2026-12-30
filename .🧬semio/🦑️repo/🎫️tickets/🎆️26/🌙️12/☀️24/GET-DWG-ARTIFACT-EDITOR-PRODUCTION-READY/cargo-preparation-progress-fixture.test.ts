import { strict as assert } from "node:assert";
import { StringDecoder } from "node:string_decoder";
import Ajv from "ajv";
import fc from "fast-check";
import fixture from "./cargo-preparation-progress-fixture.json";
import schema from "./cargo-preparation-progress-schema.json";
const validate = new Ajv().compile(schema);
assert.equal(validate(fixture), true, JSON.stringify(validate.errors));
for (const item of fixture.cases) {
  const decoder = new StringDecoder("utf8");
  let capture = "", seen = "";
  for (const encoded of item.chunks) {
    const text = decoder.write(Buffer.from(encoded, "hex"));
    capture += text;
    seen += text;
  }
  assert.equal(seen, item.beforeExit, item.name);
  capture += decoder.end();
  assert.equal(capture, item.completed, item.name);
  assert.equal(new TextDecoder("utf-8", {fatal:true}).decode(Buffer.concat(item.chunks.map(c => Buffer.from(c, "hex")))), item.completed);
}
fc.assert(fc.property(fc.array(fc.integer({min:0,max:0x7f}),{maxLength:2048}), fc.array(fc.integer({min:1,max:32}),{minLength:1,maxLength:32}), (bytes,sizes) => {
  const input = Buffer.from(bytes), decoder = new StringDecoder("utf8");
  let decoded = "", offset = 0, index = 0;
  while (offset < input.length) { const end = Math.min(input.length,offset + sizes[index++ % sizes.length]); decoded += decoder.write(input.subarray(offset,end)); offset = end; }
  return decoded + decoder.end() === new TextDecoder("utf-8",{fatal:true}).decode(input);
}), {numRuns:500});
console.log("fixture and 500 independent chunking cases passed");
