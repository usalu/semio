import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const magic=Buffer.from("semio-document\n"),sha=bytes=>createHash("sha256").update(bytes).digest("hex");

/** 📦️ Independently reads the portable container and retains each exact blob byte sequence. */
export function portableImagePartsV1(value){
 const bytes=Buffer.from(value);assert(bytes.subarray(0,magic.length).equals(magic),"Invalid portable magic");
 const end=bytes.indexOf(10,magic.length);assert(end>magic.length&&end-magic.length<=8,"Invalid portable header length");
 const lengthText=bytes.subarray(magic.length,end).toString("ascii");assert(/^(?:0|[1-9][0-9]*)$/u.test(lengthText),"Invalid portable header length");
 const length=Number(lengthText),offset=end+1;assert(length<=1048576&&offset+length<=bytes.length,"Invalid portable header length");
 const header=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes.subarray(offset,offset+length)));
 assert(header?.format===1&&typeof header.schema==="string"&&typeof header.name==="string"&&Number.isSafeInteger(header.archive)&&header.archive>=0&&Array.isArray(header.blobs),"Invalid portable header");
 let at=offset+length;assert(at+header.archive<=bytes.length,"Invalid portable archive length");const archive=bytes.subarray(at,at+header.archive);at+=header.archive;const seen=new Set(),parts=[];
 for(const row of header.blobs){assert(row&&typeof row.hash==="string"&&row.hash.length>0&&typeof row.mediaType==="string"&&typeof row.encoding==="string"&&Number.isSafeInteger(row.bytes)&&row.bytes>=0&&!seen.has(row.hash),"Invalid portable blob");seen.add(row.hash);assert(at+row.bytes<=bytes.length,"Invalid portable blob length");const data=bytes.subarray(at,at+row.bytes);at+=row.bytes;parts.push({hash:row.hash,mediaType:row.mediaType,encoding:row.encoding,bytes:data});}
 assert.equal(at,bytes.length,"Invalid portable length");return {header,archive,parts};
}

/** 🔍️ Compares all referenced blob identities, metadata and bytes without relying on order. */
export function assertSamePortableImagesV1(expected,actual){
 assert(expected.parts.length>0,"Expected a nonempty image blob roster");assert.equal(actual.parts.length,expected.parts.length,"Image roster length differs");
 const items=parts=>[...parts].sort((a,b)=>a.hash<b.hash?-1:a.hash>b.hash?1:0);
 const left=items(expected.parts),right=items(actual.parts);
 for(const [index,wanted] of left.entries()){const found=right[index];assert.deepEqual([found.hash,found.mediaType,found.encoding],[wanted.hash,wanted.mediaType,wanted.encoding],"Image metadata differs");assert(found.bytes.equals(wanted.bytes),"Image bytes differ");}
}

/** 🧾️ Summarizes blobs without writing their contents into the report. */
export const portableImageSummaryV1=value=>value.parts.map(part=>({hash:part.hash,mediaType:part.mediaType,encoding:part.encoding,bytes:part.bytes.length,sha256:sha(part.bytes)})).sort((a,b)=>a.hash<b.hash?-1:a.hash>b.hash?1:0);
