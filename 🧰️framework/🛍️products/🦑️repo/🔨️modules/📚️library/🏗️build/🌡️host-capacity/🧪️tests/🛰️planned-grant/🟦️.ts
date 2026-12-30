/** 🛰️ Contract of the door for runs the host service plans: a run waits for planning and graph derivation under a small quiet grant, grows it into the full request only when it executes, and so never starves the graph worker it waits for.
 * @see ./🥒️.feature
 * @see ../🤫️quiet/🟦️.ts
 * @see ../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/repo-tmp-and-admission.md */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,withHostCapacityV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,onLeaseQueueNoticeV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {createIssuedResourceControlV1,createRequestedIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {applyResourceLeaseNamespaceFenceV1,ResourceLeaseNamespacePendingErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {nativeDirectorySharedReadResourceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import {repositoryCachePartitionDirectoryV1,repositoryLeaseDirectoryV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {admitPlannedTaskExecutionV1} from "../../../🧭️invocation/🏃️run/🎫️admission/🟦️.ts";
import {admitPlannedBuildCapacityV1,requirePlannerCompilationCapacityV1,withBuildCapacityV1} from "../../🟦️.ts";
import cases from "./🧫️fixtures/🔣️.json" with {type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"pg-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
/** 📈️ The ramp of a request that must count with its whole reservation from its first second: no longer than the look-ahead of the policy, which charges a younger ramp only for what it reaches in that time. */
const grown=policy.memory.rampLookaheadMilliseconds!;
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:cases.host.cores,totalMegabytes:cases.host.totalMegabytes,availableMegabytes:cases.host.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const sample=async()=>({host:host(),swappedOutMegabytes:0});
const strip=(args:readonly string[])=>args.filter(argument=>!argument.startsWith("--tool")&&!argument.startsWith("--workers"));
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const rowOf=async(directory:string,id:string)=>(await readHostCapacityStatusV1({directory,policy,control:control(),sample})).grants.find(item=>item.id===id)!;

for(const item of cases.dependencyWait.cases)test(`planned dependency phase: ${item.name}`,async()=>{
 const database=new Database(":memory:");
 const oracle=database.query("select (?1 and true) as waits, not (?1 and ?2) as upgrades").get(Number(item.needsDependencies),Number(item.cancel)) as {waits:number;upgrades:number};
 database.close();
 expect([Boolean(oracle.waits),Boolean(oracle.upgrades)]).toEqual([item.waits,item.upgrades]);
 const workspace=fresh(),directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace);
 mkdirSync(leaseDirectory,{recursive:true});
 const access={directory:leaseDirectory,resource:nativeDirectorySharedReadResourceV1(repositoryCachePartitionDirectoryV1(workspace,"dependencies")),mode:"exclusive" as const,signal:AbortSignal.timeout(10000)};
 const writer=await acquireQueuedResourceLease({...access,owner:"dependency-fixture"});
 const queued=Promise.withResolvers<void>();
 let waited=false,held=true;
 const release=()=>{if(held){writer.release();held=false;}};
 const unregister=onLeaseQueueNoticeV1(notice=>{if(notice.resource===access.resource){waited=true;queued.resolve();}});
 const itemArgs=cases.runs[1]!.args,ports={directory,policy,strip,sample,plannedByService:true,observe:async()=>45,write:()=>undefined,exitCode:()=>0};
 const releasePeer=Promise.withResolvers<void>(),readyPeer=Promise.withResolvers<void>(),peerCancellation=new AbortController();
 const peer=item.waits&&item.upgrades?withHostCapacityV1({directory,policy,sample,control:{...control(),signal:peerCancellation.signal},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,request:{id:newHostCapacityIdV1(),operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:cases.dependencyWait.peerMegabytes,perJobMegabytes:0,cpuPerJob:1,rampMilliseconds:grown}},async()=>{readyPeer.resolve();await releasePeer.promise;}):undefined;
 try{
  if(peer)await Promise.race([readyPeer.promise,peer,Bun.sleep(4000).then(()=>{throw Error("Peer could not take fixture capacity");})]);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"planned-capacity-test",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
   const cancel=new AbortController(),reason=new Error("dependency reader cancelled");
   const originalControl=createIssuedResourceControlV1(original,"repository:command",0);
   const reader=createRequestedIssuedResourceControlV1(originalControl,0,cancel.signal);
   await withBuildCapacityV1(itemArgs,environment,async granted=>{
    const id=granted.handle!.id;
    const execution=admitPlannedTaskExecutionV1(workspace,reader,item.needsDependencies,environment);
    const result=execution.then(()=>undefined,error=>error);
    if(item.waits){
     await Promise.race([queued.promise,result.then(value=>{throw value??Error("Reader skipped the held dependency writer");})]);
     const waiting=await rowOf(directory,id);
     expect(waiting.quiet).toBe(true);
     expect(waiting.reservedMegabytes).toBe(cases.dependencyWait.quietMegabytes);
     if(item.cancel)cancel.abort(reason);
     else{
      release();
      const deadline=Date.now()+4000;
      for(;;){
       const status=await readHostCapacityStatusV1({directory,policy,control:control(),sample});
       const upgrade=status.waiters.find(row=>row.request.id===id&&row.upgrade===true);
       if(upgrade){
        expect(upgrade.arrivedAtMs).toBe(waiting.arrivedAtMs!);
        const interveningWriter=await acquireResourceLease({...access,timeoutMs:0});
        interveningWriter.release();
        break;
       }
       if(Date.now()>deadline)throw Error("No execution-capacity request while the peer owned available memory");
       await Bun.sleep(20);
      }
      releasePeer.resolve();
     }
    }
    expect(await result).toBe(item.cancel?reason:undefined);
    const final=await rowOf(directory,id);
    expect(final.quiet===true).toBe(!item.upgrades);
    if(item.upgrades)expect(final.reservedMegabytes).toBeGreaterThanOrEqual(cases.runs[1]!.executing.reservedAtLeastMegabytes);
    if(item.waits){
     release();
     const successor=await acquireResourceLease({...access,timeoutMs:0});
     successor.release();
    }
   },ports);
  });
  expect(waited).toBe(item.waits);
 }finally{unregister();release();releasePeer.resolve();peerCancellation.abort();await peer?.catch(()=>undefined);}
},15000);

for(const item of cases.dependencyFence)test("planned dependency fence: "+item.phase,async()=>{
 const oracle=new Database(":memory:");
 expect(oracle.query("select (?1 = 'raced') as outerQueued, 0 as dependencyQueued, 1 as quietAfter").get(item.phase)).toEqual({outerQueued:Number(item.outerQueued),dependencyQueued:Number(item.dependencyQueued),quietAfter:Number(item.quietAfter)});
 oracle.close();
 const workspace=fresh(),directory=fresh(),budget=repositoryCacheBudgetV1(workspace),partition=budget.partitions.leases.directory,
  environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"},data=repositoryLeaseDirectoryV1(workspace),
  resource=nativeDirectorySharedReadResourceV1(partition),dependency=nativeDirectorySharedReadResourceV1(budget.partitions.dependencies.directory),
  binding={directory:budget.controlDirectory,partition},transition="1".repeat(32);
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"planned-capacity-fence",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
  const take=createIssuedResourceControlV1(original,"fixture:writer",0);
  mkdirSync(data,{recursive:true});
  mkdirSync(join(partition,"fixed.dir"));
  mkdirSync(binding.directory,{recursive:true});
  const outer=await acquireQueuedResourceLease({directory:binding.directory,resource,owner:"namespace-fixture",mode:"exclusive",signal:take.signal,control:take});
  const inner=await acquireQueuedResourceLease({directory:data,resource:dependency,owner:"dependency-fixture",mode:"exclusive",signal:take.signal,control:take});
  let outerHeld=true,outerQueued=false,dependencyQueued=false;
  const release=()=>{if(outerHeld){outer.release();outerHeld=false;}};
  const begin=()=>applyResourceLeaseNamespaceFenceV1(binding,{version:1,kind:"begin",expectedRevision:0,transition},captureResourceLeaseWriterProofV1(outer,binding.directory,resource,take),take);
  const noticed=Promise.withResolvers<string>();
  const unregister=onLeaseQueueNoticeV1(notice=>{
   if(notice.resource===resource){outerQueued=true;noticed.resolve(resource);}
   if(notice.resource===dependency){dependencyQueued=true;noticed.resolve(dependency);}
  });
  try{
   if(item.phase==="pending"){begin();release();}
   const ports={directory,policy,strip,sample,plannedByService:true,observe:async()=>45,write:()=>undefined,exitCode:()=>0};
   const reader=createIssuedResourceControlV1(original,"repository:command",0);
   await withBuildCapacityV1(cases.runs[1]!.args,environment,async granted=>{
    const verdict=admitPlannedTaskExecutionV1(workspace,reader,true,environment).catch(error=>error);
    const first=await Promise.race([verdict,noticed.promise]);
    if(item.phase==="raced"){expect(first).toBe(resource);begin();release();}
    else expect(first).toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
    expect(await verdict).toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
    expect((await rowOf(directory,granted.handle!.id)).quiet).toBe(item.quietAfter);
   },ports);
   expect(outerQueued).toBe(item.outerQueued);
   expect(dependencyQueued).toBe(item.dependencyQueued);
   const successor=await acquireResourceLease({directory:binding.directory,resource,mode:"exclusive",signal:take.signal,timeoutMs:0});
   successor.release();
  }finally{unregister();release();inner.release();}
 });
},15000);

for(const item of cases.runs)test(`planned run: ${item.name}`,async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"},ports={directory,policy,strip,sample,plannedByService:true,observe:async()=>45,write:()=>undefined,exitCode:()=>0};
 let waiting:Awaited<ReturnType<typeof rowOf>>|undefined,executing:Awaited<ReturnType<typeof rowOf>>|undefined,parallel:string|undefined;
 await withBuildCapacityV1(item.args,environment,async granted=>{
  waiting=await rowOf(directory,granted.handle!.id);
  await admitPlannedBuildCapacityV1(undefined,environment);
  executing=await rowOf(directory,granted.handle!.id);parallel=environment["SEMIO_BUILD_PARALLEL"];
 },ports);
 expect(waiting!.quiet===true,"waits quiet").toBe(item.waiting.quiet);
 expect(waiting!.reservedMegabytes,"waits small").toBeLessThan(item.waiting.reservedBelowMegabytes);
 expect(executing!.quiet===true,"executes full").toBe(item.executing.quiet);
 expect(executing!.reservedMegabytes,"executes with the full request").toBeGreaterThanOrEqual(item.executing.reservedAtLeastMegabytes);
 expect(Number(parallel),"the plan follows the granted jobs").toBeGreaterThanOrEqual(1);
},30000);

test("the graph worker beside a planned run is admitted at once, because the run holds no execution memory while it waits",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};let waited=Infinity;
 await withBuildCapacityV1(cases.runs[0]!.args,environment,async()=>{
  const started=Date.now();
  await withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:cases.worker.megabytes,perJobMegabytes:0,cpuPerJob:1},control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample},async()=>{waited=Date.now()-started;});
 },{directory,policy,strip,sample,plannedByService:true,observe:async()=>45,write:()=>undefined,exitCode:()=>0});
 expect(waited).toBeLessThan(cases.worker.admittedWithinMilliseconds);
},30000);

test("the verified graph reply gets bounded projection capacity and compiler preparation restores the ordinary reservation",async()=>{
 const database=new Database(":memory:");
 const bound=database.query("select 512+CAST(ceil(?*12.0/1048576) AS INTEGER) AS memory").get(cases.projection.size) as {memory:number};
 database.close();
 expect(bound.memory).toBe(cases.projection.reserved);
 for(const {args,tool,projection} of cases.projection.cases){
  const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
  await withBuildCapacityV1(args,environment,async granted=>{
   const waiting=await rowOf(directory,granted.handle!.id);
   expect(waiting.operation==="task-plan").toBe(projection);
   expect(waiting.quiet===true).toBe(projection);
   if(!projection)return;
   expect(waiting.reservedMegabytes).toBe(bound.memory);
   await requirePlannerCompilationCapacityV1(control(),environment);
   const compiling=await rowOf(directory,waiting.id);
   expect(compiling.quiet===true).toBe(false);
   expect(Math.abs(compiling.reservedMegabytes-cases.projection.full)).toBeLessThanOrEqual(1);
  },{directory,policy,tool,strip,sample,observe:async()=>45,write:()=>undefined,exitCode:()=>0,verifiedPlanBytes:cases.projection.size});
 }
},30000);

test("an absent or large verified graph reply keeps ordinary admission",async()=>{
 for(const size of [undefined,512*1024*1024]){
  const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
  await withBuildCapacityV1(["run","leaf:test","--dry-run"],environment,async granted=>{
   const row=await rowOf(directory,granted.handle!.id);
   expect(row.operation).toBe("run");
   expect(row.quiet===true).toBe(false);
   expect(Math.abs(row.reservedMegabytes-cases.projection.full)).toBeLessThanOrEqual(1);
  },{directory,policy,tool:"semio",strip,sample,observe:async()=>45,write:()=>undefined,exitCode:()=>0,...size===undefined?{}:{verifiedPlanBytes:size}});
 }
});

test("a partial upgrade cannot start Cargo descriptor preparation",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const limited=async()=>({host:{...host(),availableMegabytes:cases.projection.limitedAvailableMegabytes},swappedOutMegabytes:0});
 await withBuildCapacityV1(cases.projection.cases[0]!.args,environment,async granted=>{
  expect(granted.handle!.reservedMegabytes).toBe(cases.projection.reserved);
  await expect(requirePlannerCompilationCapacityV1(control(),environment)).rejects.toMatchObject({key:"capacity.planner-compilation-grant"});
  const partial=await rowOf(directory,granted.handle!.id);
  expect(partial.quiet===true).toBe(false);
  expect(partial.reservedMegabytes).toBeLessThan(cases.projection.full);
 },{directory,policy,tool:"semio",strip,sample:limited,observe:async()=>45,write:()=>undefined,exitCode:()=>0,verifiedPlanBytes:cases.projection.size});
},10000);

test("a bounded projection fits beside a blocked execution request and releases its reservation",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const cancellation=new AbortController(),ports={directory,policy,tool:"semio",strip,sample,observe:async()=>0,write:()=>undefined,exitCode:()=>0};
 const waiting=Promise.withResolvers<void>(),cancelled=new Error("fixture execution cancelled");
 const [plan]=cases.projection.cases;
 await withHostCapacityV1({...ports,request:{id:newHostCapacityIdV1(),operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:cases.projection.blockerMegabytes,perJobMegabytes:0,cpuPerJob:1,rampMilliseconds:grown},control:control(),environment},async ()=>{
  const execution=withBuildCapacityV1(["run","leaf:test","--parallel=1"],{...environment},async()=>{throw Error("Execution did not fit");},{...ports,control:{...control(),signal:cancellation.signal},write:line=>{if(line.includes("waiting"))waiting.resolve();}});
  const verdict=execution.catch(error=>error);
  try{
   await Promise.race([waiting.promise,execution]);
   let id:string|undefined;
   await withBuildCapacityV1(plan!.args,{...environment},async granted=>{
    id=granted.handle!.id;
    expect((await rowOf(directory,id)).reservedMegabytes).toBe(cases.projection.reserved);
   },{...ports,verifiedPlanBytes:cases.projection.size,control:{...control(),signal:AbortSignal.timeout(3000)}});
   expect(await rowOf(directory,id!)).toBeUndefined();
  }finally{cancellation.abort(cancelled);}
  expect(await verdict).toBe(cancelled);
 });
},10000);

test("the final disabled dry-run option requests ordinary compilation capacity",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 await withBuildCapacityV1(["run","leaf:build","--parallel=1","--dry-run","--dry-run=false"],environment,async granted=>{
  const row=await rowOf(directory,granted.handle!.id);
  expect(row.operation).toBe("run");expect(row.quiet===true).toBe(false);expect(row.reservedMegabytes).toBeGreaterThan(cases.projection.full);
 },{directory,policy,tool:"semio",strip,sample,observe:async()=>45,write:()=>undefined,exitCode:()=>0,verifiedPlanBytes:cases.projection.size});
});
