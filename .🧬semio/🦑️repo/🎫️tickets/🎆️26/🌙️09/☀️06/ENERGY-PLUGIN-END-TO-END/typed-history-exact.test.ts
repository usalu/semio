import { test, expect } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { blake3 } from "@noble/hashes/blake3.js";
import crc from "crc-32/crc32c.js";
import Ajv from "ajv";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { beyondStorageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧱️readable/🟦️.ts";
import fileLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🧫️fixtures/🔣️.json";
import editLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧵️edit/🧪️tests/🧫️fixtures/🔣️.json";
import law from "./typed-history-exact.fixture.json";
const schema = { type: "object", required: ["marker","protocolMaxOperations","cases"], properties: { marker: { type: "string" }, protocolMaxOperations: { type: "integer", minimum: 1 }, cases: { type: "array", items: { type: "object", required: ["id","forward","markerField","decode"], properties: { id: { type: "string" }, forward: { type: "integer", minimum: 0 }, markerField: { enum: ["none","binary","opId"] }, decode: { enum: ["accept","refuse"] } } } } } };
const leb = (n: number) => { const out = []; do { const b=n%128; n=Math.floor(n/128); out.push(b|(n?128:0)); } while(n); return Buffer.from(out); };
const u32 = (n: number) => { const b=Buffer.alloc(4); b.writeUInt32LE(n>>>0); return b; };
const frame = (kind:number, flags:number, payload:Uint8Array) => { const body=Buffer.concat([Buffer.from([kind,flags]),Buffer.from(payload)]), head=leb(body.length); return Buffer.concat([head,body,u32(crc.buf(body)),u32(head.length+body.length+8)]); };
const marker = Buffer.from(law.marker), header=Buffer.from(fileLaw.headerHex,"hex"), original=Buffer.from(editLaw.edits[0]!.wireHex,"hex");
const dir = new URL("./🗑️generated/typed-history-exact/",import.meta.url);
const val = (bytes:Buffer, from:number) => { let n=0, shift=0, at=from; for(;;){ const b=bytes[at++]!; n+=(b&127)*2**shift; if(!(b&128))return [n,at] as const; shift+=7; if(shift>49)throw Error("varint"); } };
function makeEdit(row:(typeof law.cases)[number]) {
 const prefix=Buffer.from(original.subarray(0,-5)); if(row.markerField==="opId")prefix[1] |= 16;
 const ops=row.markerField==="binary" ? Buffer.concat([Buffer.from([2]),leb(marker.length),marker]) : Buffer.from([2,0]);
 const body=Buffer.concat(Array.from({length:row.forward},()=>ops));
 const meta=row.markerField==="opId" ? Buffer.concat([Buffer.from([1,0]),leb(marker.length),marker,Buffer.from([0,0,0])]) : Buffer.alloc(0);
 return Buffer.concat([prefix,leb(row.forward),body,meta]);
}
function history(edit:Buffer, editFlags=2) {
 const records=[...fileLaw.records.slice(0,2).map(row=>frame(row.kind,row.flags,Buffer.from(row.payloadHex,"hex"))),frame(4,editFlags,edit)];
 const chain=blake3(Buffer.concat([Buffer.from(blake3(header)),...records.map(r=>Buffer.from(blake3(r)))]));
 const commit=Buffer.alloc(64);commit.writeBigUInt64LE(1n,0);commit.writeBigUInt64LE(BigInt(records.reduce((n,r)=>n+r.length,0)),16);commit.writeUInt32LE(records.length,24);commit.set(chain,32);
 return Buffer.concat([header,...records,frame(12,2,commit)]);
}
test("exact uncompressed histories keep operation payload, typed identity and declared count distinct",()=>{
 expect(new Ajv().validate(schema,law)).toBe(true); mkdirSync(dir,{recursive:true});
 for(const row of law.cases){
  const edit=makeEdit(row), spr=history(edit), archive=encodeDocumentArchiveBytes({parent_pack:Uint8Array.of(7),parent_spr:spr,members:[]});
  expect(Buffer.from(decodeDocumentArchiveBytes(archive).parent_spr)).toEqual(spr);
  expect(beyondStorageV1(archive)).toBe(row.currentBeyond);
  expect(edit.subarray(0,original.length-5)).toEqual(Buffer.from(original.subarray(0,-5)).map((byte,i)=>i===1&&row.markerField==="opId"?byte|16:byte));
  const [count,start]=val(edit,original.length-5);expect(count).toBe(row.forward);
  const end=start+(row.markerField==="binary"?2+marker.length:2*count);
  expect(edit.subarray(start,end).includes(marker)).toBe(row.markerField==="binary");
  expect(edit.subarray(end).includes(marker)).toBe(row.markerField==="opId");
  if(row.markerField==="opId"){expect([...edit.subarray(end,end+2)]).toEqual([1,0]);const [length,value]=val(edit,end+2);expect(length).toBe(marker.length);expect(edit.subarray(value,value+length)).toEqual(marker);expect([...edit.subarray(value+length)]).toEqual([0,0,0]);}
  expect(count>law.protocolMaxOperations).toBe(row.decode==="refuse");
  let at=32, frames=0;while(at<spr.length){const [size,body]=val(spr,at), stop=body+size;expect(spr.readUInt32LE(stop)).toBe(crc.buf(spr.subarray(body,stop))>>>0);expect(spr.readUInt32LE(stop+4)).toBe(stop+8-at);at=stop+8;frames++;}expect(frames).toBe(4);
  writeFileSync(new URL(`${row.id}.spr`,dir),spr);writeFileSync(new URL(`${row.id}.archive`,dir),archive);
 }
 const malformed=history(makeEdit(law.cases[2]!)).subarray(0,34);
 const compressed=history(makeEdit(law.cases[2]!),3);
 writeFileSync(new URL("unreadable.spr",dir),malformed);writeFileSync(new URL("invalid-compressed.spr",dir),compressed);
 expect(malformed.length).toBe(34); expect(compressed.length).toBeGreaterThan(malformed.length);
});
