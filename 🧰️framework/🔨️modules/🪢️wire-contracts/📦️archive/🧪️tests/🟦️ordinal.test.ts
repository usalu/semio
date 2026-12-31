import {expect, test} from "bun:test";
import Ajv from "ajv";
import {Writer} from "protobufjs";
import schema from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🧬️schema/📏️member-ordinal.json" with {type:"json"};
import cases from "./🔣️ordinal.json" with {type:"json"};
import {createDocumentArchiveEncoderV1,decodeDocumentArchiveBytes,documentArchiveEncodedLength,encodeDocumentArchiveBytes,writeDocumentArchive} from "../🟦️.ts";

const reference={artifact_id:"",artifact_kind:"",standard:"",subset:""};
const document=(ordinal:number)=>({parent_pack:[],parent_spr:[],members:[{ordinal,reference,owner:{parent:reference,slot:"",child_id:""},envelope_pack:[]}]});

test("archive framing uses the same unsigned 32-bit ordinal as the native document",()=>{
 const validate=new Ajv().compile(schema);
 for(const row of cases){
  expect(validate(row.ordinal)).toBe(row.valid);
  const archive=document(row.ordinal);
  if(!row.valid){
   expect(()=>documentArchiveEncodedLength(archive)).toThrow("invalid ordinal");
   expect(()=>encodeDocumentArchiveBytes(archive)).toThrow("invalid ordinal");
   expect(()=>createDocumentArchiveEncoderV1(archive)).toThrow("invalid ordinal");
   expect(()=>writeDocumentArchive([],archive)).toThrow("invalid ordinal");
   continue;
  }
  const ordinal=Writer.create().uint32(row.ordinal).finish();
  const encoded=encodeDocumentArchiveBytes(archive);
  expect(encoded.subarray(4,4+ordinal.byteLength)).toEqual(ordinal);
  expect(documentArchiveEncodedLength(archive)).toBe(encoded.byteLength);
  expect(decodeDocumentArchiveBytes(encoded).members[0]?.ordinal).toBe(row.ordinal);
 }
 const oversized=Writer.create().uint64("4294967296").finish();
 const archive=Uint8Array.of(1,0,0,1,...oversized,...new Uint8Array(11));
 expect(()=>decodeDocumentArchiveBytes(archive)).toThrow("invalid ordinal");
});
