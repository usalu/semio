/** 🧭️ Contract: once generation 1 of the rust partition is open, authored paths keep naming the stable generation-0 base (the nx.json declaration is accepted), while every consumer that names the partition as data (partition root, tool resolution, fullness probe) resolves the current generation.
 * @see ../../📦️budget/📂️paths/🟦️.ts
 * @see ../../🔌️nx/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendNativeImageGenerationEventV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧭️generation/🟦️.ts";
import {repositoryCachePartitionRelativePathV1,repositoryCachePartitionRootDataV1} from "../../📦️budget/📂️paths/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../📦️budget/🟦️.ts";
import {readAuthoredNxCacheDirectoryV1} from "../../🔌️nx/🟦️.ts";
import {fullImageOfV1} from "../../📦️budget/🖼️full/🟦️.ts";
import {findToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/📖️registry/🟦️.ts";
import {resolveToolV1,systemToolHostV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🔎️resolve/🟦️.ts";

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
test("with generation 1 open the authored nx path stays valid and data roots name generation 1",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"generation-consumers-")));scratch.push(base);
 const workspace=join(base,"w"),state=join(base,"s");mkdirSync(workspace);mkdirSync(state);
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
 try{
  const declared=repositoryPartitionBaseDirectoryV1(workspace,"rust");
  mkdirSync(declared,{recursive:true});
  expect(repositoryCachePartitionRootDataV1(workspace,"rust")).toBe(join(declared,"m"));
  expect(readAuthoredNxCacheDirectoryV1(workspace,repositoryCachePartitionRelativePathV1("rust").replace(/\/m$/u,"/m/nx/artifacts"))).toBe(join(declared,"m/nx/artifacts"));
  appendNativeImageGenerationEventV1(declared,{type:"opened",generation:0,capacityBytes:1,atMs:1});
  appendNativeImageGenerationEventV1(declared,{type:"opened",generation:1,capacityBytes:1,atMs:2});
  expect(repositoryCachePartitionRootDataV1(workspace,"rust")).toBe(join(declared+".g1","m"));
  expect(readAuthoredNxCacheDirectoryV1(workspace,".cache/b/r/m/nx/artifacts")).toBe(join(declared,"m/nx/artifacts"));
  expect(repositoryCachePartitionRootDataV1(workspace,"tools")).not.toContain(".g1");
  const binary=join(declared+".g1","m","cargo/home/bin/wasm-bindgen"),host=systemToolHostV1(workspace,{PATH:""}),present=new Set([binary]);
  const found=resolveToolV1(findToolV1("wasm-bindgen")!,{...host,platform:"darwin",exists:path=>present.has(path),isExecutable:path=>present.has(path)});
  expect(found.command).toBe(binary);
  const stale=new Set([join(declared,"m","cargo/home/bin/wasm-bindgen")]);
  expect(resolveToolV1(findToolV1("wasm-bindgen")!,{...host,platform:"darwin",exists:path=>stale.has(path),isExecutable:path=>stale.has(path)}).command).toBeNull();
  const full=fullImageOfV1(workspace,{paths:[join(declared+".g1","m","u","x")],mounted:()=>true,measure:mount=>mount,space:()=>({sizeBytes:100,usedBytes:100,freeBytes:0})});
  expect(full?.filledBy).toBe(join(declared+".g1","m"));
 }finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;}
});
