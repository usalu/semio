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

test("native dev dispatcher runs the raw route with an issued reader",async()=>{
 const repository=await privateRepositoryWorkspaceV1();await repository.requireIsolated();const root=repository.root,owner="os-dev:bim:react",scratch=await repository.scratch("raw-route-"),output=join(scratch,"out");
 const source=await repository.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"cache:entry",0);
  return withViteStorageV1(root,"release",owner,original,control,async(store,layout,temporary)=>{
   const file=join(temporary,"source.js");await writeFile(file,vector.content);
   await withRepositoryArtifactDestinationV1({workspace:root,invocation:original,storage:store.storage,control:store.control,directory:layout.output},destination=>stageRepositoryArtifacts(destination,owner,new Map([[vector.path,file]])));
   return layout.output;
  });
 },{maximumElapsedMilliseconds:110000});
 const args=["dev","browser-pack","bim",source,output,"--raw"];
 const { rootDevBrowserModeV1 }=await import(join(library,"🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts"));
 expect(rootDevBrowserModeV1(args,{SEMIO_BUILD_MODE:"release"})).toBe("release");
 const { DevScript }=await import(join(library,"🎛️commands/🛠️dev/🟦️.ts"));
 await repository.invoke(async original=>{expect(original.capabilities.arguments).toEqual(["repo",...args]);await new DevScript(library,root,original).run(args.slice(1));},{arguments:args,maximumElapsedMilliseconds:110000});
 expect(await readFile(join(output,vector.path),"utf8")).toBe(vector.content);
 const receipt=JSON.parse(await readFile(output+".json","utf8"));expect(receipt).toMatchObject({product:"bim",source,output,files:[{path:vector.path,size:vector.size,sha256:vector.sha256}]});
 await rm(scratch,{recursive:true,force:true});
},120000);
