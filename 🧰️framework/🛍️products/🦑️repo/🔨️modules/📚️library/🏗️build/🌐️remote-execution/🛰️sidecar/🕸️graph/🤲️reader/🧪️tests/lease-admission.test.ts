import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,onLeaseQueueNoticeV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {applyResourceLeaseNamespaceFenceV1,ResourceLeaseNamespacePendingErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1} from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {createNodeFilePortV1} from "../../../../../🕸️graph/🕰️generations/🗃️file-ports/🟨️.mjs";
import {leasedGenerationFilePortV1} from "../../../../../🕸️graph/🕰️generations/🤲️leased-files/🟦️.ts";
import {createNativeDirectorySharedSampleV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import {createRepositoryGraphReaderV1} from "../../../../../🕸️graph/🕰️generations/🤲️leased-files/📖️reader.ts";
import fixture from "./lease-admission.json" with {type:"json"};

for(const item of fixture)test("sidecar Graph read "+item.phase,async()=>{
 const oracle=new Database(":memory:");
 expect(oracle.query("select (?1='raced') as queued, (?1 in ('open','reopened')) as allowed").get(item.phase)).toEqual({queued:Number(item.queued),allowed:Number(item.allowed)});
 oracle.close();
 const root=realpathSync(mkdtempSync(join(tmpdir(),"gr-"))),directory=repositoryCacheControlDirectoryV1(root),
  partition=repositoryPartitionBaseDirectoryV1(root,"leases"),graph=repositoryPartitionBaseDirectoryV1(root,"graph"),
  resource="native-fixed-image:"+partition,graphResource="native-fixed-image:"+graph,generations=join(graph,"m","generations"),
  artifact=join(generations,"proof"),signal=AbortSignal.timeout(6000),reader=createRepositoryGraphReaderV1(root,signal,2000),
  files=leasedGenerationFilePortV1(createNodeFilePortV1(),reader);
 mkdirSync(directory,{recursive:true});
 mkdirSync(generations,{recursive:true});
 mkdirSync(reader.leaseDirectory,{recursive:true});
 writeFileSync(artifact,"sidecar graph fixture");
 try{
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"sidecar-reader-proof",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"fixture:sidecar-fence",0);
   const request={directory,resource,mode:"exclusive" as const,signal:control.signal},graphRequest={...request,directory:reader.leaseDirectory,resource:graphResource};
   if(item.phase==="open"){
    expect((await files.read(artifact))?.toString()).toBe("sidecar graph fixture");
    for(const input of [request,graphRequest]){
     const probe=acquireResourceLease({...input,timeoutMs:0}).then(lease=>lease.release());
     await expect(probe).rejects.toThrow("Resource lease timed out");
    }
   }else{
    const writer=await acquireQueuedResourceLease({...request,owner:"sidecar-fixture",control});
    const proof=captureResourceLeaseWriterProofV1(writer,directory,resource,control),binding={directory,partition},transition="4".repeat(32);
    let held=true,queued=false;
    const queue=Promise.withResolvers<string>();
    const unregister=onLeaseQueueNoticeV1(notice=>{if(notice.resource===resource){queued=true;queue.resolve(resource);}});
    const release=()=>{if(held){held=false;writer.release();}};
    const begin=()=>applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"begin",expectedRevision:0,transition},proof,control);
    try{
     if(item.phase==="raced"){
      const result=files.read(artifact).catch(error=>error);
      try{expect(await Promise.race([queue.promise,result])).toBe(resource);begin();}
      finally{release();}
      expect(await result).toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
     }else{
      begin();
      if(item.phase==="reopened")applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"reopen",expectedRevision:1,transition},proof,control);
      release();
      if(item.allowed)expect((await files.read(artifact))?.toString()).toBe("sidecar graph fixture");
      else await expect(files.read(artifact)).rejects.toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
     }
     expect(queued).toBe(item.queued);
    }finally{unregister();release();}
   }
   const progress=createNativeDirectorySharedSampleV1({reader,initial:null as number|null,read:()=>statSync(artifact).mtimeMs});
   expect(progress.value()).toBeNull();
   await progress.settled();
   expect(progress.value()!==null).toBe(item.allowed);
   await reader.close();
   for(const input of [request,graphRequest]){const next=await acquireResourceLease({...input,timeoutMs:0});next.release();}
  });
 }finally{await reader.close();rmSync(root,{recursive:true,force:true});}
},15000);
