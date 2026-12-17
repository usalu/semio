import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,onLeaseQueueNoticeV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {applyResourceLeaseNamespaceFenceV1,ResourceLeaseNamespacePendingErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope,withScriptInvocationSignalV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1} from "../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1,withRepositoryCommandLeaseScopeV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {buildArtifactTypeScriptPackageV1,checkArtifactTypeScriptSourceV1} from "../../🟦️typescript/🟦️.ts";
import {repositoryCheckoutRootV1} from "../../../💾️storage/🔒️enforcement/📦️budget/🧭️root/🟦️.ts";
import {withRepositoryCompilerRuntimeEntriesV1} from "../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import {bundleVirtualJavaScript} from "../../../📦️bundle/🟦️.ts";
import cases from "./lease-admission.json" with {type:"json"};
import capacity from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🧬️schema/🔣️.json" with {type:"json"};

for(const row of cases)test("artifact compiler fence "+row.route+" "+row.phase,async()=>{
 const oracle=new Database(":memory:");
 expect(oracle.query("select case when ?1 = 'pending' then 'closed' else 'open' end as verdict, (?1 = 'open') as compilerQueued").get(row.phase)).toEqual({verdict:row.verdict,compilerQueued:Number(row.compilerQueued)});
 oracle.close();
 const root=realpathSync(mkdtempSync(join(tmpdir(),"af-"))),previous={SEMIO_WORKSPACE_ROOT:process.env.SEMIO_WORKSPACE_ROOT,SEMIO_BUILD_MODE:process.env.SEMIO_BUILD_MODE,SEMIO_COMPILER_CAPACITY_HELD:process.env.SEMIO_COMPILER_CAPACITY_HELD},
  packageRoot=join(root,"package"),source=join(packageRoot,"index.ts"),manifest=join(packageRoot,"package.json");
 const paths={directory:repositoryCacheControlDirectoryV1(root),partition:repositoryPartitionBaseDirectoryV1(root,"leases")},data=repositoryLeaseDirectoryV1(root);
 if(row.phase==="pending"){
  mkdirSync(data,{recursive:true});
  mkdirSync(paths.directory,{recursive:true});
  mkdirSync(join(paths.partition,"fixed.dir"));
 }
 mkdirSync(packageRoot);
 writeFileSync(source,"export const fixture=1;");
 writeFileSync(manifest,JSON.stringify({name:"fixture"}));
 writeFileSync(join(packageRoot,"📋️project.json"),JSON.stringify({name:"fixture",targets:{build:{}},metadata:{semio:{artifactPackage:{kind:"typescript-artifact-package",source:"index.ts",target:"build"}}}}));
 const resource="native-fixed-image:"+paths.partition,compiler=capacity.properties.resource.const;
 const codeRoot=repositoryCheckoutRootV1(import.meta.dir)!;
 const options={version:1,buildMode:"prototype",repositoryRoot:root,codeRoot,artifactDirectory:join(root,"artifacts"),
  command:{kind:"native-owner-command",manifest,workingDirectory:root,program:process.execPath,arguments:[]},
  transport:{maximumBytes:4096,maximumLines:32},child:{maximumElapsedMilliseconds:4000},network:{offline:true}};
 const body=(original:ScriptInvocation)=>row.route==="typescript-package"?buildArtifactTypeScriptPackageV1(packageRoot,"fixture",original)
  :row.route==="typescript-source"?checkArtifactTypeScriptSourceV1(source,original)
  :bundleVirtualJavaScript({version:1,kind:"module",mode:"prototype",entrypoint:source,contents:"export const fixture=1;",external:[]},{workspace:root,invocation:original,control:createIssuedResourceControlV1(original,"fixture:bundler",0)});
 const expectedCancellation=new Error("fixture compiler wait withdrawn");
 let drained=false;
 try{
  process.env.SEMIO_WORKSPACE_ROOT=root;
  process.env.SEMIO_BUILD_MODE="prototype";
  delete process.env.SEMIO_COMPILER_CAPACITY_HELD;
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"artifact-lease-fixture",maximumElapsedMilliseconds:30000},options,Date.now()),async original=>{
   const control=createIssuedResourceControlV1(original,"fixture:writer",0),signal=control.signal;
   const run=async()=>{
    if(row.phase==="pending"){
     const writer=await acquireQueuedResourceLease({directory:paths.directory,resource,mode:"exclusive",owner:"fence-fixture",control,signal});
     try{applyResourceLeaseNamespaceFenceV1(paths,{version:1,kind:"begin",expectedRevision:0,transition:"2".repeat(32)},captureResourceLeaseWriterProofV1(writer,paths.directory,resource,control),control);}
     finally{writer.release();}
    }else await withRepositoryCommandLeaseScopeV1(root,original,control,async directory=>{
     mkdirSync(directory,{recursive:true});
     await withRepositoryCommandLeaseScopeV1(root,original,control,async nested=>{expect(nested).toBe(directory);});
    });
    const blocker=await acquireQueuedResourceLease({directory:data,resource:compiler,mode:"exclusive",owner:"capacity-fixture",control,signal});
    const queued=Promise.withResolvers<"compiler queued">();
    let compilerQueued=false;
    const cancellation=new AbortController();
    const unregister=onLeaseQueueNoticeV1(notice=>{if(notice.resource===compiler){compilerQueued=true;queued.resolve("compiler queued");}});
    const verdict=Promise.resolve().then(()=>withScriptInvocationSignalV1(original,cancellation.signal,async current=>{try{return await body(current);}catch(error){return error;}})).catch(error=>error);
    try{
     const first=await Promise.race([queued.promise,verdict]);
     if(row.phase==="pending")expect(first).toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
     else{
      if(first!=="compiler queued")throw first;
      await expect(acquireResourceLease({directory:paths.directory,resource,mode:"exclusive",signal,timeoutMs:0})).rejects.toThrow("Resource lease timed out");
     }
     expect(compilerQueued).toBe(row.compilerQueued);
    }finally{cancellation.abort(expectedCancellation);await verdict;unregister();blocker.release();}
    const after=await acquireResourceLease({directory:paths.directory,resource,mode:"exclusive",signal,timeoutMs:0});
    after.release();
    drained=true;
   };
   if(row.phase==="open")await withRepositoryCompilerRuntimeEntriesV1(codeRoot,original,control,run);
   else await run();
  });
 }catch(error){if(error!==expectedCancellation||!drained||row.phase!=="open")throw error;}
 finally{
  for(const [key,value] of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;
  rmSync(root,{recursive:true,force:true});
 }
},10000);
