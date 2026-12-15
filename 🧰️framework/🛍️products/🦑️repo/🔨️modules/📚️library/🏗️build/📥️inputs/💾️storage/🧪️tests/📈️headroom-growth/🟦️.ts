/** 🧪️ Tests for the grow-and-retry of the graph writer's headroom gate. */
import{expect,test}from"bun:test";
import{AsyncLocalStorage}from"node:async_hooks";
import{evaluateGeneratedSourceV1,loadProductFunctionsV1,productClosureCodeV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import componentSchema from"../../🧬️schema/🔣️.json";
import fixture from"./🧫️fixtures/🔣️.json";

const shortfallOf=(availableBytes:number,requiredAvailableBytes:number)=>Object.assign(Error("Graph cache cannot admit original required publication headroom: "+JSON.stringify({availableBytes,requiredAvailableBytes})),{code:"graph-headroom-shortfall",headroom:{availableBytes,requiredAvailableBytes}});

async function writer(row:(typeof fixture.cases)[number]){
 const events:string[]=[],controller=new AbortController(),phase={signal:controller.signal},original={},growFailure=Error("grow refused"),quotaFailure=shortfallOf(1073741824,1073741824);let images=0,calls=0;
 const image={root:"/workspace/.cache/b/g/m",recheck:async()=>{}},store={root:image.root,image,invocation:original,recheck:image.recheck};
 const ports={schema:componentSchema,requireCurrentRepositoryBuildGraphConsumerV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},requireIssuedResourceControlRefinementV1:()=>{},requireRepositoryBuildGraphWriterV1:()=>{},writers:new AsyncLocalStorage(),datasets:new AsyncLocalStorage(),graphDatasetWorkspaceV1:(value:string)=>value,
  withRepositoryCommandCustodyV1:(_workspace:string,_image:unknown,body:()=>Promise<unknown>)=>body(),
  openRepositoryCachePartitionV1:async(_workspace:string,id:string)=>{if(id==="leases")return{recheck:async()=>{},close:async()=>{}};images++;return{root:image.root,recheck:async()=>{},close:async()=>{images--;}};},
  withRepositoryCacheStoreV1:async(_workspace:string,_id:string,_original:unknown,_control:unknown,body:Function)=>body(store,phase),
  acquireQueuedResourceLease:async()=>({release:()=>{}}),repositoryLeaseDirectoryV1:()=>"/workspace/.cache/b/l/m/data",buildGraphWriterResourceV1:()=>"writer",resolve:(value:string)=>value,randomBytes:()=>({toString:()=>"owner"}),
  quotaSchema:{definitions:{DefaultPolicy:{const:{minimumAvailableBytes:1073741824,maximumBytes:100,lowWaterBytes:50}}}},nativeStatfsSyncV1:()=>({bavail:1027203072,bsize:1}),
  maintainBuildGraphOptionalCachesV1:async()=>{const outcome=row.maintenance[calls++]!;events.push("maintenance");expect(images).toBe(1);if(outcome==="shortfall")throw shortfallOf(1027203072,1073741824);if(outcome==="quota")throw quotaFailure;return false;},
  growElasticImageForHeadroomV1:async(_workspace:string,_control:unknown,partition:string,shortfall:{requiredBytes:number;availableBytes:number})=>{events.push("grow");expect(images).toBe(0);expect(partition).toBe("graph");expect(shortfall).toEqual({requiredBytes:1073741824,availableBytes:1027203072});if(row.grow==="refused")throw growFailure;},
  ELASTIC_HEADROOM_PROTOCOL_V1:{maximumGrowAttempts:2},statSync:()=>({dev:1,ino:2}),openOriginalGraphLedgerV1:async()=>({observe:()=>({usedBytes:10}),close:()=>{}}),buildGraphOptionalRetirementDueV1:()=>false,createBuildGraphOptionalQuotaV1:()=>({})};
 const code=productClosureCodeV1(new URL("../../🟨️.mjs",import.meta.url),["withGraphFactWriterV1"],Object.keys(ports)).replace(/import\("\.\.\/\.\.\/🧹️cache-gc\/🚀️launch\/🟦️\.ts"\)/gu,"Promise.resolve({launchGraphOptionalCollectorV1:async()=>{}})"),fn=evaluateGeneratedSourceV1(code,"withGraphFactWriterV1",ports) as (...args:unknown[])=>Promise<number>;
 let error:string|null=null;
 try{await fn("/workspace",original,phase,async()=>{events.push("body");return 17;},"selection:"+"a".repeat(64));}catch(failure){error=failure===growFailure?"grow-refused":failure===quotaFailure?"quota":(failure as {code?:string}).code==="graph-headroom-shortfall"?"shortfall":String(failure);}
 return{events,error,images};
}

for(const row of fixture.cases)
 test("graph headroom gate "+row.id,async()=>{
  const{events,error,images}=await writer(row),count=(kind:string)=>events.filter(event=>event===kind).length;
  expect({maintenanceCalls:count("maintenance"),grows:count("grow"),bodyCalls:count("body"),error}).toEqual(row.expected);expect(images).toBe(0);
  if(row.id==="shortfallThenGrown")expect(events).toEqual(["maintenance","grow","maintenance","body"]);
 });

test("the headroom gate tags a shortfall with the observed headroom so the writer can grow the image",async()=>{
 const pressure={retainedOptionalBytes:274337269,availableBytes:1027203072,requiredAvailableBytes:1073741824,retiredBytes:0,retiredFiles:0},image={recheck:async()=>{},withExclusiveMaintenance:async(_request:unknown,body:Function)=>({acquired:true,value:await body({},{kind:"kernel-ex",control:{}})})},ports={repositoryCachePartitionNativeImageV1:()=>image,quotaSchema:componentSchema.definitions.OptionalQuota,schema:componentSchema,validateJsonSchemaSubset:()=>[],retireOptionalGraphHeadroomV1:async()=>pressure,requireNativePlatformImageWriterV1:()=>{}},
  run=(await loadProductFunctionsV1(new URL("../../🟨️.mjs",import.meta.url),["prepareBuildGraphOptionalHeadroomV1"],ports)).prepareBuildGraphOptionalHeadroomV1 as (...args:unknown[])=>Promise<boolean>,failure=(await run(image,{},{minimumAvailableBytes:1073741824}).catch(error=>error)) as Error&{code?:string;headroom?:unknown};
 expect(failure.message).toContain("Graph cache cannot admit original required publication headroom:");expect(failure.code).toBe("graph-headroom-shortfall");expect(failure.headroom).toEqual(pressure);
});
