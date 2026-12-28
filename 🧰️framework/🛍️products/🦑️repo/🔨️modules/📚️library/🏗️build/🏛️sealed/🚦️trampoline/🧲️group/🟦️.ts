import{spawn}from"node:child_process";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{createNxAuthorizerReadSessionV1,releaseNxAuthorizerReadSessionV1,type NxAuthorizerReadSessionV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{publicationSegmentedV1,type PublicationDueLikeV1}from"../../🔁️promoter/🎟️capacity/🟦️.ts";
import{stageParallelOnHostV1}from"../../🔁️promoter/🎟️capacity/⚡️parallel/🟦️.ts";
import{acquirePartitionGroupV1,partitionGroupV1,partitionUsableV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1,sealedPolicyV1,writeSealedFileV1,type SealedPointerV1,type SealedPolicyV1}from"../../🟦️.ts";
import{backgroundPromotionEnvironmentV1}from"../🌡️background/🟦️.ts";

/** 🧩️ The read generation one entry of a publication is captured with: the shared one of the round while the publication runs with the memory of its full size (every entry of the round reads the same moment, so the captures agree), a fresh one while it runs segmented (one entry at a time, the cache of its reads released as soon as it is done, so the footprint follows one entry and not the whole group; the group commit then judges the coherence of the captures as it does after any round).
 * @see ../../🔁️promoter/🎟️capacity/🟦️.ts */
export function entrySessionV1(shared:NxAuthorizerReadSessionV1,due:PublicationDueLikeV1|undefined):Readonly<{session:NxAuthorizerReadSessionV1;release:()=>void}>{
 if(!publicationSegmentedV1(due))return{session:shared,release:()=>{}};
 const session=createNxAuthorizerReadSessionV1();
 return{session,release:()=>releaseNxAuthorizerReadSessionV1(session)};
}

/** 🧲️ How many group promotions of one worker may be taken for good: the statuses of a promotion that leave a snapshot every command may run (a `drifted-served` answer is a peer's promotion still in flight and is no answer). */
const acceptedV1=["fresh","refreshed","promoted","served"];
/** 🧲️ What the worker answers: the group was committed, the captures never agreed within the rounds, or a promotion was refused. */
export type GroupRefreshStatusV1="committed"|"incoherent"|"failed"|"cancelled";
/** 🔌️ What the worker needs from its host; a test replaces any of it. */
export interface GroupRefreshPortsV1{
 readonly promote:(root:string,path:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,generation:NxAuthorizerReadSessionV1,due:()=>Promise<void>,startedAtMs:number)=>Promise<Readonly<{status:string;pointer:SealedPointerV1}>>;
 readonly capacity:(environment:NodeJS.ProcessEnv,signal:AbortSignal,work:(admitted:NodeJS.ProcessEnv,signal:AbortSignal,due:PublicationDueLikeV1)=>Promise<number>)=>Promise<number>;
 readonly parallel:(policy:SealedPolicyV1,environment:NodeJS.ProcessEnv)=>number;
 readonly now:()=>number;
 readonly sleep:(milliseconds:number,signal:AbortSignal)=>Promise<void>;
}
const napV1=(milliseconds:number,signal:AbortSignal)=>new Promise<void>((accept,reject)=>{if(signal.aborted){reject(signal.reason);return;}const timer=setTimeout(()=>{signal.removeEventListener("abort",stop);accept();},milliseconds),stop=()=>{clearTimeout(timer);reject(signal.reason);};signal.addEventListener("abort",stop,{once:true});});
const defaultPortsV1=():GroupRefreshPortsV1=>({
 promote:async(root,path,environment,signal,generation,due,startedAtMs)=>(await import("../../🔁️promoter/🟦️.ts")).promoteLiveTreeV1(root,path,environment,()=>{},signal,{generation,commandStartedMs:startedAtMs,due,summary:true}),
 capacity:async(environment,signal,work)=>(await import("../../🔁️promoter/🎟️capacity/🟦️.ts")).withSealedPromotionCapacityV1(environment,()=>{},signal,work,{phased:true}),
 parallel:stageParallelOnHostV1,
 now:Date.now,
 sleep:napV1,
});

/** 🧲️ Brings the door and the kernels of a start to one coherent group without any command chasing a moving tree: it promotes every entry from ONE read generation (the door first, then the kernels as many at a time as the host admits), reads the pointers the promotions answered and, when the captures agree on the files they share (`partitionUsableV1`), commits that group (`acquirePartitionGroupV1`), which every later start without coherent pointers of its own then runs. A round whose captures disagree (the tree moved meanwhile) is repeated within `promotion.group.rounds` and `promotion.group.maximumMilliseconds`; a promotion that is refused (blocked, unstable) ends the worker with `failed`, and the starts keep running the last coherent group.
 * @see ../🟦️.ts the caller, ./🧪️tests/🟦️.test.ts the laws */
export async function refreshSealedGroupV1(input:Readonly<{root:string;door:string;kernels:readonly string[];environment:NodeJS.ProcessEnv;signal:AbortSignal;policy?:SealedPolicyV1;ports?:Partial<GroupRefreshPortsV1>}>):Promise<Readonly<{status:GroupRefreshStatusV1;rounds:number;promotions:number;message?:string}>>{
 const policy=input.policy??sealedPolicyV1,ports={...defaultPortsV1(),...input.ports},{promoteBatchV1}=await import("../🟦️.ts"),startedAtMs=ports.now(),all=[input.door,...input.kernels];
 let promotions=0,rounds=0;
 for(;rounds<policy.promotion.group.rounds&&ports.now()-startedAtMs<policy.promotion.group.maximumMilliseconds;){
  if(input.signal.aborted)return{status:"cancelled",rounds,promotions};
  rounds++;const answers=new Map<string,Readonly<{status:string;pointer:SealedPointerV1}>>();let refused=false;
  try{
   const status=await ports.capacity(input.environment,input.signal,async(admitted,signal,due)=>{
    const generation=createNxAuthorizerReadSessionV1(),run=async(path:string)=>{signal.throwIfAborted();promotions++;const entry=entrySessionV1(generation,due);try{const answer=await ports.promote(input.root,path,admitted,signal,entry.session,due,startedAtMs);answers.set(path,answer);if(!acceptedV1.includes(answer.status))refused=true;return answer;}finally{entry.release();}};
    try{
     const first=await promoteBatchV1(all.slice(0,1),run,1);
     const rest=first.some(row=>"error" in row)||refused?[]:await promoteBatchV1(all.slice(1),run,publicationSegmentedV1(due)?1:ports.parallel(policy,admitted));
     const failed=[...first,...rest].find(row=>"error" in row);if(failed&&"error" in failed)throw failed.error;
     return 0;
    }finally{releaseNxAuthorizerReadSessionV1(generation);}
   });
   if(status!==0)return{status:"failed",rounds,promotions};
  }catch(error){if(input.signal.aborted)return{status:"cancelled",rounds,promotions};return{status:"failed",rounds,promotions,...(error as{code?:string}|null)?.code==="SEMIO_PUBLICATION_DEFERRED"?{message:String((error as Error).message).slice(0,600)}:{}};}
  if(refused)return{status:"failed",rounds,promotions};
  const pointers=all.map(path=>readSealedPointerV1(sealedEntryOfV1(input.root,path,policy)));
  if(pointers.every((pointer):pointer is SealedPointerV1=>pointer!==undefined)){
   const group=partitionGroupV1(pointers[0]!,pointers.slice(1));
   if(partitionUsableV1(input.root,group,policy)){const admission=acquirePartitionGroupV1(input.root,input.door,input.kernels,group,policy);releasePartitionPinV1(input.root,admission.token,policy);return{status:"committed",rounds,promotions};}
  }
  try{await ports.sleep(policy.settleMilliseconds,input.signal);}catch{return{status:"cancelled",rounds,promotions};}
 }
 return{status:"incoherent",rounds,promotions};
}

/** 📒️ The record a worker leaves beside the pointer of the door, so a status read says what the last background promotion of the group did (`group.json`). */
export const groupRefreshRecordPathV1=(directory:string):string=>join(directory,"group.json");

/** 🚀️ Starts the detached worker of {@link refreshSealedGroupV1} for a root, a door and its kernels, without any inherited scheduling authority (the worker asks the capacity queue for its own reservation) and answers its process id. The caller holds the single-flight claim.
 * @see ../../🚦️trampoline/🟦️.ts */
export function startGroupRefreshV1(root:string,door:string,kernels:readonly string[],environment:NodeJS.ProcessEnv):number|undefined{
 try{
  const child=spawn(process.execPath,[fileURLToPath(import.meta.url),root,door,...kernels],{windowsHide:true,detached:true,stdio:"ignore",env:backgroundPromotionEnvironmentV1(environment) as NodeJS.ProcessEnv});
  child.on("error",()=>{});child.unref();return child.pid;
 }catch{return undefined;}
}

if(import.meta.main){
 const[root,door,...kernels]=process.argv.slice(2),policy=sealedPolicyV1,stop=new AbortController(),cancel=()=>stop.abort();
 process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 const timer=setTimeout(cancel,policy.promotion.group.maximumMilliseconds);timer.unref();
 const record=groupRefreshRecordPathV1(sealedEntryOfV1(root!,door!,policy).directory),write=(value:Record<string,unknown>)=>{try{writeSealedFileV1(record,JSON.stringify({version:1,pid:process.pid,...value}));}catch{}};
 const startedAtMs=Date.now();write({startedAtMs,status:"running"});
 try{const answer=await refreshSealedGroupV1({root:root!,door:door!,kernels,environment:process.env,signal:stop.signal});write({startedAtMs,endedAtMs:Date.now(),...answer});process.exitCode=answer.status==="committed"?0:75;}
 catch(error){write({startedAtMs,endedAtMs:Date.now(),status:"failed",message:String((error as Error)?.message??error).slice(0,300)});process.exitCode=1;}
}
