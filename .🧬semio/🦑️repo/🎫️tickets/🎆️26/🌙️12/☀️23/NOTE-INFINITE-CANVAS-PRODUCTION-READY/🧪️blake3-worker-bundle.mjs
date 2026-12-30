import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { blake3 } from "@noble/hashes/blake3.js";
import { Blake3Hasher } from "./🗑️generated/blake3-worker-bundle.mjs";
import { verifyAndCompileCore } from "./🧪️core-stream-verifier.mjs";
const hex = bytes => Buffer.from(bytes).toString("hex");
for (const length of [0,1,63,64,65,1023,1024,1025,8193]) {
  const bytes=Uint8Array.from({length},(_,index)=>(index*37+11)%256);
  for(const size of [1,63,257,1024]) {
    const hash=new Blake3Hasher();
    for(let i=0;i<bytes.length;i+=size)hash.update(bytes.subarray(i,i+size));
    assert.equal(hex(hash.digest()),hex(blake3(bytes)),length+" / "+size);
  }
}
const fixture=JSON.parse(readFileSync(new URL("./🧫️core-stream-integrity.json",import.meta.url),"utf8"));
const raw=Buffer.from(fixture.raw,"base64"),compressed=Buffer.from(fixture.compressed,"base64");
const identity={compressedBytes:compressed.length,decodedBytes:raw.length,compressedSha256:hex(blake3(compressed)),decodedSha256:hex(blake3(raw))};
const source=()=>new ReadableStream({start(c){c.enqueue(Uint8Array.from(compressed));c.close();}});
const metrics=()=>({compressedMaxChunk:0,compressedMaxQueued:0,decodedMaxChunk:0,decodedMaxQueued:0});
assert((await verifyAndCompileCore(source(),identity,()=>new Blake3Hasher(),new AbortController().signal,metrics())) instanceof WebAssembly.Module);
await assert.rejects(verifyAndCompileCore(source(),{...identity,decodedSha256:"0".repeat(64)},()=>new Blake3Hasher(),new AbortController().signal,metrics()));
console.log("bundled BLAKE3: 36 boundary/chunk comparisons, valid module and wrong identity passed");
