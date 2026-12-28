/** 🧭️ Contract: the rust partition is a plain directory, so the authored nx path, the data roots, the tool lookup and the full-image report all name the one declared directory; no consumer follows an image generation.
 * @see ../../📦️budget/📂️paths/🟦️.ts
 * @see ../../🔌️nx/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryCachePartitionRelativePathV1,repositoryCachePartitionRootDataV1} from "../../📦️budget/📂️paths/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../📦️budget/🟦️.ts";
import {readAuthoredNxCacheDirectoryV1} from "../../🔌️nx/🟦️.ts";
import {fullImageOfV1} from "../../📦️budget/🖼️full/🟦️.ts";
import {findToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/📖️registry/🟦️.ts";
import {resolveToolV1,systemToolHostV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🔎️resolve/🟦️.ts";

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
test("the authored nx path, data roots, tool lookup and the full-image report all name the declared plain partition directory",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"generation-consumers-")));scratch.push(base);
 const workspace=join(base,"w"),state=join(base,"s");mkdirSync(workspace);mkdirSync(state);
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
 try{
  const declared=repositoryPartitionBaseDirectoryV1(workspace,"rust");
  mkdirSync(declared,{recursive:true});
  expect(repositoryCachePartitionRootDataV1(workspace,"rust")).toBe(join(declared,"m"));
  expect(readAuthoredNxCacheDirectoryV1(workspace,repositoryCachePartitionRelativePathV1("rust").replace(/\/m$/u,"/m/nx/artifacts"))).toBe(join(declared,"m/nx/artifacts"));
  const binary=join(declared,"m","cargo/home/bin/wasm-bindgen"),host=systemToolHostV1(workspace,{PATH:""}),present=new Set([binary]);
  expect(resolveToolV1(findToolV1("wasm-bindgen")!,{...host,platform:"darwin",exists:path=>present.has(path),isExecutable:path=>present.has(path)}).command).toBe(binary);
  const full=fullImageOfV1(workspace,{paths:[join(declared,"m","u","x")],mounted:()=>true,measure:mount=>mount,space:()=>({sizeBytes:100,usedBytes:100,freeBytes:0})});
  expect(full?.filledBy).toBe(join(declared,"m"));
 }finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;}
});
