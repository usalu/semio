import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import Ajv from "ajv";
const dir=new URL("./",import.meta.url),fixture=JSON.parse(readFileSync(new URL("🧫️brep-carrier.json",dir),"utf8"));
assert.ok(new Ajv({strict:false}).validate(JSON.parse(readFileSync(new URL("🧬️brep-carrier.schema.json",dir),"utf8")),fixture));
const pack=readFileSync(fixture.packPath),id=Buffer.from(fixture.sourceId,"utf8");assert.equal(createHash("sha256").update(pack).digest("hex"),fixture.packSha256);
const header=Buffer.alloc(13);header.write("SBRP",0,"ascii");header[4]=1;header[5]=2;header[6]=2;header.writeUInt16LE(id.length,7);header.writeUInt32LE(pack.length,9);const carrier=Buffer.concat([header,id,pack]);
function parse(bytes){if(bytes.length<13||bytes.length>fixture.maxCarrierBytes||!bytes.subarray(0,5).equals(Buffer.from([83,66,82,80,1])))return null;const u=bytes[5],f=bytes[6],n=bytes.readUInt16LE(7),m=bytes.readUInt32LE(9);if(![1,2].includes(u)||![1,2].includes(f)||!n||n>1024||!m||m>fixture.maxPackBytes||13+n+m!==bytes.length)return null;const raw=bytes.subarray(13,13+n),text=new TextDecoder("utf-8",{fatal:true});let sourceId;try{sourceId=text.decode(raw)}catch{return null}if(!/\S/u.test(sourceId)||[...sourceId].length>256)return null;return {sourceId,unit:u===1?"m":"mm",frame:f===1?"right-handed-y-up":"right-handed-z-up",pack:bytes.subarray(13+n)}}
const parsed=parse(carrier);assert.equal(parsed.sourceId,fixture.sourceId);assert.equal(parsed.unit,fixture.unit);assert.equal(parsed.frame,fixture.frame);assert.deepEqual(parsed.pack,pack);
for(const bad of [carrier.subarray(0,-1),Buffer.concat([carrier,Buffer.of(0)]),Buffer.from(carrier).fill(0,0,1),Buffer.from(carrier).fill(3,5,6)])assert.equal(parse(bad),null);
const badId=Buffer.from(carrier);badId[13]=0xff;assert.equal(parse(badId),null);
function withId(text){const id=Buffer.from(text,"utf8"),h=Buffer.from(header);h.writeUInt16LE(id.length,7);return Buffer.concat([h,id,pack])}
assert.equal(parse(withId("😀".repeat(256))).sourceId.length,512);assert.equal(parse(withId("😀".repeat(257))),null);assert.equal(parse(withId("  \t")),null);
const compact=Buffer.from(carrier),offset=carrier.length-pack.length;for(let i=0;i<pack.length;i++)compact.copy(compact,i,offset+i,offset+i+1);assert.deepEqual(compact.subarray(0,pack.length),pack);
console.log(`Ajv/Node: real ${pack.length}-byte producer Pack survives a bounded SBRP carrier; malformed boundaries refuse`);
