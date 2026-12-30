import { test, expect } from "bun:test";
import { join } from "node:path";
import vector from "./bim-raw-issued-reader-vectors.json" with { type: "json" };
import { writeFile, readFile, lstat, rm } from "node:fs/promises";
const library=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const processRoot=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript");
const { declareLibraryBuildTestEnvelopeV1 }=await import(join(library,"🧪️testing/🪪️native-birth/🟦️.ts"));
declareLibraryBuildTestEnvelopeV1({suite:"vite-processes"});
const { privateRepositoryWorkspaceV1 }=await import(join(library,"🧪️testing/🧫️private-repository/🟦️.ts"));
const { withViteStorageV1, withViteArtifactV1 }=await import(join(library,"⚡️caching/🌐️vite/💾️storage/🟦️.ts"));
const { stageRepositoryArtifacts, withRepositoryArtifactDestinationV1 }=await import(join(library,"⚡️caching/📦️artifacts/🟦️.ts"));
const { exportRawViteArtifactV1 }=await import(join(library,"🎛️commands/🛠️dev/🌐️browser-pack/📤️raw/🟦️.ts"));
const { createIssuedResourceControlV1 }=await import(join(processRoot,"🧭️routing/🟦️.ts"));

for(const tamper of [false,true]) test(`raw export under real isolated Vite reader: ${tamper ? "tampering fails closed" : "declared bytes exported"}`,async()=>{
 const repository=await privateRepositoryWorkspaceV1(); await repository.requireIsolated(); let checked=false;
 const run=repository.invoke(async original=>{
  const root=repository.root,owner="os-dev:bim:react",mode="release",control=createIssuedResourceControlV1(original,"cache:entry",0);
  await withViteStorageV1(root,mode,owner,original,control,async(store,layout,temporary)=>{
   const source=join(temporary,"source.js");await writeFile(source,"export const value = 7;\n");
   await withRepositoryArtifactDestinationV1({workspace:root,invocation:original,storage:store.storage,control:store.control,directory:layout.output},destination=>stageRepositoryArtifacts(destination,owner,new Map([["assets/app.js",source]])));
   const scratch=await repository.scratch("raw-test-"),output=join(scratch,"out"),phase=createIssuedResourceControlV1(original,"cache:entry",0);
   try {
    const reader=body=>withViteArtifactV1(root,mode,owner,original,phase,async artifact=>{const value=await body(artifact);if(tamper)await writeFile(join(artifact.path,"assets/app.js"),"tampered");return value;});
    let receipt; try {receipt=await exportRawViteArtifactV1(root,layout.output,output,reader,phase.signal);} catch(error) {expect(tamper).toBe(true);expect(await lstat(output).catch(()=>null)).toBeNull();expect(await lstat(output+".json").catch(()=>null)).toBeNull();checked=true;throw error;}
    expect(tamper).toBe(false);expect(await readFile(join(output,"assets/app.js"),"utf8")).toBe("export const value = 7;\n");expect(receipt.files).toEqual([{path:vector.path,size:vector.size,sha256:vector.sha256}]);expect(JSON.parse(await readFile(output+".json","utf8"))).toEqual(receipt);checked=true;
   } finally {await rm(layout.output,{recursive:true,force:true});await rm(scratch,{recursive:true,force:true});}
  });
 },{maximumElapsedMilliseconds:110000});
 if(tamper)await expect(run).rejects.toThrow(); else await run;
 expect(checked).toBe(true);
},120000);
