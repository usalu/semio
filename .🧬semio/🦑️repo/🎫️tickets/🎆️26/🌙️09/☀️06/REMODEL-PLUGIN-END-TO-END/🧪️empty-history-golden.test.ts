import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {blake3} from "@noble/hashes/blake3.js";
import protobuf from "protobufjs";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/📇️history-head/";
const fixture=JSON.parse(readFileSync(root+"🧫️empty-history.json","utf8"));
const schema=JSON.parse(readFileSync(root+"🧫️empty-history.schema.json","utf8"));
const concat=(...parts:Uint8Array[])=>Buffer.concat(parts.map(part=>Buffer.from(part)));
const varint=(value:number)=>Buffer.from(protobuf.Writer.create().uint32(value).finish());
const le32=(value:number)=>{const bytes=Buffer.alloc(4);bytes.writeUInt32LE(value>>>0);return bytes;};
const crc32c=(bytes:Uint8Array)=>{let crc=0xffffffff;for(const byte of bytes){crc^=byte;for(let i=0;i<8;i++)crc=(crc>>>1)^((crc&1)?0x82f63b78:0);}return (crc^0xffffffff)>>>0;};
const frame=(kind:number,payload:Uint8Array)=>{const body=concat(Uint8Array.of(kind,2),payload),length=varint(body.length);return concat(length,body,le32(crc32c(body)),le32(length.length+body.length+8));};

test("empty document history matches independent protobuf and BLAKE3 wire construction",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 expect(crc32c(Buffer.from("123456789"))).toBe(0xe3069283);
 const id=Buffer.from(fixture.id),model=Buffer.from(fixture.schema);
 const header=Buffer.alloc(32);Buffer.from([0x89,0x53,0x50,0x52,0x0d,0x0a,0x1a,0x0a]).copy(header);header.writeUInt16LE(1,8);header.writeUInt32LE(1,12);header.writeUInt32LE(1,16);header.writeUInt32LE(crc32c(header.subarray(0,20)),20);
 const dictionary=frame(3,concat(Uint8Array.of(1),varint(0),varint(2),varint(id.length),id,varint(model.length),model));
 const document=frame(1,Uint8Array.of(1,1,0,1,1));
 const chain=blake3(concat(blake3(header),blake3(dictionary),blake3(document)));
 const commit=Buffer.alloc(64);commit.writeBigUInt64LE(1n,0);commit.writeBigUInt64LE(BigInt(dictionary.length+document.length),16);commit.writeUInt32LE(2,24);Buffer.from(chain).copy(commit,32);
 const actual=concat(header,dictionary,document,frame(12,commit)).toString("hex");
 expect(actual).toBe(fixture.hex);
});
