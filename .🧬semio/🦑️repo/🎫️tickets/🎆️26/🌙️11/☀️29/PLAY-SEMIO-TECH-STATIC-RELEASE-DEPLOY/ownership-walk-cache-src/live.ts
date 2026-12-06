import {realpathSync} from "node:fs";
import {basename,dirname,join,sep} from "node:path";
import {machineStateDirectoryV1,machineStateUnindexedV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import snapshotPolicy from "../../../../../../🏗️build/📸️snapshot/🔣️.json" with {type:"json"};
import {snapshotLaneIdentityV1} from "../../../../../../🏗️build/📸️snapshot/📌️read/🟦️.ts";
import {javascriptDependencyGenerationDirectoryV1,javascriptDependencySourceOwnerRuntimeV1,observeJavascriptDependencyBindingsReadV1,readJavascriptDependencyBindingReceiptReadV1,type JavascriptDependencyReadContextV1} from "../../../💾️storage/📥️read-context/🟦️.ts";
import {readJavascriptDependencySyncReceiptV1} from "../../../🧾️incremental/💾️storage/🟦️.ts";
import {concurrentProtocolV1} from "../../../🚦️concurrent/🟦️.ts";
import {generationCanonicalJsonV1 as canonical,generationLocationV1,generationProtocolV1,generationResolveV1,generationSha256V1 as sha256,type GenerationVerifyResultV1} from "../../🟦️.ts";
import {javascriptDependencyGenerationConditionsClosedV1,observeJavascriptDependencyGenerationProducerV1} from "../../💾️storage/🟦️.ts";
import {VERIFIED_WALK_PROTOCOL_V1 as protocol,verifiedWalkFileV1,verifiedWalkLineV1,verifiedWalkReadV1,verifiedWalkRecordOfV1,verifiedWalkReuseV1,verifiedWalkWriteV1,type VerifiedWalkBindingV1,type VerifiedWalkKeyV1,type VerifiedWalkReasonV1,type VerifiedWalkReceiptV1} from "../🟦️.ts";

/** 🔌️ What the live pass of `ensureBuildEnvironmentV1` hands over: its workspace, the Store, the read context, its control and checkpoint, the folder of the scope and the environment. */
export type LiveVerifiedWalkPortsV1=Readonly<{workspace:string;store:Readonly<{root:string}>;context:JavascriptDependencyReadContextV1;control:ResourceLeaseControl;check:()=>void;base:string;scope:string;environment:NodeJS.ProcessEnv}>;
/** 🪢️ A confirmed walk as the live pass holds it. */
export type LiveVerifiedWalkResultV1=Readonly<{sha256:string;receipts:readonly VerifiedWalkReceiptV1[];projection:Readonly<{plans:readonly Readonly<{scope:string;plan:Readonly<{bindings:readonly Readonly<{sourceDirectory:string;targetDirectory:string}>[]}>}>[]}>;observed?:()=>Readonly<{paths:readonly Readonly<{path:string;list?:unknown}>[];texts:readonly Readonly<{path:string}>[]}>}>;
/** 🔗️ The reuse of the recorded walk and the recording of a confirmed one. */
export type LiveVerifiedWalkV1=Readonly<{reuse:()=>Promise<Extract<GenerationVerifyResultV1,{status:"match"}>|undefined>;record:(walk:LiveVerifiedWalkResultV1)=>Promise<void>}>;

const coverage=Object.freeze({roots:[...snapshotPolicy.roots,...snapshotPolicy.rustRoots],excluded:snapshotPolicy.excludedSegments});

/** 📡️ Reads what keys the walk now, in constant time: the lane, the verifier, the Store sync receipt and the generation the lane binds. Nothing when this is not an immutable lane, the Store has no sync receipt or the lane is not bound to a generation of the Store. */
async function observeLiveKeyV1(ports:LiveVerifiedWalkPortsV1){
 const {workspace,store,environment,base,scope}=ports,receipt=(await import("../../../../../../🏗️build/📸️snapshot/🟦️.ts")).snapshotReceiptOfV1(environment),lane=snapshotLaneIdentityV1(receipt,environment[snapshotPolicy.environment.marker],workspace);
 if(lane===undefined||!javascriptDependencyGenerationConditionsClosedV1())return undefined;
 const sync=readJavascriptDependencySyncReceiptV1(store.root);
 let bound:string|undefined;
 try{const target=realpathSync(join(base,"node_modules"));if(target.startsWith(realpathSync(store.root)+sep))bound=basename(dirname(target));}catch{}
 if(sync===undefined||bound===undefined)return undefined;
 const key:Omit<VerifiedWalkKeyV1,"producerSha256">={laneDigest:lane.digest,laneGeneration:lane.generation,laneRoot:lane.root,scope,verifier:{protocol:protocol.verifier,walkStamp:generationProtocolV1.walkStamp,runtimeSha256:javascriptDependencySourceOwnerRuntimeV1()},dependencyGeneration:sync.sha256,boundGeneration:bound};
 return Object.freeze({key,liveRoot:lane.liveRoot});
}

/** 🪙️ Opens the verified-walk record of the lane this pass runs in: `reuse` answers a recorded walk without walking, `record` remembers a walk this pass completed and confirmed, but only when neither the lane nor the Store moved while it ran and every path it read is pinned by the lane digest. Nothing for a live tree. Every report is a `[DATA]` line in the language of the user.
 * @see ../🟦️.ts
 * @see ../../../../../../🏗️build/📸️snapshot/📌️read/🟦️.ts `snapshotLaneIdentityV1` */
export async function liveVerifiedWalkV1(ports:LiveVerifiedWalkPortsV1):Promise<LiveVerifiedWalkV1|undefined>{
 const {workspace,store,context,control,check,environment}=ports,language=()=>resolveLanguageV1(concurrentProtocolV1.languages,[],environment).language as "en"|"de",started=performance.now();
 const say=(reason:VerifiedWalkReasonV1,value:string,status:string)=>{console.error("[DATA] Dependency walk record "+JSON.stringify({version:1,purpose:"verified-walk-record",status,reason,value})+"\n"+verifiedWalkLineV1(reason,language(),value));};
 const start=await observeLiveKeyV1(ports);
 if(start===undefined){if(environment[snapshotPolicy.environment.receipt]!==undefined)say("disabled",workspace,"disabled");return undefined;}
 const state=machineStateDirectoryV1(environment)??join(start.liveRoot,".cache"),file=verifiedWalkFileV1(join(state,protocol.directory),start.key.laneRoot),lane=basename(start.key.laneRoot);
 const producer=(required:readonly string[])=>sha256(canonical(observeJavascriptDependencyGenerationProducerV1(workspace,store.root,required)));
 const links=(row:VerifiedWalkBindingV1)=>{try{return sha256(observeJavascriptDependencyBindingsReadV1(context,row.pairs.map(pair=>({sourceDirectory:generationResolveV1(pair.source,workspace,store.root),targetDirectory:generationResolveV1(pair.target,workspace,store.root)})),control));}catch{checkResourceLeaseControl(control);return undefined;}};
 const step=async(seen:number)=>{check();await control.publish({resource:"dependencies:walk-record:"+seen,mode:"shared",elapsedMs:performance.now()-started});await control.yieldContinuation();check();};
 const ready=async(row:VerifiedWalkReceiptV1)=>{check();try{return (await readJavascriptDependencyBindingReceiptReadV1(context,join(store.root,javascriptDependencyGenerationDirectoryV1,row.generation.slice(0,20),"bindings.json"),control)).fingerprint;}catch{checkResourceLeaseControl(control);return undefined;}};
 return Object.freeze({
  reuse:async()=>{
   const verdict=await verifiedWalkReuseV1(()=>verifiedWalkReadV1(file),{key:start.key,producer,ready,bindings:links});
   if(verdict.status!=="hit"){say(verdict.reason,verdict.detail??(verdict.reason==="verifier"?start.key.verifier.walkStamp:verdict.reason==="dependencyGeneration"||verdict.reason==="boundGeneration"?start.key[verdict.reason].slice(0,12):lane),"miss");return undefined;}
   say("hit",lane,"hit");
   const {result}=verdict.record;
   return Object.freeze({status:"match"as const,version:1 as const,required:result.required,receipts:result.receipts,sha256:result.sha256});
  },
  record:async walk=>{
   const now=await observeLiveKeyV1(ports);
   if(now===undefined||canonical(now.key)!==canonical(start.key)){say("moved",lane,"skipped");return;}
   const key:VerifiedWalkKeyV1={...start.key,producerSha256:producer(walk.receipts.map(row=>row.scope))},scopes=new Set(walk.receipts.map(row=>row.scope)),bindings:VerifiedWalkBindingV1[]=[];
   try{for(const {scope,plan} of walk.projection.plans)if(scopes.has(scope))bindings.push({scope,pairs:plan.bindings.map(pair=>({source:generationLocationV1(pair.sourceDirectory,workspace,store.root),target:generationLocationV1(pair.targetDirectory,workspace,store.root)})),observationSha256:sha256(observeJavascriptDependencyBindingsReadV1(context,plan.bindings,control))});}catch{checkResourceLeaseControl(control);say("moved",lane,"skipped");return;}
   const built=await verifiedWalkRecordOfV1(key,walk,bindings,coverage,step);
   if(!("record" in built)){say("unrecordable",String(built.uncovered),"skipped");return;}
   try{machineStateUnindexedV1(state);verifiedWalkWriteV1(file,built.record);say("written",lane,"written");}
   catch(error){checkResourceLeaseControl(control);say("failed",String((error as Error)?.message??error).slice(0,200),"failed");}
  },
 });
}
