import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{dirname,join}from"node:path";
import Ajv from"ajv";
import{loadProductFunctionsV1}from"../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import{snapshotCargoInputV1,snapshotLockConcurrencyV1,snapshotLockRootsV1,scopedSnapshotLockRootsV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import cases from"./concurrency.json"with{type:"json"};

test("funded workers bound actual scoped and full Cargo settlement",async()=>{
 using database=new Database(":memory:");expect(new Ajv({strict:true}).validate(schema.definitions.ConcurrencyFixture,cases)).toBe(true);
 const oracle=database.query("select case when ?1 is null or ?2 is null or ?1<>?2 or ?5<=0 then 1 else min(coalesce(?6,4),4,?3,?4) end peak");
 for(const row of cases){
  const environment={SEMIO_HOST_CAPACITY_GRANT:row.claimed??undefined},read=()=>{if(row.claimed==="throws")throw Error("malformed");return row.grant??undefined;};
  const {settleSnapshotCargoLocksV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["snapshotLockConcurrencyV1","settleSnapshotCargoLocksV1"],{policy:schema.definitions.Policy.const,schema,process:{env:environment,pid:1},readLiveHostCapacityReservationV1:read,readHostCapacityPolicyV1:()=>({}),buildPolicy:{hostCapacity:{}},snapshotCargoInputV1,snapshotLockRootsV1:(files:string[])=>{expect(files.every(snapshotCargoInputV1)).toBe(true);return snapshotLockRootsV1(files);},scopedSnapshotLockRootsV1:(input:Parameters<typeof scopedSnapshotLockRootsV1>[0])=>{expect(input.files.every(snapshotCargoInputV1)).toBe(true);return scopedSnapshotLockRootsV1(input);},noteScriptProcessProgressV1:()=>{},digestOf:()=>null,dirname,join});
  const files=[...Array.from({length:5},(_,i)=>[`w${i}/Cargo.toml`,`w${i}/Cargo.lock`]).flat(),"w0/src/lib.rs","unrelated/image.png"],manifests=files.filter(path=>path.endsWith("Cargo.toml"));let active=0,peak=0,calls=0;
  await settleSnapshotCargoLocksV1({stage:"/stage",files,signal:new AbortController().signal,language:"en",memo:false,...row.requested===null?{}:{concurrency:row.requested},...row.scoped?{scope:{manifests,workspaceManifest:(_stage:string,path:string)=>path}}:{},ensure:async()=>{calls++;active++;peak=Math.max(peak,active);await new Promise(done=>setTimeout(done,5));active--;return"current";}});
  const expected=oracle.get(row.claimed,row.grant?.id??null,row.grant?.jobs??0,row.grant?.cpu??0,row.grant?.reservedMegabytes??0,row.requested)as{peak:number};
  expect(peak,row.id).toBe(row.peak);expect(peak,row.id).toBe(expected.peak);expect(calls).toBe(5);
 }
});

test("invalid ceilings still refuse and cancellation stops settlement",async()=>{
 expect(snapshotLockConcurrencyV1(4,{SEMIO_HOST_CAPACITY_GRANT:"nonexistent-grant",SEMIO_HOST_CAPACITY_PLAN:"not-json"})).toBe(1);
 const {settleSnapshotCargoLocksV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["snapshotLockConcurrencyV1","settleSnapshotCargoLocksV1"],{policy:schema.definitions.Policy.const,schema,process:{env:{},pid:1},readLiveHostCapacityReservationV1:()=>undefined,readHostCapacityPolicyV1:()=>({}),buildPolicy:{hostCapacity:{}},snapshotCargoInputV1,snapshotLockRootsV1,scopedSnapshotLockRootsV1,digestOf:()=>null,dirname,join});
 const stop=new AbortController(),input={stage:"/stage",files:["Cargo.toml","Cargo.lock"],signal:stop.signal,language:"en",memo:false,ensure:async()=>"current"};
 for(const concurrency of [0,5,1.5,NaN])await expect(settleSnapshotCargoLocksV1({...input,concurrency})).rejects.toThrow("concurrency outside policy");
 stop.abort(Error("cancelled"));await expect(settleSnapshotCargoLocksV1(input)).rejects.toThrow("cancelled");
});
