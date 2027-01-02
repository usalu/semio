import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {inflateRawSync,deflateRawSync} from "node:zlib";
import {decodeJsonPack,decodeJsonPayload,encodeJsonPack,encodeJsonPayload,MAXIMUM_PACK_DEPTH,type PackJson} from "../../🛠️extract/📦️json-pack.ts";
const bytes=(url:string):Uint8Array=>new Uint8Array(readFileSync(new URL(url,import.meta.url))),json=(url:string):PackJson=>JSON.parse(readFileSync(new URL(url,import.meta.url),"utf8"));
test("minimal fixture decodes to its neutral JSON and regenerates byte for byte",()=>{const pack=bytes("./🧫️fixtures/minimal.ifcj"),expected=json("./🧫️fixtures/minimal.json");assert.deepEqual(decodeJsonPack(pack),expected);const encoded = encodeJsonPack(expected);assert.deepEqual(encoded,pack);assert.equal(encoded.buffer.byteLength,encoded.byteLength);assert.deepEqual(Object.keys(decodeJsonPack(pack) as object),Object.keys(expected as object));});
test("third-party zlib and the payload reader agree on the container",()=>{const expected=json("./🧫️fixtures/minimal.json"),payload=inflateRawSync(bytes("./🧫️fixtures/minimal.ifcj"));assert.deepEqual(decodeJsonPayload(payload),expected);assert.deepEqual(Uint8Array.from(payload),encodeJsonPayload(expected));assert.deepEqual(decodeJsonPack(deflateRawSync(payload)),expected);});
test("hostile payloads are refused",()=>{const payload=inflateRawSync(bytes("./🧫️fixtures/minimal.ifcj"));assert.throws(()=>decodeJsonPayload(payload.subarray(0,payload.length-1)),/truncated|index|tag/);assert.throws(()=>decodeJsonPayload(Uint8Array.from([...payload,0])),/trailing/);assert.throws(()=>decodeJsonPayload(Uint8Array.from([0,...payload.subarray(1)])),/magic/);assert.throws(()=>encodeJsonPayload(1.5),/integer/);assert.throws(()=>encodeJsonPayload(Array.from({length:MAXIMUM_PACK_DEPTH+2}).reduce<PackJson>(inner=>[inner],[])),/depth/);});

test("catalog pack preserves literal Unicode and JSON data keys with exact safe integers",()=>{
  const expected=json("./🧫️fixtures/literal-keys.json");
  const encoded=encodeJsonPack(expected);
  assert.deepEqual(encoded,bytes("./🧫️fixtures/literal-keys.ifcj"));
  const actual=decodeJsonPack(encoded);
  assert.deepEqual(actual,expected);
  assert.equal(Object.getPrototypeOf(actual),Object.prototype);
  assert(Object.hasOwn(actual!,"__proto__"));
});
test("catalog pack requires collection counts to fit the remaining complete payload",()=>{
  const header=[0x49,0x46,0x43,0x4a,1];
  assert.throws(()=>decodeJsonPayload(Uint8Array.from([...header,2,0])),/truncated/);
  assert.throws(()=>decodeJsonPayload(Uint8Array.from([...header,0,6,2,0])),/truncated/);
  assert.throws(()=>decodeJsonPayload(Uint8Array.from([...header,1,1,0x61,7,2,0,0])),/truncated/);
});
