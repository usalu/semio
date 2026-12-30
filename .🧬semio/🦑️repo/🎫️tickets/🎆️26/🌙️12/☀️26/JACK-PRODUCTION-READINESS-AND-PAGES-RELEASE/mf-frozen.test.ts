import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "@semio-tech/process/routing";
const root=resolve(import.meta.dir,"../../../../../../.."),library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),framework=join(root,"🧰️framework/🔨️modules/🏃️process");
const {captureCheckoutSnapshotV1}=await import(join(framework,"🏗️build/📸️checkout-snapshot/🟦️.ts"));
const {createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts"));
const {withFrozenReleaseSourceLaneV1}=await import(join(library,"⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts"));
const {buildRepositoryWasmWebV1,resolveRepositoryWasmSourceV1}=await import("./🗑️generated/mf/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts");
test("native Wasm producer receives only its exact live frozen checkout",async()=>{
 const box=realpathSync(mkdtempSync(join(import.meta.dir,"🗑️generated","mf-cut-"))),workspace=join(box,"w"),old=process.env.SEMIO_LAND_CACHE;const cache=join(import.meta.dir,"🗑️generated","mf-c");process.env.SEMIO_LAND_CACHE=cache;mkdirSync(workspace);for(const dir of ["owner","component"])mkdirSync(join(workspace,dir));for(const file of ["Cargo.toml","owner/Cargo.toml","component/Cargo.toml"])writeFileSync(join(workspace,file),"[package]\nname = \"fixture\"\nversion = \"0.0.0\"\n");
 try{const snapshot=await captureCheckoutSnapshotV1({workspace,entries:["Cargo.toml","owner","component"]});
  for(const valid of [true,false]){const digest=valid?snapshot.digest:"0".repeat(64),caps=createNativeBuildCallerCapabilitiesV1(workspace,["dev","browser-site","trinity-jack","release","--component-source="+digest],"semio",{...process.env,SEMIO_BUILD_MODE:"release"});let seen:any;
   const run=withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:frozen-wasm",maximumElapsedMilliseconds:30000},caps,Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"site:preview",0);await withFrozenReleaseSourceLaneV1(workspace,snapshot,invocation,control,async lane=>{await buildRepositoryWasmWebV1({invocation,producer:"browser-module",control,rsDir:join(workspace,"owner"),componentDir:join(workspace,"component"),consume:async()=>{},pkg:{name:"fixture",files:[],main:"x",module:"x",types:"x"},releaseSourceCut:lane} as never,{resolveRepositoryWasmSourceV1:async(_a:any,_b:any,_c:any,env:any)=>{seen={run:JSON.parse(env.SEMIO_RUN_SOURCE),source:await resolveRepositoryWasmSourceV1(_a,_b,_c,env)};throw Error("captured source")}} as never)});});
   await expect(run).rejects.toThrow(valid?"captured source":"Exact frozen Wasm source required");if(valid){expect(seen.run).toEqual({root:snapshot.root,origin:workspace,digest:snapshot.digest});expect(seen.source.root).toBe(snapshot.root);expect(seen.source.owner).toBe("owner");expect(seen.source.componentDir).toBe(join(snapshot.root,"component"));}else expect(seen).toBeUndefined();
  }
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(box,{recursive:true,force:true});rmSync(cache,{recursive:true,force:true})}
},60000);
