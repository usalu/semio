import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";

const processRoot=resolve("🧰️framework/🔨️modules/🏃️process");
const cacheRoot=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const pool=await import(join(cacheRoot,"🧵️lane/🏊️pool/🟦️.ts"));
const laneApi=await import(join(cacheRoot,"🧵️lane/🟦️.ts"));
const retention=await import(join(cacheRoot,"🧵️lane/📤️retention/🟦️.ts"));
const storage=await import(join(processRoot,"📦️artifacts/🏗️native-build/💾️storage/🟦️.ts"));
const routing=await import(join(processRoot,"🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const leases=await import(join(processRoot,"🔒️leases/🟦️.ts"));
const layout=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🟦️.ts"));

test("an owned pool lane retains only under the live issued writer and expires",async()=>{
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated");
 mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"lh-")),poolRoot=join(root,"u"),shared=layout.repositoryCompilerLayoutV1(root,"release").buildDirectory,policy={version:1 as const,root,leaseDirectory:join(root,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100};
 const port={...storage.ordinaryNativeStoragePortV1(),withOperation:async(control:any,run:any)=>run(control),withJournal:async(control:any,run:any)=>run(control),observe:async()=>({root,identity:"ticket-owned-lane",maximumPhysicalBytes:100}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
 let saved:(control:any)=>boolean=()=>true,id="",validWriter:any;
 try{
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"fixture:lane-hold",maximumElapsedMilliseconds:0},{fixture:"lane-hold"},Date.now()),async invocation=>{
  const top=routing.createIssuedResourceControlV1(invocation,"ticket:top",600000),owner=routing.createRequestedIssuedResourceControlV1(top,500000),foreign=routing.createRequestedIssuedResourceControlV1(top,400000);
  const reservation=await storage.acquireNativeStorageV1({policy,control:owner,port,owner:"ticket",kind:"compiler-workspace",bytes:10});
  const lane=await pool.acquirePooledLaneV1(poolRoot,{crates:["ticket-fixture"],quotaBytes:Number.MAX_SAFE_INTEGER});id=lane.paths.id;
  await retention.withLaneRetentionV1({lane,shared,language:"en"},async()=>{
   let live=true;
   const holdForRestart=(writer:any):boolean=>{if(!live)return false;try{routing.requireIssuedResourceControlRefinementV1(owner,writer);leases.checkResourceLeaseControl(owner);leases.checkResourceLeaseControl(writer);storage.requireNativeStorageReservationV1(reservation,writer);return laneApi.holdLaneV1(poolRoot,lane.paths.id,Date.now());}catch{return false;}};
   saved=holdForRestart;
   try{await routing.withRequestedIssuedResourceControlV1(owner,300000,async writer=>{
    validWriter=writer;expect(holdForRestart(foreign)).toBe(false);expect(laneApi.readLaneV1(poolRoot,id)?.holdUntilMs).toBeUndefined();
    expect(holdForRestart(writer)).toBe(true);expect(laneApi.readLaneV1(poolRoot,id)?.holdUntilMs).toBeGreaterThan(Date.now());
   });}finally{live=false;}
  });
  expect(saved(owner)).toBe(false);expect(saved(validWriter)).toBe(false);
  const now=Date.now(),held=laneApi.readLaneV1(poolRoot,id)!;
  expect(pool.readPoolV1(poolRoot,now).find((row:any)=>row.id===id)).toMatchObject({held:true,retained:true});
  expect(pool.readPoolV1(poolRoot,held.holdUntilMs!).find((row:any)=>row.id===id)).toMatchObject({held:false,retained:false});
  const again=await pool.acquirePooledLaneV1(poolRoot,{crates:["ticket-fixture"],quotaBytes:Number.MAX_SAFE_INTEGER});
  expect(again.paths.id).toBe(id);expect(again.choice).toBe("warm");again.release();
  expect(laneApi.readLaneV1(poolRoot,id)?.holdUntilMs).toBeUndefined();
 });
 }finally{rmSync(root,{recursive:true,force:true});}
});
