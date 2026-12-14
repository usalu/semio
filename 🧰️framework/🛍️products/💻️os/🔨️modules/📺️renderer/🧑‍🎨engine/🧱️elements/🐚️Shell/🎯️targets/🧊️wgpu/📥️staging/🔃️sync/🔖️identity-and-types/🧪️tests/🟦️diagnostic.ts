import{test,expect}from"bun:test";
import Ajv from"ajv";
import{blake3}from"@noble/hashes/blake3.js";
import schema from"../📦️original-diagnostic.schema.json" with{type:"json"};
import row from"../📦️original-diagnostic.json" with{type:"json"};

test("original diagnostic selector fixture matches independent BLAKE3",()=>{expect(new Ajv({strict:true}).validate(schema,row)).toBe(true);const hash=blake3.create();for(const part of["canvas-original-selector/v1",row.surface,row.link,row.source]){const bytes=Buffer.from(part),length=Buffer.alloc(8);length.writeBigUInt64LE(BigInt(bytes.length));hash.update(length);hash.update(bytes);}expect(Buffer.from(hash.digest()).toString("hex")).toBe(row.selectorDigest);});

test("cross-process authorization keys match independent BLAKE3",()=>{const digest=(parts:Uint8Array[])=>{const h=blake3.create();for(const bytes of parts){const length=Buffer.alloc(8);length.writeBigUInt64LE(BigInt(bytes.length));h.update(length);h.update(bytes);}return Buffer.from(h.digest()).toString("hex");},text=(value:string)=>Buffer.from(value),number=(value:number)=>{const bytes=Buffer.alloc(8);bytes.writeBigUInt64LE(BigInt(value));return bytes;};expect(digest([text("canvas-original-document/v1"),text(row.document)])).toBe(row.documentDigest);expect(digest([text("canvas-original-link/v1"),text(row.link)])).toBe(row.linkDigest);expect(digest([text("canvas-original-frontier/v1"),text(row.document),number(row.frontierOrdinal),text(row.frontierEdit),number(row.frontierCommit),Buffer.alloc(32,row.frontierChainByte)])).toBe(row.frontierDigest);});
