import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,onLeaseQueueNoticeV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {applyResourceLeaseNamespaceFenceV1,ResourceLeaseNamespacePendingErrorV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {createHostTaskStateV1} from "../🟨️.mjs";
import fixture from "./lease-admission.json" with {type:"json"};

for(const row of fixture)test("resident task state "+row.phase,async()=>{
 const oracle=new Database(":memory:");
 expect(oracle.query("select (?1='raced') as queued, (?1 in ('open','reopened')) as allowed").get(row.phase)).toEqual({queued:Number(row.queued),allowed:Number(row.allowed)});
 oracle.close();
 const root=realpathSync(mkdtempSync(join(tmpdir(),"hp-"))),directory=repositoryCacheControlDirectoryV1(root),
  partition=repositoryPartitionBaseDirectoryV1(root,"leases"),data=join(partition,"m","data"),graph=repositoryPartitionBaseDirectoryV1(root,"graph"),
  resource="native-fixed-image:"+partition,graphResource="native-fixed-image:"+graph,cancel=new AbortController();
 mkdirSync(directory,{recursive:true});
 mkdirSync(data,{recursive:true});
 mkdirSync(join(partition,"fixed.dir"));
 const cas=createCasStoreV1({root:join(root,"cas")}),memo={};
 let settlements=0,closures=0,section=0;
 const build=createHostTaskStateV1({cas,signal:cancel.signal,settle:({cacheRoot,workspaceRoot})=>{
  expect([cacheRoot,workspaceRoot]).toEqual([join(graph,"m"),root]);
  settlements++;
  return {graph:memo as never,releaseFiles(){closures++;}};
 }});
 try{
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"resident-task-fence",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"fixture:task-fence",0);
   const request={directory,resource,mode:"exclusive" as const,signal:control.signal},graphRequest={...request,directory:data,resource:graphResource};
   const read=async()=>{
    const state=await build({root});
    expect(state.graph).toBe(memo);
    return state.leased(async()=>{
     section++;
     for(const input of [request,graphRequest]){
      const probe=acquireResourceLease({...input,timeoutMs:0}).then(lease=>lease.release());
      await expect(probe).rejects.toThrow("Resource lease timed out");
     }
     return "read";
    });
   };
   if(row.phase==="open")expect(await read()).toBe("read");
   else{
    const writer=await acquireQueuedResourceLease({...request,owner:"resident-fixture",control});
    const proof=captureResourceLeaseWriterProofV1(writer,directory,resource,control),binding={directory,partition},transition="5".repeat(32);
    let held=true,queued=false;
    const queue=Promise.withResolvers<string>();
    const unregister=onLeaseQueueNoticeV1(notice=>{if(notice.resource===resource){queued=true;queue.resolve(resource);}});
    const release=()=>{if(held){held=false;writer.release();}};
    const begin=()=>applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"begin",expectedRevision:0,transition},proof,control);
    try{
     if(row.phase==="raced"){
      const result=read().catch(error=>error);
      try{expect(await Promise.race([queue.promise,result])).toBe(resource);begin();}
      finally{release();}
      expect(await result).toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
     }else{
      begin();
      if(row.allowed)applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"reopen",expectedRevision:1,transition},proof,control);
      release();
      if(row.allowed)expect(await read()).toBe("read");
      else await expect(read()).rejects.toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
     }
     expect(queued).toBe(row.queued);
    }finally{unregister();release();}
   }
   expect([settlements,closures,section]).toEqual(row.allowed?[1,1,1]:[0,0,0]);
   cancel.abort();
   for(const input of [request,graphRequest]){const next=await acquireResourceLease({...input,timeoutMs:1000});next.release();}
  });
 }finally{cancel.abort();rmSync(root,{recursive:true,force:true});}
},15000);
