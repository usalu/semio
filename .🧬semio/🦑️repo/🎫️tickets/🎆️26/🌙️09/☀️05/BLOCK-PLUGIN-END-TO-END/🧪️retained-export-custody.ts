import { test } from "bun:test";
import { strict as assert } from "node:assert";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import { blake3 } from "@noble/hashes/blake3.js";
import { beginCurrentByteFileReadV1 } from "@semio-tech/framework/browser-bundle/document-query";
import { writeByteFile, byteFileUrl } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { deliverRetainedZipPlan } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

for (const mode of ["success", "missing", "corrupt", "stale"] as const) test(`retained catalog ${mode} uses the current exact blob tree`, async () => {
  const size=131_100, glb=new Uint8Array(size), v=new DataView(glb.buffer);
  glb.set([103,108,84,70]);v.setUint32(4,2,true);v.setUint32(8,size,true);v.setUint32(12,size-20,true);glb.set([74,83,79,78],16);glb.fill(32,20);
  const blobs: {hash:string;bytes:Uint8Array}[] = [];
  const file=await writeByteFile(glb.length,async(from,to)=>glb.slice(from,to),async parts=>{blobs.push(...parts);});
  const db=new IndexedDbDouble(), url=byteFileUrl(file)!, store=browserBlobStore({factory:db.factory,budget:0});
  const omitted=blobs.find(row=>row.hash!==file.root)!.hash;
  await store.pin("fixture",blobs.filter(row=>mode!=="missing"||row.hash!==omitted).map(row=>({...row,mediaType:"application/octet-stream"})));
  if(mode==="corrupt") db.corrupt("semio-blob-cache","pinned",omitted);
  const revision="ab".repeat(32), chunks:Uint8Array[]=[];let closed=0,aborted=0,identities=0;
  const signal=new AbortController().signal;
  const query=async (target:string) => JSON.stringify({version:1,revision:mode==="stale"&&target==="identity"&&++identities===2?"cd".repeat(32):revision,generation:"1",incarnation:"1",references:target==="identity"?[]:[url.slice("semio-blob:".length)]});
  const data=JSON.stringify({version:1,revision,entries:[{path:"catalog.json",text:"{}"},{path:"meshes/0.glb",reference:url}]});
  const run=deliverRetainedZipPlan("catalog.zip","application/zip",data,{signal,active:()=>true,
    beginRead: rev=>beginCurrentByteFileReadV1(query,async hash=>(await store.get(hash))?.bytes,{signal,active:()=>true},rev),
    sinkFactory:async()=>({write:async part=>{chunks.push(part.slice());},close:async()=>{closed++;},abort:async()=>{aborted++;}})});
  if(mode==="success"){
    await run;assert.equal(closed,1);assert.equal(aborted,0);
    const member=unzipSync(Buffer.concat(chunks))["meshes/0.glb"]!;assert.deepEqual(member,glb);
    assert.deepEqual(blake3(member),blake3(glb));
  }else{
    await assert.rejects(run,mode==="missing"?/blob.missing/:mode==="corrupt"?/blob.hash-mismatch/:/current-byte-references.changed/);
    assert.equal(closed,0);assert.equal(aborted,1);
  }
  await store.acknowledge("fixture");
});
