import{existsSync,realpathSync}from"node:fs";
import{followAbort}from"../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import{mkdir,rename,rm,writeFile}from"node:fs/promises";
import{availableParallelism,loadavg,totalmem}from"node:os";
import{dirname,join}from"node:path";
import{claimPathsOverlapV1,normalizeClaimPathV1}from"../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import{hostCapacityDirectoryV1,hostFloorMegabytesV1,hostGateLineageV1,hostLearnCeilingV1,learnableHostRunV1,newHostCapacityIdV1,readHostEstimateStoreV1,recordHostOutcomeV1,sizeGateRequestV1,updateHostEstimateStoreV1,type HostEstimateStoreV1,type HostRunV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import{createEditHealthCompilerObservationV1}from"../📡️compiler-memory/🟦️.ts";
import{typecheckHeapMegabytesV1}from"../../../../📚️library/🏗️build/🔬️typecheck/🧠️heap/🟦️.ts";
import typecheckPolicy from "../../../../📚️library/🏗️build/🔬️typecheck/🔣️.json" with {type:"json"};
import{localPathsV1}from"../../📇️book/🟦️.ts";
import{createReplicaLiveClaimsCacheV1,type ReplicaLiveClaimV1}from"../../🏷️claims/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../../📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import{EDIT_HEALTH_POLICY_V1 as policy,editHealthDigestsV1,writeEditHealthV1,type EditDiagnosticV1,type EditHealthEventV1,type EditHealthPolicyV1,type EditHealthPortsV1,type EditHealthRecordV1,type EditLaneV1,type EditOutcomeV1}from"../🟦️.ts";

/** 🫁 What one compiler lane answers for a set of files of the live tree; tests replace it. */
export type EditHealthRunnerV1=(root:string,files:readonly string[],signal:AbortSignal,environment?:NodeJS.ProcessEnv,onSpawn?:(pid:number,kill:()=>void)=>(()=>void)|void)=>Promise<EditOutcomeV1>;
export type EditHealthRunnersV1=Readonly<Record<EditLaneV1,EditHealthRunnerV1>>;
export type TypecheckAnswerV1=Readonly<{status:"passed"|"failed";diagnostics:readonly EditDiagnosticV1[];drift:readonly Readonly<{script:string}>[]}>;

/** 🫁 Turns the answer of `repo typecheck` into an outcome: failed files are the files of the diagnostics and of the declaration drift; an answer whose every error is a package that this machine does not have installed proves nothing about the edit and is `unchecked`.
 * @see ../🧪️tests/🟦️.ts */
export function editOutcomeOfTypecheckV1(answer:TypecheckAnswerV1,limits:EditHealthPolicyV1=policy):EditOutcomeV1{
 if(answer.status==="passed")return{status:"ok",files:[]};
 const missing=new RegExp(limits.inconclusivePattern,"u");
 if(answer.drift.length===0&&answer.diagnostics.length>0&&answer.diagnostics.every(row=>missing.test(row.message)))return{status:"unchecked",files:[],reason:"inputs-missing"};
 const diagnostics=answer.diagnostics.slice(0,limits.maximumDiagnostics).map(row=>({file:row.file,line:row.line,code:row.code,message:row.message.slice(0,limits.maximumMessageCharacters)}));
 return{status:"broken",files:[...new Set([...answer.diagnostics.map(row=>row.file),...answer.drift.map(row=>row.script)])],diagnostics};
}

/** 🔎️ The agents of this machine that hold a claim over one of the files. */
export function editorsOfV1(claims:readonly ReplicaLiveClaimV1[],own:string,files:readonly string[]):readonly string[]{
 const held=claims.filter(claim=>claim.origin===own),agents=new Set<string>();
 for(const file of files){const path=normalizeClaimPathV1(file);if(path!==undefined)for(const claim of held)if(claimPathsOverlapV1(claim.path,path))agents.add(claim.agent);}
 return[...agents].sort();
}

/** 🧠️ Gives the actual health compiler the heap used to size its retained grant. */
export function editHealthCompilerEnvironmentV1(environment:NodeJS.ProcessEnv,heapMegabytes:number):NodeJS.ProcessEnv{
 const options=(environment.NODE_OPTIONS??"").replace(/(?:^|\s)--max[-_]old[-_]space[-_]size(?:=|\s+)\d+(?=\s|$)/gu,"").trim();
 return {...environment,NODE_OPTIONS:(options+" --max-old-space-size="+heapMegabytes).trim()};
}

const typescriptRunnerV1:EditHealthRunnerV1=async(root,files,signal,environment,onSpawn)=>{
 const typecheck=await import("../../../../📚️library/🏗️build/🔬️typecheck/🟦️.ts"),real=realpathSync(root),rules=typecheck.readTypecheckPolicyV1(),cache=typecheck.typecheckCacheDirectoryV1(real,process.env,rules);
 const present=files.filter(file=>existsSync(join(real,file))),removed=files.filter(file=>!present.includes(file));
 const importers=removed.length>0?typecheck.typecheckImportersV1(real,removed,cache,rules).filter(file=>existsSync(join(real,file))):[],paths=[...new Set([...present,...importers])].sort();
 if(paths.length===0)return{status:"ok",files:[]};
 const heap=Number(environment?.SEMIO_EDIT_HEALTH_HEAP_MEGABYTES);if(!Number.isSafeInteger(heap)||heap<typecheckPolicy.compiler.heap.minimumMegabytes||heap>typecheckHeapMegabytesV1())throw Error("Admitted TypeScript heap required");
  const result=await typecheck.runTypecheckV1(real,typecheck.resolveTypecheckPathsV1(real,real,paths,rules),{paths,json:false,dryRun:false,noImporters:false,allErrors:false,declarations:false,language:undefined},"en",{signal,cacheDirectory:cache,compile:request=>typecheck.typecheckCompileV1({...request,heapMegabytes:heap,environment:editHealthCompilerEnvironmentV1({...process.env,...environment},heap),...onSpawn===undefined?{}:{onSpawn}})},rules);
 return editOutcomeOfTypecheckV1(result);
};

const graphs=new Map<string,Readonly<{at:number;graph:unknown}>>(),graphMilliseconds=30_000;

const rustRunnerV1:EditHealthRunnerV1=async(root,files,signal)=>{
 const change=await import("../../../../📚️library/🏗️build/🦀️rust-change/🟦️.ts"),known=graphs.get(root),now=Date.now();
 const graph=known!==undefined&&now-known.at<graphMilliseconds?known.graph as ReturnType<typeof change.rustGraphV1>:change.rustGraphV1(root);
 graphs.set(root,{at:now,graph});
 const crates=change.rustTouchedCratesV1(graph,files),limit=policy.lanes.rust.maximumCrates;
 if(crates.length===0)return{status:"ok",files:[]};
 if(crates.length>limit)return{status:"unchecked",files:[],reason:`crates ${crates.length} > ${limit}`};
 const gate=await import("../../../../📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts"),broken=await import("../../../../📚️library/🏗️build/💥️broken/🟦️.ts");
 const run=await gate.rustLocalV1({root,overlay:root,group:{id:0,crates,jobs:1,workspace:graph.workspaces.get(crates[0]!)??change.readRustPolicyV1().rootManifest},phase:"check",signal}),parsed=broken.brokenParseCargoV1(run.output,[root]);
 if(parsed.errors.size>0){
  const rows=[...parsed.errors.values()];
  return{status:"broken",files:rows.map(row=>row.file??files[0]!),diagnostics:rows.slice(0,policy.maximumDiagnostics).map(row=>({file:row.file??files[0]!,line:row.line??0,code:row.code??"rustc",message:row.message.slice(0,policy.maximumMessageCharacters)}))};
 }
 return run.exitCode===0?{status:"ok",files:[]}:{status:"unchecked",files:[],reason:`cargo exit ${run.exitCode}`};
};

/** 📏️ The size of the TypeScript lane: its own declared floor (compiler heap minimum plus child-start overhead, never the generic typecheck gate default) until a learned class of the typecheck gate replaces it, never a fixed number of its own.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts `sizeGateRequestV1` */
export function editHealthTypescriptBudgetV1(now:number=Date.now(),store:HostEstimateStoreV1=readHostEstimateStoreV1(hostCapacityDirectoryV1(process.env)),hostMegabytes:number=Math.floor(totalmem()/1048576)):Readonly<{heapMegabytes:number;megabytes:number}>{
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,capacity=Math.max(0,hostMegabytes-hostFloorMegabytesV1(policy,{totalMegabytes:hostMegabytes})),overhead=policy.memory.childStartMegabytes??policy.gates.typecheck.megabytes,floor=typecheckPolicy.compiler.heap.minimumMegabytes+overhead,base={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,label:"edit-health typescript"};
 const declared={...base,minimumJobs:1,preferredJobs:1,fixedMegabytes:floor,minimumMegabytes:floor,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 const learned=sizeGateRequestV1(policy,store,"typecheck",base,capacity,now,{declared,strategy:"peak"}).fixedMegabytes,heapMegabytes=Math.max(typecheckPolicy.compiler.heap.minimumMegabytes,Math.min(typecheckHeapMegabytesV1(undefined,hostMegabytes),learned-overhead));
 return Object.freeze({heapMegabytes,megabytes:Math.max(learned,heapMegabytes+overhead)});
}

/** 📏️ Returns the full retained TypeScript reservation. */
export function editHealthTypescriptMegabytesV1(now?:number,store?:HostEstimateStoreV1,hostMegabytes?:number):number{return editHealthTypescriptBudgetV1(now,store,hostMegabytes).megabytes;}

/** 📈️ Learns only completed, unpressured compiler peaks using the normal typecheck lineage. */
export async function learnEditHealthTypescriptV1(run:HostRunV1,write:typeof updateHostEstimateStoreV1=updateHostEstimateStoreV1,at:number=Date.now(),total:number=Math.floor(totalmem()/1048576)):Promise<void>{
 if(!learnableHostRunV1(run.status,{limited:run.limited===true,pressured:run.pressured===true}))return;
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,directory=hostCapacityDirectoryV1(process.env),capacity=Math.max(0,total-hostFloorMegabytesV1(policy,{totalMegabytes:total}));
 await write(directory,policy,store=>recordHostOutcomeV1(policy,store,hostGateLineageV1("typecheck"),{operation:"exec",jobs:run.jobs,peakMegabytes:Math.min(run.peakMegabytes,hostLearnCeilingV1(policy,capacity)),defaultMegabytes:policy.gates.typecheck.megabytes,activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now:()=>at});
}

type EditHealthReservationV1=Readonly<{granted:Promise<Readonly<{jobs:number;megabytes:number;environment?:Readonly<Record<string,string>>}>|undefined>;release:()=>void;ended:()=>Promise<void>}>;
/** 🚪️ Holds the TypeScript heap floor and tracks only the admitted compiler process while the health check runs.
 * @see ../📡️compiler-memory/🟦️.ts */
export async function runEditHealthGrantV1<T>(label:string,body:(environment?:NodeJS.ProcessEnv)=>Promise<T>,signal:AbortSignal,reserve:(input:{label:string;megabytes?:number;priority:"batch";retainReservation?:boolean;observe?:(pid:number)=>Promise<number|null>;learn?:(run:HostRunV1)=>Promise<void>;signal:AbortSignal})=>EditHealthReservationV1,admissionMilliseconds:number=policy.admissionMilliseconds,compiler?:Readonly<{observe:(pid:number)=>Promise<number|null>;learn:(run:HostRunV1)=>Promise<void>}>):Promise<T>{
 const typescript=label==="edit-health typescript",budget=typescript?editHealthTypescriptBudgetV1():undefined,minimum=budget?.megabytes??0,deadline=new AbortController(),unlink=followAbort(deadline,signal),reservation=reserve({label,priority:"batch",signal:deadline.signal,...typescript?{megabytes:minimum,retainReservation:true,observe:compiler?.observe??createEditHealthCompilerObservationV1().observe,...compiler===undefined?{}:{learn:compiler.learn}}:{}});
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{const grant=await Promise.race([reservation.granted,new Promise<"late">(done=>{timer=setTimeout(()=>{deadline.abort(Error("capacity admission deadline"));done("late");},admissionMilliseconds);})]);clearTimeout(timer);if(grant==="late")throw Error(`Edit health capacity admission did not answer within ${Math.round(admissionMilliseconds/1000)} s, the check is skipped / Die Kapazitätszulassung der Änderungsprüfung antwortete nicht innerhalb von ${Math.round(admissionMilliseconds/1000)} s, die Prüfung entfällt`);if(grant===undefined)throw Error("Edit health capacity admission failed");if(typescript&&grant.megabytes<minimum)throw Error("Edit health TypeScript reservation is below its compiler floor");return await body(typescript?{...grant.environment,SEMIO_EDIT_HEALTH_HEAP_MEGABYTES:String(budget!.heapMegabytes)}:undefined);}finally{clearTimeout(timer);unlink();reservation.release();await reservation.ended();}
}

/** 🪩 The real ports of one replica: TypeScript through the incremental `repo typecheck` engine and the touched Rust crate through `repo cargo check` (only one crate, only on a host below the lane's load ceiling), both under the capacity grant of the host; the editors named by the claims of this machine; the record written to `.cache/f/edit-health.json` first (the agent reads it even when the store stalls) and then to the store.
 * @see ../🧪️tests/🟦️.ts */
export function createEditHealthPortsV1(input:Readonly<{worktree:string;storeRoot:string;originId:string;say:(event:EditHealthEventV1)=>void;runners?:EditHealthRunnersV1;load?:()=>number;claims?:()=>readonly ReplicaLiveClaimV1[];now?:()=>number}>):EditHealthPortsV1{
 const compiler=createEditHealthCompilerObservationV1(),runners=input.runners??{typescript:typescriptRunnerV1,rust:rustRunnerV1},now=input.now??Date.now,load=input.load??(()=>loadavg()[0]!/availableParallelism());
 const cache=input.claims===undefined?createReplicaLiveClaimsCacheV1({worktree:input.worktree,storeRoot:input.storeRoot,originId:input.originId,now}):undefined;
 const live=():readonly ReplicaLiveClaimV1[]=>{
  if(cache===undefined)return input.claims!();
  cache.refresh();
  return cache.current();
 };
 const local=join(localPathsV1(input.worktree).directory,policy.localName);
 return Object.freeze({
  check:async(lane:EditLaneV1,files:readonly string[],signal:AbortSignal,environment?:NodeJS.ProcessEnv):Promise<EditOutcomeV1>=>load()>policy.lanes[lane].maximumLoadPerCpu?{status:"unchecked",files:[],reason:"load"}:runners[lane](input.worktree,files,signal,environment,lane==="typescript"?compiler.register:undefined),
  editors:(files:readonly string[])=>editorsOfV1(live(),input.originId,files),
  digest:files=>editHealthDigestsV1(input.worktree,files),
  publish:async(record:EditHealthRecordV1):Promise<void>=>{
   const temporary=`${local}.${process.pid}.tmp`;
   await mkdir(dirname(local),{recursive:true});
   try{await writeFile(temporary,JSON.stringify(record));await rename(temporary,local);}catch(error){await rm(temporary,{force:true});throw error;}
   try{await writeEditHealthV1(input.storeRoot,record);}catch{}
  },
  say:input.say,
  grant:async<T>(label:string,body:(environment?:NodeJS.ProcessEnv)=>Promise<T>,signal:AbortSignal):Promise<T>=>runEditHealthGrantV1(label,body,signal,(await import("../../../../📚️library/🏗️build/🌡️host-capacity/🟦️.ts")).reserveRootCommandCapacityV1,policy.admissionMilliseconds,{observe:compiler.observe,learn:learnEditHealthTypescriptV1}),
  after:(milliseconds:number,run:()=>void):(()=>void)=>{const timer=setTimeout(run,milliseconds);timer.unref();return()=>{clearTimeout(timer);};},
  now
 });
}
