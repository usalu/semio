import{AsyncLocalStorage}from"node:async_hooks";
import{expect,test}from"bun:test";
import{loadProductFunctionsV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

for(const row of cases)test(`queued whole-image maintenance ${row.name} ${row.runs?"runs":"is refused"}`,async()=>{
 const consumerFrames=new AsyncLocalStorage<object>(),originalCacheStores=new AsyncLocalStorage<ReadonlyMap<string,{live:boolean}>>(),control={},steps:string[]=[],image={withExclusiveMaintenance:async(_request:unknown,body:(port:unknown,custody:object)=>Promise<unknown>)=>{steps.push("exclusive");return {acquired:true,value:await body(null,{kind:"kernel-ex",control})};},close:async()=>{steps.push("close");}};
 const{withRepositoryCacheImageExclusiveV1}=await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["withRepositoryCacheImageExclusiveV1"],{consumerFrames,originalCacheStores,validateJsonSchemaSubset:()=>[],requireIssuedResourceControlInvocationV1:()=>{},callerMachineWorkspaceV1:()=>"/w",repositoryCacheBudgetV1:()=>({}),requireRepositoryCachePartitionV1:(_budget:unknown,id:string)=>({directory:"d/"+id}),withRequestedIssuedResourceControlV1:(current:object,_wait:number,body:(control:object)=>unknown)=>body(current),openRepositoryCachePartitionV1:async()=>image});
 const chain=row.frames.reduce<object|undefined>((parent,id)=>({owner:{id},accepting:true,parent}),undefined);
 const call=()=>withRepositoryCacheImageExclusiveV1("/w","dependencies",{capabilities:{}},control,{version:1,mode:"queued",maximumWaitMilliseconds:1},async()=>"grown");
 const inFrames=()=>chain?consumerFrames.run(chain,call):call();
 const result=await originalCacheStores.run(new Map(row.live.map(id=>["d/"+id,{live:true}])),()=>Promise.resolve().then(inFrames).then(value=>value,()=>"refused"));
 expect(result).toBe(row.runs?"grown":"refused");
 if(row.name==="inside the diagnostics reader of a command"){
  expect(steps).toEqual([]);
  expect(await call()).toBe("grown");
  expect(steps).toEqual(["exclusive","close"]);
 }
});

for(const row of cases.filter(row=>!row.live.length))test(`a refused opening ${row.name} ${row.runs?"gets":"does not get"} the remedy of its partition`,async()=>{
 const consumerFrames=new AsyncLocalStorage<object>(),originalCacheStores=new AsyncLocalStorage<ReadonlyMap<string,never>>(),control={},invocation={capabilities:{}};let remedies=0;
 const{withRepositoryCacheStoreModeV1}=await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["withRepositoryCacheStoreModeV1"],{consumerFrames,originalCacheStores,requireCurrentRepositoryCacheStoreV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},requireOwner:()=>{},callerMachineWorkspaceV1:()=>"/w",repositoryCacheBudgetV1:()=>({}),requireRepositoryCachePartitionV1:(_budget:unknown,id:string)=>({directory:"d/"+id}),withRequestedIssuedResourceControlV1:(current:object,_wait:number,body:(control:object)=>unknown)=>body(current),profilePhaseV1:(_name:string,body:()=>unknown)=>body(),openHealedRepositoryCacheStoreImageV1:async()=>{throw new Error("full");},overflowRemedies:new Map([["dependencies",async()=>{remedies++;return false;}]]),enrollConsumer:(_frame:unknown,phase:object,body:(control:object)=>unknown)=>body(phase)});
 const chain=row.frames.reduce<object|undefined>((parent,id)=>({owner:{id,store:{invocation}},control,accepting:true,parent}),undefined);
 const call=()=>withRepositoryCacheStoreModeV1("create","/w","dependencies",invocation,control,async()=>{});
 await expect(Promise.resolve().then(()=>chain?consumerFrames.run(chain,call):call())).rejects.toThrow("full");
 expect(remedies).toBe(row.runs?1:0);
});
