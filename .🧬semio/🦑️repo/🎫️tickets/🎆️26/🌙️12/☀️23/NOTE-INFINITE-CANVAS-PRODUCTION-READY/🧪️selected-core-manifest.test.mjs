import assert from "node:assert/strict";
import { readFile, writeFile, rm } from "node:fs/promises";
import { createHash } from "node:crypto";
import { gzipSync, gunzipSync } from "node:zlib";
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";
import { inspectSelectedCore } from "./🧪️selected-core-manifest.mjs";
const read = async name => JSON.parse(await readFile(new URL(name,import.meta.url),"utf8"));
const fixture=await read("./🧫️selected-core-manifest.json"), schema=await read("./🧬️selected-core-manifest.schema.json");
const ajv=new Ajv(), validate=ajv.compile(schema), validateOutput=ajv.compile(await read("./🧬️selected-core-output.schema.json"));assert(validate(fixture),JSON.stringify(validate.errors));
const path=new URL("./🗑️generated/selected-core-fixture.gz",import.meta.url);
const hex=bytes=>Buffer.from(bytes).toString("hex"), sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const results=[];
try {
 for(const row of fixture.cases){
  const selected=fixture.profiles[row.profile], raw=Buffer.from(selected.raw,"base64"), zipped=gzipSync(raw,{mtime:0});
  assert(WebAssembly.validate(raw));assert.deepEqual(gunzipSync(zipped),raw);
  let input=zipped;if(row.kind==="malformed")input=Buffer.from([1,2,3]);if(row.kind==="truncated")input=zipped.subarray(0,zipped.length-4);
  await writeFile(path,input);const controller=new AbortController();let progress=0;
  const expected={profile:row.kind==="profile"?"prototype":row.profile,core:selected.core,bytes:row.kind==="length"?raw.length+1:raw.length,sha256:row.kind==="sha"?"0".repeat(64):sha(raw)};
  const args={profile:row.profile,expected,generation:fixture.generation,gzipPath:path,signal:controller.signal,maxCompressedBytes:row.kind==="compressed-cap"?input.length-1:1024,maxDecodedBytes:row.kind==="decoded-cap"?raw.length-1:1024,onProgress:()=>{progress++;if(row.kind==="cancel")controller.abort(Error("cancelled"));}};
  if(row.kind==="ok"){
   const result=await inspectSelectedCore(args);assert(validateOutput(result),JSON.stringify(validateOutput.errors));
   assert.deepEqual(result.generation,fixture.generation);assert.equal(result.profile,row.profile);assert.equal(result.core,selected.core);
   assert.deepEqual(result.selected,{bytes:raw.length,sha256:sha(raw),blake3:hex(blake3(raw))});
   assert.deepEqual(result.gzip,{bytes:zipped.length,blake3:hex(blake3(zipped))});
   assert(result.observations.compressedMaxChunk<=65536);assert(progress>0);results.push(row.name+": accepted");
  } else { await assert.rejects(inspectSelectedCore(args),row.name);if(row.kind==="cancel")assert(progress>0);results.push(row.name+": rejected"); }
 }
} finally { await rm(path,{force:true}); }
console.log(JSON.stringify({oracle:"Node crypto + zlib + noble BLAKE3",results}));
