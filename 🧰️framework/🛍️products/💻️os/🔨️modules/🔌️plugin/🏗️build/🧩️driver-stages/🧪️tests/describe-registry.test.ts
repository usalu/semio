/** 🔒️ A direct retained describe lends the exact verified snapshot to the registry. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync, mkdtempSync, mkdirSync, rmSync, writeFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { withCheckoutSnapshotV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { createIssuedResourceControlV1, createScriptProcessEnvelope, withScriptProcessEnvelope } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withManagedCheckoutCargoRegistrySourceV1, withRepositoryCargoRegistryReadyV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts";
import cases from "./🔣️describe-registry.json" with { type: "json" };
import {prepareSnapshotEmitterV1} from "../snapshot-emitter.ts";

test("direct retained describe attaches the exact managed registry scope", async () => {
 const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
 if (!output) throw Error("Ticket output required");
 const base = realpathSync(mkdtempSync(join(output, "registry-"))), live = join(base, "live"), previous = process.env.SEMIO_LAND_CACHE;
 mkdirSync(live); writeFileSync(join(live, "source"), "real snapshot input"); process.env.SEMIO_LAND_CACHE = join(base, "cache");
 const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
 const entry = "async function runRepositoryComponentDriverV1" + source.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0] + "\n}";
 const code = new Bun.Transpiler({ loader: "ts" }).transformSync(entry);
 const db = new Database(":memory:");
 try {
  await withCheckoutSnapshotV1({workspace:live, entries:["source"], environment:{SEMIO_LAND_CACHE:process.env.SEMIO_LAND_CACHE}, retention:{retained:20,minimumFreeBytes:0}}, async snapshot => {
   await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"describe-registry-test",maximumElapsedMilliseconds:30000},{},Date.now()), async invocation => {
    const control = createIssuedResourceControlV1(invocation,"describe-registry-test",0);
    for (const row of cases) {
     const predicted = db.query("SELECT (?1='write' AND NOT ?2 AND NOT ?3) AS scope, NOT (?4 AND ?1='write' AND NOT ?2 AND NOT ?3) AS build").get(row.mode,Number(row.cut),Number(row.proof),Number(row.wrongRoot)) as {scope:number;build:number};
     expect(Boolean(predicted.scope),row.name).toBe(row.scope); expect(Boolean(predicted.build),row.name).toBe(row.build);
     let entered=false,built=false,inRegistry=false,sealed=false;const request=Object.freeze({id:"nonce"});
     const job={attempt:async(_control:unknown,verify:(request:unknown)=>Promise<boolean>)=>({request,settle:async()=>{if(!await verify(request))throw Error("missing reply");sealed=true;return 0;}}),selected:()=>{if(!sealed)throw Error("unsealed");return request;},requests:()=>[request],release:()=>{}};
     const names=["readNativeCallerAuthorityV1","runRepositoryComponentDriverRootedV1","checkoutSnapshotOfV1","lstatSync","captureRepositoryComponentSnapshotV1","holdCheckoutSnapshotV1","basename","requireCheckoutSnapshotRootV1","isConcurrentEditV1","forgetCheckoutSnapshotStepV1","snapshotStepOwnerV1","withPreparedPlaygroundProductsV1","withManagedCheckoutCargoRegistrySourceV1","planEmitterJobV1","repositoryCachePartitionRootDataV1","machinePathV1","withAcceptedPhysicalCleanupV1","createDescriptorEmitterReleaseJobV1","prepareSnapshotEmitterV1","descriptorEmitterReleaseReplyExistsV1","withDescriptorEmitterV1","withDescriptorEmitterTaskV1","withOrdinaryDescriptorLaneV1","ensureFreshDescriptorEmitterV1","beginAcceptedPhysicalCleanupV1","checkAcceptedPhysicalCleanupV1","readAcceptedPhysicalCleanupV1","retireArtifactDirectoriesV1","descriptorEmitterReleaseArtifactRequestV1"];
     const run=new Function(...names,code+";return runRepositoryComponentDriverV1")(
      ()=>({sourceRoot:live}),async(_workspace:string,root:string,_mode:unknown,_plan:unknown,opts:{releaseEmitter?:typeof job;snapshotRelease?:boolean})=>{expect(root).toBe(snapshot.root);expect(inRegistry).toBe(row.scope);if(!row.cut){expect(opts.snapshotRelease).toBe(true);expect(opts.releaseEmitter?.selected()).toBe(request);}built=true;return "built";},()=>true,()=>({isDirectory:()=>true}),async()=>{throw Error("unexpected capture");},async()=>{},(p:string)=>p.split("/").at(-1),async()=>({digest:snapshot.digest}),()=>false,async()=>{},()=>({}),async(_r:unknown,_i:unknown,_c:unknown,body:()=>Promise<unknown>)=>body(),
      async(workspace:string,digest:string,actual:typeof invocation,issued:typeof control,body:(value:{root:string;digest:string})=>Promise<unknown>)=>{entered=true;return withManagedCheckoutCargoRegistrySourceV1(workspace,digest,actual,issued,async held=>{if(!row.wrongRoot)expect(()=>withRepositoryCargoRegistryReadyV1({workspace:live,sourceRoot:snapshot.root,invocation:actual,control:issued,requests:[{manifest:join(live,"outside.toml"),cwd:live,args:[]}],environment:{}} as any,async()=>{},async()=>{},async()=>{})).toThrow("Repository-owned Cargo ready Source required");inRegistry=true;try{return await body(row.wrongRoot?{...held,root:live}:held);}finally{inRegistry=false;}});},
      ()=>undefined,()=>"/products",()=>"/leases",async(_c:unknown,_o:unknown,body:(enrollment:unknown,control:unknown)=>Promise<unknown>)=>body({},control),()=>job,prepareSnapshotEmitterV1,async()=>true,async(_w:unknown,_i:unknown,_c:unknown,body:(emitter:unknown)=>Promise<unknown>)=>body({}),async(_e:unknown,_i:unknown,body:()=>Promise<unknown>)=>body(),async(_w:unknown,root:string,digest:string,_i:unknown,_c:unknown,body:(lane:unknown)=>Promise<unknown>)=>{expect([root,digest]).toEqual([snapshot.root,snapshot.digest]);expect(inRegistry).toBe(row.scope);return body({});},async(_w:unknown,_i:unknown,_c:unknown,_log:unknown,actual:unknown,root:string)=>{expect(actual).toBe(request);expect(root).toBe(snapshot.root);},async()=>{},()=>{},()=>({cleanupSignal:new AbortController().signal}),async()=>({held:[]}),()=>({path:"/private"}),
     );
     const options={invocation,control,environment:{},log:()=>{},snapshotSources:snapshot.root,describeMode:row.mode,...row.cut?{preparedCut:{}}:{},...row.proof?{sourceProof:{root:snapshot.root,digest:snapshot.digest}}:{}};
     let failed=false;try{await run(live,"release",{},options);}catch(error){if(row.build)throw error;failed=true;}
     expect(failed,row.name).toBe(!row.build);expect(entered,row.name).toBe(row.scope);expect(built,row.name).toBe(row.build);
    }
   });
  });
 } finally { db.close(); if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;rmSync(base,{recursive:true,force:true}); }
}, 30000);
