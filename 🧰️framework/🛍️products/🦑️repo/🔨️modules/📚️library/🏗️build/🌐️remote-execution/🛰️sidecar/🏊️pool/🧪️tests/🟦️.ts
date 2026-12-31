import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./🔣️.json"with{type:"json"};
import{runPool}from"../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

for(const item of fixture.cases)test(item.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),handed:(string|null)[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:item.origin,SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,run:async options=>{handed.push((options as {ownHost?:string}).ownHost??null);}});
 expect(handed).toEqual([item.ownHost]);
});
