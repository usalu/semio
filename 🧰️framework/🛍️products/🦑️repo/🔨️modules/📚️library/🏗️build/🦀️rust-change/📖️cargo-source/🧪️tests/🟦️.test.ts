import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {test} from "node:test";
import {createRustCargoSourceReaderV1,cargoFingerprintRootsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const graph={byDirectory:new Map([fixture.crate,...fixture.nestedCrates].map(path=>[path,path]))};

test("coalesces overlapping mounts while preserving independent traversal boundaries",()=>inFixture(async root=>{
 const {directories,roots}=fixture.overlappingMounts;
 assert.deepEqual(cargoFingerprintRootsV1(fixture.crate,directories,graph),roots);
 const collect=async(paths:readonly string[])=>{
  const reader=createRustCargoSourceReaderV1(root,graph,undefined,fixture.limits),result=new Map<string,string>();
  for(const path of paths)for await(const file of reader.files(path))result.set(path+"/"+file.name,file.digest);
  return [...result].sort();
 };
 assert.deepEqual(await collect(roots),await collect([fixture.crate,...directories]));
}));
async function inFixture<T>(body:(root:string)=>Promise<T>):Promise<T>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cargo-source-"));
 try{
  for(const [name,text] of fixture.files){
   const path=join(root,name!);
   await mkdir(dirname(path),{recursive:true});await writeFile(path,text!);
  }
  return await body(root);
 }finally{await rm(root,{recursive:true,force:true});}
}

test("streams byte-identical hashes in the sorted crate walk order",()=>inFixture(async root=>{
 const reader=createRustCargoSourceReaderV1(root,graph,undefined,fixture.limits),framed=createHash("sha256"),order:string[]=[];
 for await(const file of reader.files(fixture.crate)){
  order.push(file.name);framed.update(file.name+"\0"+file.digest+"\n");
 }
 assert.deepEqual(order,fixture.order);
 assert.equal(framed.digest("hex"),fixture.framedSha256);
 assert.equal(await reader.digest("Cargo.toml"),fixture.rootManifestSha256);
 assert.equal(await reader.digest("Cargo.lock"),undefined);
}));

test("shares byte and entry limits across workspace and crate reads",()=>inFixture(async root=>{
 const collect=async(reader:ReturnType<typeof createRustCargoSourceReaderV1>)=>Array.fromAsync(reader.files(fixture.crate));
 const reader=createRustCargoSourceReaderV1(root,graph,undefined,{...fixture.limits,maximumBytes:12});
 await reader.digest("Cargo.toml");
 await assert.rejects(collect(reader),/cargo-source-bytes/);
 await assert.rejects(collect(createRustCargoSourceReaderV1(root,graph,undefined,{...fixture.limits,maximumEntries:2})),/cargo-source-entries/);
 await assert.rejects(collect(createRustCargoSourceReaderV1(root,graph,undefined,{...fixture.limits,maximumDepth:0})),/cargo-source-depth/);
}));

test("propagates cancellation and refuses a changed directory census",()=>inFixture(async root=>{
 const controller=new AbortController(),cancel=Error("cancel fingerprint");
 const cancelled=createRustCargoSourceReaderV1(root,graph,controller.signal,fixture.limits).files(fixture.crate);
 assert.equal((await cancelled.next()).done,false);
 controller.abort(cancel);
 await assert.rejects(cancelled.next(),error=>error===cancel);

 const changed=createRustCargoSourceReaderV1(root,graph,undefined,fixture.limits).files(fixture.crate);
 assert.equal((await changed.next()).done,false);
 await writeFile(join(root,fixture.crate,"new.rs"),"new");
 await assert.rejects(Array.fromAsync(changed),/cargo-source-changed/);
}));
