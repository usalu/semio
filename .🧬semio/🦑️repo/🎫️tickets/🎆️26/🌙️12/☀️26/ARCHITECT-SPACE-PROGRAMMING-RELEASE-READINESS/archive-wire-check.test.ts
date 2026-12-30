import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import protobuf from "protobufjs/minimal";
import {encodeDocumentArchiveBytes,decodeDocumentArchiveBytes,documentArchiveEncodedLength,writeDocumentArchive,DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS} from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
const input=JSON.parse(readFileSync(new URL("./archive-wire-case.json",import.meta.url),"utf8"));
function oracle(a:any){const w=protobuf.Writer.create();w.uint32(1).bytes(Uint8Array.from(a.parent_pack)).bytes(Uint8Array.from(a.parent_spr)).uint32(a.members.length);for(const m of a.members){w.uint32(m.ordinal);for(const s of [m.reference.artifact_id,m.reference.artifact_kind,m.reference.standard,m.reference.subset,m.owner.parent.artifact_id,m.owner.parent.artifact_kind,m.owner.parent.standard,m.owner.parent.subset,m.owner.slot,m.owner.child_id])w.string(s);w.bytes(Uint8Array.from(m.envelope_pack));}return w.finish();}
test("archive matches independent protobuf primitive writer and rejects corrupt frames",()=>{
 for(const a of [input,{parent_pack:[],parent_spr:[],members:[]},{...input,parent_pack:Array(128).fill(42)}]){
  const encoded=encodeDocumentArchiveBytes(a);expect([...encoded]).toEqual([...oracle(a)]);expect(documentArchiveEncodedLength(a)).toBe(encoded.length);const body:number[]=[];writeDocumentArchive(body,a);expect([...encoded.slice(1)]).toEqual(body);
  const decoded=decodeDocumentArchiveBytes(encoded);expect([...decoded.parent_pack]).toEqual(a.parent_pack);expect([...decoded.parent_spr]).toEqual(a.parent_spr);expect(decoded.members.map(m=>({...m,envelope_pack:[...m.envelope_pack]}))).toEqual(a.members);
  expect(()=>decodeDocumentArchiveBytes(Uint8Array.from([...encoded,0]))).toThrow();expect(()=>decodeDocumentArchiveBytes(encoded.slice(0,-1))).toThrow();
 }
 expect(()=>decodeDocumentArchiveBytes(Uint8Array.of(2,0,0,0))).toThrow();expect(()=>encodeDocumentArchiveBytes({...input,members:Array(DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS+1).fill(input.members[0])})).toThrow();
});
