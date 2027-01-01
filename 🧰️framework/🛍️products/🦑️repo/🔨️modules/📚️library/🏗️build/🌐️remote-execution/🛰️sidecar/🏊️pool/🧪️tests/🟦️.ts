import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./🔣️.json"with{type:"json"};
import{ownerPoolCrowdedV1,ownerPoolRestsV1,runPool}from"../🟦️.ts";
import policy from"../🧬️schema/🔣️.json"with{type:"json"};
import{validateJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{graphRefreshesItselfV1}from"../../🕸️graph/🔄️refresh/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

for(const item of fixture.cases)test(item.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),handed:(string|null)[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:item.origin,SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,run:async options=>{handed.push((options as {ownHost?:string}).ownHost??null);}});
 expect(handed).toEqual([item.ownHost]);
});

for(const item of fixture.starters)test(item.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),starts:boolean[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:item.origin,SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,...item.refreshesItself===null?{}:{refreshesItself:()=>item.refreshesItself as boolean},run:async options=>{starts.push((options as {starved?:unknown}).starved!==undefined);}});
 expect(starts).toEqual([item.starts??graphRefreshesItselfV1()]);
});

test("the authored policy is closed under its schema and no coordinator rests",()=>{
 expect(validateJsonSchemaSubset(policy.definitions.Policy,policy.policy,policy)).toEqual([]);
 expect(policy.policy.restingOrigins.filter(origin=>origin===fixture.cases[0]!.origin)).toEqual([]);
});

for(const item of fixture.resting)test(item.name,()=>{expect(ownerPoolRestsV1(item.origin,item.policy)).toBe(item.rests);});

test("a resting machine runs no child, whatever room it has",async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),targets:unknown[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:policy.policy.restingOrigins[0]??"none",SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,run:async options=>{if(policy.policy.restingOrigins.length>0)targets.push(await(options as {capacity(input:unknown):Promise<unknown>}).capacity({children:2,childMegabytes:800}));}});
 expect(targets).toEqual(policy.policy.restingOrigins.length>0?[{children:0,reason:"yielding"}]:[]);
});

for(const item of fixture.crowded)test(item.name,()=>{expect(ownerPoolCrowdedV1(item.load,item.cores,item.policy)).toBe(item.crowded);});

test("a crowded machine keeps no child, also not the ones it has",async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),targets:unknown[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:fixture.cases[0]!.origin,SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,load:()=>1e6,run:async options=>{targets.push(await(options as {capacity(input:unknown):Promise<unknown>}).capacity({children:5,childMegabytes:800}));}});
 expect(targets).toEqual([{children:0,reason:"yielding"}]);
});
