import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,onLeaseQueueNoticeV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {applyResourceLeaseNamespaceFenceV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {createCasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {createTaskRecorderV1} from "../../../🕸️graph/🧮️derived-nodes/🎯️task-state/🧾️records.mjs";
import {workspaceIdV1} from "../../../🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {recordPlanSuccessV1} from "../🧾️success.ts";
import fixture from "./recording-admission.json" with {type:"json"};

for(const row of fixture)test("successful task recording "+row.phase,async()=>{
 const oracle=new Database(":memory:");
 expect(oracle.query("select (?1 in ('raced','busy')) as outerQueued, case when ?1 in ('open','reopened') then 2 else 0 end as count").get(row.phase)).toEqual({outerQueued:Number(row.outerQueued),count:row.count});
 oracle.close();
 const root=realpathSync(mkdtempSync(join(tmpdir(),"rk-"))),directory=repositoryCacheControlDirectoryV1(root),partition=repositoryPartitionBaseDirectoryV1(root,"leases"),
  graph=repositoryPartitionBaseDirectoryV1(root,"graph"),data=join(partition,"m","data"),resource="native-fixed-image:"+partition,
  cas=createCasStoreV1({root:join(root,"cas")}),keys={"a:build":"a".repeat(64),"b:build":"b".repeat(64)},record=()=>recordPlanSuccessV1({root,args:["run","a:build"],keys,cas});
 mkdirSync(directory,{recursive:true});
 mkdirSync(join(graph,"fixed.dir"),{recursive:true});
 if(row.phase!=="absent"){mkdirSync(data,{recursive:true});mkdirSync(join(partition,"fixed.dir"));}
 const pointer=createTaskRecorderV1({directory:join(graph,"m","task-keys"),cas});
 try{
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"task-record-fixture",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   if(row.phase==="absent"||row.phase==="open"){expect(await record()).toBe(row.count);return;}
   const control=createIssuedResourceControlV1(invocation,"fixture:task-record-fence",0);
   const writer=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"fixture-task-fence",control,signal:control.signal});
   const binding={directory,partition},proof=captureResourceLeaseWriterProofV1(writer,directory,resource,control),transition="3".repeat(32);
   const begin=()=>applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"begin",expectedRevision:0,transition},proof,control);
   let holding=true;
   const release=()=>{if(holding){holding=false;writer.release();}};
   const noticed=Promise.withResolvers<string>();
   let outerQueued=false;
   const unregister=onLeaseQueueNoticeV1(notice=>{if(notice.resource===resource){outerQueued=true;noticed.resolve(resource);}});
   try{
    if(row.phase==="busy"){
     expect(await record()).toBe(row.count);
     release();
    }else if(row.phase==="raced"){
     const verdict=record().catch(error=>error);
     try{expect(await Promise.race([noticed.promise,verdict])).toBe(resource);begin();}
     finally{release();}
     expect(await verdict).toBe(row.count);
    }else{
     begin();
     if(row.phase==="reopened")applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"reopen",expectedRevision:1,transition},proof,control);
     release();
     expect(await record()).toBe(row.count);
    }
    expect(outerQueued).toBe(row.outerQueued);
    const after=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,timeoutMs:0});
    after.release();
   }finally{unregister();release();}
  });
  const fresh=await pointer.upToDate(workspaceIdV1(root),new Map(Object.entries(keys)));
  expect(fresh.size).toBe(row.count);
 }finally{rmSync(root,{recursive:true,force:true});}
},15000);
