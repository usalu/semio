import readyLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗂️byte-file-import/🧪️tests/🔣️catalog-ready.json";
import { byteFileUrl } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { test } from "bun:test";
import { strict as assert } from "node:assert";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "../../../../../../../✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json";
import { createByteFileStagingV1, trackSubmittedByteFileV1, retireSavedByteFilesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
import { byteFileSources } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { withActiveBrowserCustodyV1, withSavedBrowserByteCustodyV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { keepBrowserImagesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🫧️images/🟦️.ts";

test("a saved staged catalog mesh reopens through the World3d byte source", async () => {
  const vertices = fixture.bundle.mesh.vertices, binary = new Uint8Array(vertices.length * 4), b = new DataView(binary.buffer);
  vertices.forEach((value, i) => b.setFloat32(i * 4, value, true));
  const json = new TextEncoder().encode(JSON.stringify({ asset:{version:"2.0"}, buffers:[{byteLength:binary.length}], bufferViews:[{buffer:0,byteLength:binary.length}], accessors:[{bufferView:0,componentType:5126,count:vertices.length/3,type:"VEC3",min:[0,1,2].map(axis=>Math.min(...vertices.filter((_,i)=>i%3===axis))),max:[0,1,2].map(axis=>Math.max(...vertices.filter((_,i)=>i%3===axis)))}], meshes:[{primitives:[{attributes:{POSITION:0}}]}], nodes:[{mesh:0}], scenes:[{nodes:[0]}], scene:0, extras:{padding:"x".repeat(70000)} }));
  const n = (json.length + 3) & ~3, glb = new Uint8Array(28+n+binary.length), view = new DataView(glb.buffer);
  glb.set([103,108,84,70]); view.setUint32(4,2,true); view.setUint32(8,glb.length,true); view.setUint32(12,n,true); glb.set([74,83,79,78],16); glb.fill(32,20,20+n); glb.set(json,20); view.setUint32(20+n,binary.length,true); glb.set([66,73,78,0],24+n); glb.set(binary,28+n);
  const factory = new IndexedDbDouble().factory, store = browserBlobStore({factory}), staging = createByteFileStagingV1(store), control = {signal:new AbortController().signal,progress() {}};
  const url = await staging.keepVerified(new Blob([glb]), {byteSize:glb.length,contentBlake3:Buffer.from(blake3(glb)).toString("hex")}, control);
  const file = staging.submit(url)!;
  const records = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = {request: async (name:string, _options:unknown, run:(lock:unknown)=>Promise<unknown>) => run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
  const library = browserLibraryV1(records,store,()=>"fixture",locks);
  assert.equal(await library.create("Fixture","s.puzzle.5d"), "fixture");
  const checkpoint = new TextEncoder().encode(JSON.stringify({representation:url}));
  await withActiveBrowserCustodyV1(records,locks,"fixture",async ({custody}) => {
    const hashes = await keepBrowserImagesV1(store,"fixture",[url.slice("semio-blob:".length)],undefined,undefined,undefined,undefined,custody);
    assert.deepEqual(new Set(hashes),file.hashes);
    assert.equal((await records.write("fixture",checkpoint,null,{custody,references:hashes})).ok,true);
  });
  assert.deepEqual(new Set(await records.references("fixture")),file.hashes);
  await staging.release();
  const owner = {}; trackSubmittedByteFileV1(owner,file);
  await retireSavedByteFilesV1(owner,()=>records.references("fixture"),()=>true,
    (hashes, release) => withSavedBrowserByteCustodyV1(records,store,locks,"fixture",hashes,()=>true,release));
  assert.equal((await store.holders()).length,1);
  const stored = JSON.parse(new TextDecoder().decode((await records.read("fixture"))!.bytes));
  const reopened = browserBlobStore({factory}), source = byteFileSources(() => ({store:reopened,missing:async()=>undefined}));
  const release = source.retain(stored.representation), object = await source.load(stored.representation), bytes = new Uint8Array(await (await fetch(object)).arrayBuffer());
  assert.deepEqual(bytes,glb);
  const parsed = await new GLTFLoader().parseAsync(bytes.buffer, ""), mesh = parsed.scene.children[0] as any;
  assert.equal(mesh.geometry.attributes.position.count,vertices.length/3);
  for (let i=0;i<vertices.length;i++) assert.equal(mesh.geometry.attributes.position.array[i], Math.fround(vertices[i]));
  release(); await library.remove("fixture"); await library.purge("fixture"); assert.deepEqual(await store.holders(), []); records.close();
});


test("an absent saved reference does not prove durable blob custody", async () => {
  const factory = new IndexedDbDouble().factory, store = browserBlobStore({factory,budget:0}), records = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = {request: async (name:string, _options:unknown, run:(lock:unknown)=>Promise<unknown>) => run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
  const library = browserLibraryV1(records,store,()=>"missing",locks); await library.create("Missing","s.puzzle.5d");
  const bytes = Uint8Array.from([1,2,3,4]), root = Buffer.from(blake3(bytes)).toString("hex"), url = byteFileUrl({root,byteSize:bytes.length})!;
  await withActiveBrowserCustodyV1(records,locks,"missing",async ({custody}) => {
    const missing: string[] = [];
    const hashes = await keepBrowserImagesV1(store,"missing",[url.slice("semio-blob:".length)],undefined,undefined,undefined,hash => missing.push(hash),custody);
    assert.deepEqual(missing,[root]); assert.deepEqual(hashes,[root]);
    assert.equal((await records.write("missing",new TextEncoder().encode(url),null,{custody,references:hashes})).ok,true);
  });
  const staging = createByteFileStagingV1(store), control = {signal:new AbortController().signal,progress() {}};
  const staged = await staging.keepVerified(new Blob([bytes]),{byteSize:bytes.length,contentBlake3:root},control);
  const file = staging.submit(staged)!; await staging.release();
  const secondStage = createByteFileStagingV1(store);
  const secondUrl = await secondStage.keepVerified(new Blob([bytes]),{byteSize:bytes.length,contentBlake3:root},control);
  const second = secondStage.submit(secondUrl)!; await secondStage.release();
  const owner = {}; trackSubmittedByteFileV1(owner,file); trackSubmittedByteFileV1(owner,second);
  await retireSavedByteFilesV1(owner,()=>records.references("missing"),()=>true);
  assert.equal((await store.holders()).length,2,"missing proof never releases a pick");
  await assert.rejects(retireSavedByteFilesV1(owner,()=>records.references("missing"),()=>true,async()=>{throw Error("inaccessible custody");}),/inaccessible custody/);
  assert.equal((await store.holders()).length,2,"inaccessible custody keeps both picks");
  await retireSavedByteFilesV1(owner,()=>records.references("missing"),()=>true,
    (hashes, release) => withSavedBrowserByteCustodyV1(records,store,locks,"missing",hashes,()=>true,release));
  assert.equal((await store.get(root))?.pinned,true,"the current document never held this previously absent root");
  assert.equal((await store.holders()).length,2,"both picks remain physically owned");
  await withActiveBrowserCustodyV1(records,locks,"missing",async ({custody}) => {
    const hashes = await keepBrowserImagesV1(store,"missing",[url.slice("semio-blob:".length)],undefined,undefined,undefined,undefined,custody);
    assert.equal((await records.write("missing",new TextEncoder().encode(url),1,{custody,references:hashes})).ok,true);
  });
  let live = true;
  const retiringBlobs = { hold: async (...args: Parameters<typeof store.hold>) => { const result = await store.hold(...args); live = false; return result; }, acknowledge: store.acknowledge };
  await retireSavedByteFilesV1(owner,()=>records.references("missing"),()=>live,
    (hashes, release) => withSavedBrowserByteCustodyV1(records,retiringBlobs,locks,"missing",hashes,()=>live,release));
  assert.equal((await store.holders()).length,3,"retired owner keeps both picks and the document holder");
  await retireSavedByteFilesV1(owner,()=>records.references("missing"),()=>true,
    (hashes, release) => withSavedBrowserByteCustodyV1(records,store,locks,"missing",hashes,()=>true,release));
  assert.equal((await store.holders()).length,1,"the exact document holder covers both picks");
  assert.deepEqual((await store.get(root))?.bytes,bytes);
  await library.remove("missing"); await library.purge("missing"); records.close();
});


test("document custody proves a shared multi-chunk tree in bounded batches", async () => {
  const factory = new IndexedDbDouble().factory, store = browserBlobStore({factory,budget:0}), records = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = {request: async (name:string, _options:unknown, run:(lock:unknown)=>Promise<unknown>) => run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
  const library = browserLibraryV1(records,store,()=>"batch",locks); await library.create("Batch","s.puzzle.5d");
  const bytes = new Uint8Array(readyLaw.meshChunks*65536); for(let i=0;i<readyLaw.meshChunks;i++) bytes[i*65536] = i+1;
  const staging = createByteFileStagingV1(store), url = await staging.keep(new Blob([bytes]),{signal:new AbortController().signal,progress(){}}), file = staging.submit(url)!; await staging.release();
  await withActiveBrowserCustodyV1(records,locks,"batch",async ({custody}) => {
    const hashes = await keepBrowserImagesV1(store,"batch",[url.slice("semio-blob:".length)],undefined,undefined,undefined,undefined,custody);
    assert.equal((await records.write("batch",new TextEncoder().encode(url),null,{custody,references:hashes})).ok,true);
  });
  const batches: number[] = [], counted = { hold: async (...args: Parameters<typeof store.hold>) => { batches.push(args[1].length); return store.hold(...args); } };
  const owner = {}; trackSubmittedByteFileV1(owner,file);
  await retireSavedByteFilesV1(owner,()=>records.references("batch"),()=>true,
    (hashes,release)=>withSavedBrowserByteCustodyV1(records,counted,locks,"batch",hashes,()=>true,release));
  assert.ok(batches.length>1); assert.ok(batches.every(count=>count<=readyLaw.proofBatch)); assert.equal((await store.holders()).length,1);
  await library.remove("batch"); await library.purge("batch"); records.close();
});
