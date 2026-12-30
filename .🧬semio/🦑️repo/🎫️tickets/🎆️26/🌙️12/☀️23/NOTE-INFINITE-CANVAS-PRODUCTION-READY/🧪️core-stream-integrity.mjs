import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { gunzipSync } from "node:zlib";
import Ajv from "ajv";
import { sha256 } from "@noble/hashes/sha2.js";
import { verifyAndCompileCore } from "./🧪️core-stream-verifier.mjs";
const read=name=>JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
const fixture=read("./🧫️core-stream-integrity.json"), schema=read("./🧬️core-stream-integrity.schema.json");
const validate=new Ajv().compile(schema);assert(validate(fixture),JSON.stringify(validate.errors));
const raw=Buffer.from(fixture.raw,"base64"), compressed=Buffer.from(fixture.compressed,"base64");
const nativeHash=bytes=>createHash("sha256").update(bytes).digest("hex");
assert.deepEqual(gunzipSync(compressed),raw);assert.equal(nativeHash(raw),fixture.rawSha256);assert.equal(nativeHash(compressed),fixture.compressedSha256);assert(WebAssembly.validate(raw));
const results=[];
for(const row of fixture.cases){
 const controller=new AbortController();let bytes=Uint8Array.from(compressed),offset=0,pulls=0,sourceCancels=0,published=0;
 if(row.input==="truncated")bytes=bytes.subarray(0,bytes.length-4);
 if(row.input==="malformed")bytes=Uint8Array.from([0,1,2,3]);
 const expected={compressedBytes:compressed.length,decodedBytes:raw.length,compressedSha256:fixture.compressedSha256,decodedSha256:fixture.rawSha256};
 if(row.input==="truncated"||row.input==="malformed"){expected.compressedBytes=bytes.length;expected.compressedSha256=nativeHash(bytes);assert.throws(()=>gunzipSync(bytes));}
 if(row.input==="wrong-label")expected.decodedSha256="0".repeat(64);
 if(row.input==="wrong-compressed-label")expected.compressedSha256="0".repeat(64);
 if(row.input==="decoded-overrun")expected.decodedBytes=raw.length-1;
 if(row.input==="compressed-overrun")expected.compressedBytes=compressed.length-1;
 const source=new ReadableStream({pull(target){pulls++;if(row.input==="source-error"&&offset>=fixture.chunkBytes){target.error(Error("source failed"));return;}if(offset>=bytes.length){target.close();return;}const end=Math.min(bytes.length,offset+fixture.chunkBytes);target.enqueue(bytes.subarray(offset,end));offset=end;if(row.input.startsWith("cancel")&&pulls===1)queueMicrotask(()=>controller.abort(Error("cancelled")));},cancel(){sourceCancels++;if(row.input==="cancel-cleanup-failure")throw Error("cleanup failure");}},{highWaterMark:1});
 const metrics={compressedMaxChunk:0,compressedMaxQueued:0,decodedMaxChunk:0,decodedMaxQueued:0};let outcome="rejected",error;
 try { const module=await verifyAndCompileCore(source,expected,()=>sha256.create(),controller.signal,metrics);assert(module instanceof WebAssembly.Module);await WebAssembly.instantiate(module);published++;outcome="published"; } catch(failure){error=String(failure);}
 await new Promise(resolve=>setImmediate(resolve));
 if(row.input.startsWith("cancel"))assert.equal(sourceCancels,1,"cancellation attempts source retirement once");
 if(row.input==="cancel-cleanup-failure")assert.match(error,/cleanup unconfirmed/);
 assert.equal(outcome,row.expected,row.name);assert.equal(published,row.expected==="published"?1:0,row.name+" publication");
 assert(metrics.compressedMaxChunk<=fixture.chunkBytes,row.name+" source chunk");assert(metrics.compressedMaxQueued<=1&&metrics.decodedMaxQueued<=1,row.name+" transform queue");
 results.push({name:row.name,outcome,published,pulls,sourceCancels,...metrics,...(error?{error}: {})});
}
let release;const held=new ReadableStream({start(target){target.enqueue(Uint8Array.from(compressed));release=()=>target.close();}});let settled=false;const gated=verifyAndCompileCore(held,{compressedBytes:compressed.length,decodedBytes:raw.length,compressedSha256:fixture.compressedSha256,decodedSha256:fixture.rawSha256},()=>sha256.create(),new AbortController().signal,{compressedMaxChunk:0,compressedMaxQueued:0,decodedMaxChunk:0,decodedMaxQueued:0}).then(module=>{settled=true;return module;});await new Promise(resolve=>setImmediate(resolve));assert.equal(settled,false,"must wait for stream completion");release();assert((await gated) instanceof WebAssembly.Module);
console.log(JSON.stringify({completionGate:"passed",oracle:"Node crypto + zlib + WebAssembly.validate",results}));
