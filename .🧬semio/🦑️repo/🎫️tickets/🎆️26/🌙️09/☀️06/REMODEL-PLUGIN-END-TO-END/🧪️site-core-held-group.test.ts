import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {withArtifactScratchV1,withArtifactDestinationTaskV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts,withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1} from "@semio-tech/repo-lib/artifacts";
import {createIssuedResourceControlV1} from "@semio-tech/process/routing";

test("one retained group holds candidate and independent core during a child read",async()=>{
 const processRoot=resolve("🧰️framework/🔨️modules/🏃️process"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{privateRepositoryWorkspaceV1}=await import(join(library,"🧪️testing/🧫️private-repository/🟦️.ts"));
 const repository=await privateRepositoryWorkspaceV1();await repository.prepare("products");
 await repository.invoke(async invocation=>{const workspace=repository.root,control=createIssuedResourceControlV1(invocation,"site:held-core-fixture",0);
  await withRepositoryCacheStoreV1(workspace,"products",invocation,control,(store,phase)=>withArtifactScratchV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,request:{version:1,mode:"release",owner:"browser/held-core-fixture"}},scratch=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{
   const site=join(store.root,"fixture-site"),core=join(store.root,"fixture-core"),source=join(sink.directory,"source"),rows=[{path:site,owner:"fixture-site",name:"candidate/site.json",bytes:"site-neutral"},{path:core,owner:"fixture-core",name:"component.core.wasm",bytes:"core-neutral"}];
   for(const row of rows){await writeFile(source,row.bytes);await withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,directory:row.path},destination=>stageRepositoryArtifacts(destination,row.owner,new Map([[row.name,source]])));}
   const requests=rows.map(({path,owner})=>({version:1 as const,path,owner,maximumBytes:4096,maximumFiles:8}));
   const {machinePathV1}=await import(join(processRoot,"🏗️build/🏠️machine-state/🟦️.ts")),{acquireResourceLease}=await import(join(processRoot,"🔒️leases/🟦️.ts"));
   const leaseDirectory=machinePathV1(workspace,".cache/b/l/m/data"),signal=new AbortController().signal,exclusive=(path:string)=>acquireResourceLease({directory:leaseDirectory,resource:"artifact:"+path,mode:"exclusive",signal,timeoutMs:0});
   await withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,requests,retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,invocation,async held=>{
    await held.recheck();for(const row of rows)await expect(exclusive(row.path)).rejects.toThrow("Resource lease timed out");const expected=rows.map(row=>createHash("sha256").update(row.bytes).digest("hex"));for(const [i,row] of rows.entries()){const member=held.artifacts.find(x=>x.path===row.path);expect(member?.owner).toBe(row.owner);expect(member?.fileDigests?.[row.name]).toBe(expected[i]);}
    const script="const fs=require('node:fs'),crypto=require('node:crypto');console.log(JSON.stringify(process.argv.slice(1).map(p=>crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex'))))";
    const child=Bun.spawn([process.execPath,"-e",script,...rows.map(row=>join(row.path,row.name))],{stdout:"pipe",stderr:"pipe"});const [text,status]=await Promise.all([new Response(child.stdout).text(),child.exited]);expect(status).toBe(0);const observed=JSON.parse(text),db=new Database(":memory:");try{expect(db.query("select ?1 = ?2 ok").get(JSON.stringify(observed),JSON.stringify(expected))).toEqual({ok:1});}finally{db.close();}await held.recheck();
   }));
   for(const row of rows){const lease=await exclusive(row.path);lease.release();}
  })));
 });
},30000);
