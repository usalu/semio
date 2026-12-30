import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{refreshFleetCacheFactsV1}from"../../🟦️.ts";
import fixture from"./🔣️cases.json"with{type:"json"};

test("a refresh ends as the shared cases say",async()=>{
 process.env.SEMIO_FLEET_DISCOVERY="off";
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch:()=>new Response(null,{status:200})}),closed=Bun.serve({port:0,hostname:"127.0.0.1",fetch:()=>new Response(null)}),down=closed.port!;closed.stop(true);
 try{
  for(const row of fixture.cases){
   const root=mkdtempSync(join(tmpdir(),"facts-")),store=join(root,"store"),state=join(root,".cache","f"),port=row.server==="up"?server.port!:down,endpoint="http://127.0.0.1:"+port,now=Date.now();
   try{
    const facts=(generation:number)=>({...fixture.facts,generation,publisher:{...fixture.facts.publisher,port}});
    mkdirSync(state,{recursive:true});mkdirSync(join(store,"v1","fleet"),{recursive:true});
    writeFileSync(join(state,"machine.json"),JSON.stringify({storeRoot:store}));
    writeFileSync(join(state,"last-good.json"),JSON.stringify({"lab-server/cache":endpoint}));
    if(row.local)writeFileSync(join(state,"cache-facts.json"),JSON.stringify({version:1,fetchedAtMs:now-row.local.checkedAgoMs,checkedAtMs:now-row.local.checkedAgoMs,selectedEndpoint:endpoint,candidates:[endpoint],selectedExecution:null,facts:facts(row.local.generation)}));
    if(row.store!==null)writeFileSync(join(store,"v1","fleet","cache.json"),row.store==="invalid"?"{\"version\":2}":JSON.stringify(facts(row.store as number)));
    const result=await refreshFleetCacheFactsV1({root,force:row.force,now}),copy=result.copy;
    expect({state:result.state,generation:copy?.facts.generation??null,selected:copy?.selectedEndpoint===endpoint,candidates:copy?.candidates.length??0,fetched:copy===undefined?null:copy.fetchedAtMs===now?"now":"kept"},row.name).toEqual(row.expect as never);
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }finally{server.stop(true);}
},30000);
