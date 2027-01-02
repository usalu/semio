import {snapshotOriginOfRootV1} from "../../📸️snapshot/🧷️origin/🟨️.mjs";
import type{SealedStagedV1}from"../📤️promotion/🟦️.ts";
import recoveryV1 from"./🧬️recovery.json"with{type:"json"};
import{hostname}from"node:os";
import{stageParallelOnHostV1}from"../🔁️promoter/🎟️capacity/⚡️parallel/🟦️.ts";
import{createNxAuthorizerReadSessionV1,type NxAuthorizerReadSessionV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1} from "../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import{spawn}from"node:child_process";
import{backgroundPromotionV1,backgroundRefreshCommandV1,withBackgroundPromotionCapacityV1}from"./🌡️background/🟦️.ts";
import{runSealedDoorV1,type SealedDoorNotStartedV1}from"./🚀️launch/🟦️.ts";
/** 🚶️ The variables of waiting outside, spelled as its policy spells them (a law compares them), so that only a start that carries one of the first two loads the module. `door` is the word of this process to its command that it can wait outside: its own number, so nobody below mistakes it for the word of another door. */
export const TRAMPOLINE_OUTSIDE_V1=Object.freeze({ticket:"SEMIO_HOST_QUEUE_TICKET",offer:"SEMIO_HOST_QUEUE_OFFER",round:"SEMIO_HOST_QUEUE_ROUND",since:"SEMIO_HOST_QUEUE_SINCE",door:"SEMIO_HOST_QUEUE_DOOR"});
const outsideV1=()=>import("../../🚪️door/🚶️outside/🟦️.ts");
import{replacementEnvironmentV1,superviseWorkersV1}from"../../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs";
import{closeSync,existsSync,fstatSync,openSync,rmSync}from"node:fs";
import{realpath}from"node:fs/promises";
import{fileURLToPath}from"node:url";
import{repositoryCommandKernelV1,repositoryCommandKernelKeyV1,repositoryCommandMemoryCappedV1,repositoryCommandPartitionPlanV1}from"../../⌨️command/🧭️selection/🟦️.ts";
import kernelSchema from"../../⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
import{ownedPinEnvironmentV1,scopedPinEnvironmentV1}from"../🪪️pin-scope/🟦️.ts";
import{acquirePartitionGroupV1,adoptPartitionPinV1,partitionGroupDigestV1,partitionGroupV1,pinPartitionCandidateV1,partitionServesV1,partitionUsableV1,readPartitionPinV1,releasePartitionPinV1}from"../🔀️partition/📌️retention/🟦️.ts";
import door from"../../🚪️door/🔣️.json"with{type:"json"};
import stamps from"../../🧷️format-stamps/🧬️schema/🔣️.json"with{type:"json"};
import{implementationModeV1,retireOrphanedSealedEntriesV1,readSealedBlockedV1,readSealedCheckedV1,readSealedLoaderV1,readSealedPointerV1,readSealedReceiptV1,sealedChangedAtV1,sealedAdoptionEnvironmentV1,sealedCurrentCommandV1,sealedDriftSessionV1,sealedExactSourceV1,sealedStageCommandV1,sealedRunsStoredV1,sealedStoreOwnerV1,sealedEntryOfV1,sealedExplicitActionV1,publicationSpreadV1,sealedErrorTextV1,sealedLanguagesV1,sealedLightActionV1,sealedLightCommandV1,sealedPolicyV1,sealedTextV1,sealedTreeDriftV1,writeSealedCheckedV1,type ImplementationModeV1,type SealedEntryV1,type SealedPointerV1,type SealedPolicyV1}from"../🟦️.ts";

/** 🛂️ Whether an inherited candidate partition may stand in for the live promotion: the pin token named a readable group whose door is this entry and its digest, and the group covers every kernel the command needs; any missing proof refuses.
 * @see ./🧪️tests/custody.json */
export const inheritedPartitionValidV1=(token:boolean,group:boolean,door:boolean,digest:boolean,coverage:boolean):boolean=>token&&group&&door&&digest&&coverage;

/** 🛂️ Why an inherited candidate partition is refused, `null` when every proof stands (vectors `🧪️tests/pin-refusal.json`): the pin names no readable group (`pin-unreadable`), its door is another entry (`door-entry`) or carries another digest (`door-digest`), the group digest differs (`group-digest`), or the group lacks a kernel the command needs (`kernel-coverage`). */
export const inheritedPartitionRefusalV1=(group:boolean,door:boolean,digest:boolean,groupDigest:boolean,coverage:boolean):"pin-unreadable"|"door-entry"|"door-digest"|"group-digest"|"kernel-coverage"|null=>!group?"pin-unreadable":!door?"door-entry":!digest?"door-digest":!groupDigest?"group-digest":!coverage?"kernel-coverage":null;

/** 🧯️ Whether the door the start owns failed on its own account (vectors `🧪️tests/failed-door.json`): it ended before it reported its start with a non-zero exit and no signal, so its snapshot is withdrawn and the start is retried once; a door that could not be spawned, did not end in time, ended cleanly or was signalled says nothing about its snapshot. */
export const failedOwnedDoorStartV1=(detail:SealedDoorNotStartedV1):boolean=>detail.stage==="exited-before-start"&&detail.exit!==null&&detail.exit!==0&&detail.signal===null;

/** 🧾️ What a batch of promotions retains of one result (`status` and `pointer`, never the text, loader or rows the promoter read): a start that promotes the door and every kernel keeps no more than this until the batch ends. */
/** 🧾️ The one line that says why a promotion did not finish, never empty: the blocked rows when the entry recorded some, else the cause of the thrown failure, else its status.
 * @see ../🧪️tests/🧾️failure-reason/🟦️.ts */
export const promotionFailureReasonV1=(input:Readonly<{rows:string;cause:string|undefined;status:string}>):string=>[input.rows,input.cause??"",input.status].map(text=>text.replace(/\s+/gu," ").trim()).find(text=>text.length>0)??"error";
/** 🧾️ The text of a thrown promotion failure as one bounded line; a failure without a message is named by its code or kind. */
export const promotionCauseTextV1=(error:unknown,languages:readonly("en"|"de")[]):string=>promotionFailureReasonV1({rows:sealedErrorTextV1(error,languages),cause:String((error as{code?:unknown}|null|undefined)?.code??(error as{name?:unknown}|null|undefined)?.name??typeof error),status:"error"}).slice(0,300);
export const promotionSummaryV1=(result:TrampolinePromotionV1):TrampolinePromotionV1=>({status:result.status,pointer:result.pointer});

/** 🧩️ The entry of every kernel of the command catalogue, in schema order. */
const everyKernelEntryV1=():string[]=>Object.values(kernelSchema.properties.kernels.const).map(path=>repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../⌨️command/"+path,import.meta.url))));

/** 🧩️ The kernels one command partition holds: every kernel when the plan needs them all (a graph parent: the graph query, the task and the utility kernel acquired together), else the one kernel of the plan, none without a plan; a graph host under an inherited pin (`inherited`) holds only its own kernel, because the group its parent pinned is the one it is admitted to; every other command that needs the whole group keeps that need under a pin, so a pin that lacks a kernel (a named fleet run pins its runtime only) is refused for a child that could place automatically instead of being widened. */
/** 🧩️ The entry of the utility kernel, the only kernel a child under an inherited pin may hold alone (the graph host a graph parent started). */
const hostKernelEntryV1=():string=>everyKernelEntryV1()[Object.keys(kernelSchema.properties.kernels.const).indexOf("utility")]!;

const partitionKernelEntriesV1=(plan:ReturnType<typeof repositoryCommandPartitionPlanV1>|undefined,every:readonly string[],inherited:boolean):string[]=>{const entry=plan&&repositoryCommandKernelKeyV1(plan.entry),host=plan?.hostEntry===undefined?undefined:repositoryCommandKernelKeyV1(plan.hostEntry);return entry&&plan.requiresAllKernels&&!(inherited&&entry===hostKernelEntryV1())?[...every]:entry?[entry,...host===undefined||host===entry?[]:[host]]:[];};

/** 🧩️ The kernel entries the trampoline acquires for `argv`: the whole group for a graph parent, only the utility kernel for the host service a graph parent started under an inherited pin. */
export const trampolineKernelEntriesV1=(argv:readonly string[],environment:Readonly<Record<string,string|undefined>>):string[]=>partitionKernelEntriesV1(repositoryCommandPartitionPlanV1(argv[0]==="repo"?argv.slice(1):[...argv],environment),everyKernelEntryV1(),Boolean(environment.SEMIO_SEALED_PARTITION_PIN));

/** 🔁️ Whether this start is the automatic reinstall of the heal: exactly `repo run repo-mcp:install` with the install source `heal`. Only that start reserves its own memory in the `background` class before it promotes, so a heal of many workers never starves the commands of the fleet; a person's install (any other source) and any other command are admitted as before.
 * @see ../🌡️background/🟦️.ts the admission, ./🌡️background/🧪️tests/🔣️reinstall.json the vectors */
export function automaticReinstallV1(argv:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{const words=argv[0]==="repo"?argv.slice(1):argv;return environment[sealedPolicyV1.promotion.adoption.environment]==="heal"&&words.length===2&&words[0]==="run"&&words[1]==="repo-mcp:install";}

/** 🎟️ The promotion capacity of a start that was admitted in the background class before it began: the reservation it holds is the whole of the promotion, so nothing is reserved again, the publication is due at once, it works in the mode it was admitted in and stops with the guards of its admission. */
const admittedPromotionCapacityV1=(mode:"full"|"segmented",stop?:AbortSignal):NonNullable<TrampolineOptionsV1["promotionCapacity"]>=>(environment,_write,signal,work)=>work(environment,AbortSignal.any([signal,stop].filter((held):held is AbortSignal=>held!==undefined)),Object.assign(()=>Promise.resolve(),{mode:()=>mode}) as never);

/** 🏷️ The role argument that makes the sealed entry run the front door (the same literal the entry module exports; a law compares the two). */
const doorRoleV1="--semio-role=door";
/** ⏭️ A capacity wrapper first runs an authenticated sealed snapshot, then admits its command before optional refresh. */
export function deferCapacityRunDriftV1(argv:readonly string[],mode:ImplementationModeV1,current:boolean,restarted:boolean,hasPointer:boolean):boolean{const words=argv.filter(word=>!word.startsWith("--")),args=words[0]==="repo"?words.slice(1):words;return mode==="sealed"&&!current&&!restarted&&hasPointer&&args[0]==="capacity"&&args[1]==="run";}

/** 📖️ Keeps lightweight tools, fleet observations, scheduler controls and the recovery commands of a worker (`🧬️recovery.json`: `tools setup`, `tools verify`, `doctor`) on the stored implementation, so a machine whose live tree cannot be promoted can still repair itself; a readiness stage (`SEMIO_READY_STAGE`) of the same words is the worker's own flow and still promotes the newest settled tree, falling back to the previous snapshot with a notice. Arguments beyond the tool boundary belong to the invoked tool. */
export function diagnosticStoredOnlyV1(argv:readonly string[],mode:ImplementationModeV1,environment:Readonly<Record<string,string|undefined>>={}):boolean{
 if(mode!=="sealed")return false;
 const separator=argv.indexOf("--"),repo=separator<0?argv:argv.slice(0,separator),words=repo.filter(word=>!word.startsWith("--")),args=words[0]==="repo"?words.slice(1):words;
 return args[0]==="tools"&&args[1]==="exec"&&repo.slice(repo.indexOf("exec")+1).includes("--light")||args[0]==="scheduler"&&(args[1]==="status"||args[1]==="prioritize"||args[1]==="cancel")
  ||args[0]==="fleet"&&(args[1]==="status"||args[1]==="why-not-ready")
  ||!sealedStageCommandV1(environment)&&recoveryV1.commands.some(row=>row.every((word,index)=>args[index]===word));
}

/** 🧹️ An idle collector must use a stored implementation without promoting source. */
export function idleStoredOnlyV1(argv:readonly string[]):boolean{const words=argv[0]==="repo"?argv.slice(1):argv;return words[0]==="cache"&&words[1]==="gc"&&words.includes("--idle");}
/** 🛟️ Background collectors use the same stored-only path, including emergency reclaim. */
export function collectorStoredOnlyV1(argv:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{const words=argv[0]==="repo"?argv.slice(1):argv;return idleStoredOnlyV1(argv)||environment.SEMIO_CACHE_BACKGROUND==="1"&&words[0]==="cache"&&(words[1]==="gc"||words[1]==="cas"&&words[2]==="gc");}
/** 🤝️ How often a start re-promotes the door and its kernels from the moving live tree until their captures agree. */
const partitionAttemptsV1=4;
/** 🔁️ Whether a start chases the coherence of the door and its kernels with another round of promotions: never when a stored coherent group already serves it (`served`: it runs that group at once and asks one background promoter to bring the captures together, see `🧲️group`; only a command that needs the current tree chases), only while a round is left, while the round it would start is not expected to end after its bound (the last round took `lastAttemptMilliseconds`), the promotions were accepted and none was a `drifted-served` fallback (the promotion in flight is still flying), the group is not yet coherent, and the command has not spent its own wait bound (`lock.followerMaximumMilliseconds`, `lock.currentMaximumMilliseconds` for a command that needs the current tree). Under continuous edits the captures of the door and the kernels never agree, so without the time bound every start would promote every kernel again and again; the start then admits the newest coherent group instead (`acquirePartitionGroupV1`).
 * @see ../🧪️tests/⏱️bounded-wait/🟦️.ts */
export const partitionRetryAllowedV1=(input:Readonly<{attempt:number;accepted:boolean;driftedServed:boolean;coherent:boolean;served?:boolean;elapsedMilliseconds:number;lastAttemptMilliseconds?:number;current:boolean}>,policy:SealedPolicyV1=sealedPolicyV1):boolean=>input.attempt<partitionAttemptsV1&&input.accepted&&!input.driftedServed&&!input.coherent&&(input.current||input.served!==true)&&input.elapsedMilliseconds+(input.lastAttemptMilliseconds??0)<(input.current?policy.lock.currentMaximumMilliseconds:policy.lock.followerMaximumMilliseconds);
/** 🧺️ Runs `run` for every path, at most `limit` at a time (`promotion.verify.stageParallel`), and answers one row per path in the order of the paths: its value or its error. The kernels of one start are promoted this way under one read generation, so a command leads one batch of promotions instead of one promotion after the other.
 * @see ../🧪️tests/🧺️shared-generation/🟦️.ts */
export async function promoteBatchV1<T>(paths:readonly string[],run:(path:string)=>Promise<T>,limit:number):Promise<readonly(Readonly<{value:T}>|Readonly<{error:unknown}>)[]>{
 const rows:(Readonly<{value:T}>|Readonly<{error:unknown}>)[]=new Array(paths.length);let next=0;
 const worker=async()=>{for(;;){const index=next++;if(index>=paths.length)return;try{rows[index]={value:await run(paths[index]!)};}catch(error){rows[index]={error};}}};
 await Promise.all(Array.from({length:Math.max(1,Math.min(Math.floor(limit)||1,paths.length))},worker));
 return rows;
}
/** 🔁️ What a promotion answers the trampoline. */
export interface TrampolinePromotionV1{readonly status:string;readonly pointer:Readonly<{digest:string}>}
/** 🔏️ What a command that runs only an implementation sealed from the current live tree asks of a promotion: never join one in flight, wait for it, and stop when the signal aborts. */
export interface TrampolineDemandV1{readonly current?:true;readonly signal:AbortSignal;readonly due?:()=>Promise<void>}
/** 🔌️ What the trampoline needs beyond Node: the entry of the store and the promotion of a drifted tree (live code, loaded only when the tree drifted). */
export interface TrampolineOptionsV1{readonly entry?:string;readonly backgroundAdmission?:<T>(environment:NodeJS.ProcessEnv,stageMegabytes:number,body:(environment:NodeJS.ProcessEnv,mode?:"full"|"segmented",stop?:AbortSignal)=>Promise<T>)=>Promise<T>;readonly promote?:(root:string,entry:string,environment:NodeJS.ProcessEnv,write:(text:string)=>void,stage?:boolean,generation?:NxAuthorizerReadSessionV1,demand?:TrampolineDemandV1,startedAtMs?:number)=>Promise<TrampolinePromotionV1>;readonly commit?:(root:string,entry:string,staged:SealedStagedV1,environment:NodeJS.ProcessEnv,write:(text:string)=>void,tested:Readonly<Record<string,unknown>>|null,signal?:AbortSignal)=>Promise<SealedStagedV1>;readonly discard?:(root:string,entry:string,staged:SealedStagedV1)=>unknown;readonly refresh?:(argv:readonly string[],environment:NodeJS.ProcessEnv)=>number|undefined;readonly refreshIdle?:(environment:NodeJS.ProcessEnv)=>boolean;readonly promotionCapacity?:(environment:NodeJS.ProcessEnv,write:(text:string)=>void,signal:AbortSignal|undefined,work:(admitted:NodeJS.ProcessEnv,signal:AbortSignal,due?:()=>Promise<void>)=>Promise<number>,ports?:Readonly<{phased?:boolean;asked?:boolean}>)=>Promise<number>;readonly groupRefresh?:(root:string,entry:string,kernels:readonly string[],environment:NodeJS.ProcessEnv)=>number|undefined;readonly policy?:SealedPolicyV1}
/** ⏳️ What a start does with the pointer it found. Under explicit promotion (the policy's `promotion.rule`) every command runs the promoted snapshot and a drift is only announced (`changed`), unless the snapshot is aged or this start is the restart of a command whose implementation yielded to a moved format stamp, see `sealedExplicitActionV1`. Under `drift` a heavy command promotes a drifted tree (or a snapshot without a receipt); a light command never waits for the stat walk while its snapshot is fresh, checks the tree once it is older, and then promotes before it runs only when the snapshot is old enough that running it would be wrong, or starts a detached promotion while it runs the snapshot. The facts of a check are kept in the store, so the next light commands skip it.
 * @see ../🟦️.ts the policy `light` and the plan, ../🧪️tests/🗂️store/🟦️.ts the laws */
export function startVerdictV1(root:string,store:SealedEntryV1,mode:ImplementationModeV1,pointer:SealedPointerV1|undefined,light:boolean,policy:SealedPolicyV1,restarted:boolean,current=false,stage=false,now=Date.now(),environment:Readonly<Record<string,string|undefined>>=process.env):Readonly<{action:"run"|"promote"|"refresh";start:boolean;changed:readonly string[]}>{
 if(mode==="promote"||!pointer)return{action:"promote",start:false,changed:[]};
 if(current)return{action:sealedExactSourceV1(root,readSealedReceiptV1(store,pointer.digest),policy,environment)?"run":"promote",start:false,changed:[]};
 if(policy.promotion.rule==="explicit"){
  let changed:readonly string[]=[];
  const checked=readSealedCheckedV1(store,pointer.digest),plan=sealedExplicitActionV1({now,promotedAtMs:pointer.promotedAtMs,checked,restarted,drifted:()=>{const receipt=readSealedReceiptV1(store,pointer.digest);changed=receipt?.tree?sealedTreeDriftV1(root,receipt.tree).changed:["."];return changed.length>0;},changedAtMs:()=>sealedChangedAtV1(root,changed),blocked:()=>{const known=readSealedBlockedV1(store);return known!==undefined&&!known.transient&&known.tree!=null&&sealedTreeDriftV1(root,known.tree).fresh;},current,stage,spread:publicationSpreadV1(hostname(),policy.promotion.spreadMilliseconds)},policy);
  if(plan.probed)writeSealedCheckedV1(store,{version:1,entry:store.entry,digest:pointer.digest,atMs:now,drifted:plan.drifted,refreshedAtMs:checked?.refreshedAtMs??null,...plan.drifted?{driftedSinceMs:checked?.drifted===true?checked.driftedSinceMs??checked.atMs:now}:{}});
  const background=plan.action==="promote"&&!restarted&&!current&&!stage&&now-pointer.promotedAtMs<policy.promotion.agedMilliseconds;
  return{action:background?"refresh":plan.action,start:background,changed:plan.notice?changed:[]};
 }
 if(!light){const receipt=readSealedReceiptV1(store,pointer.digest);return{action:!receipt?.tree||now-pointer.promotedAtMs>=policy.coalesceMilliseconds&&!sealedTreeDriftV1(root,receipt.tree).fresh?"promote":"run",start:false,changed:[]};}
 const checked=readSealedCheckedV1(store,pointer.digest),plan=sealedLightActionV1({now,promotedAtMs:pointer.promotedAtMs,checked,drifted:()=>{const receipt=readSealedReceiptV1(store,pointer.digest);return!receipt?.tree||!sealedTreeDriftV1(root,receipt.tree).fresh;},blocked:()=>{const known=readSealedBlockedV1(store);return known!==undefined&&!known.transient&&known.tree!=null&&sealedTreeDriftV1(root,known.tree).fresh;}},policy);
 if(plan.probed)writeSealedCheckedV1(store,{version:1,entry:store.entry,digest:pointer.digest,atMs:now,drifted:plan.drifted,refreshedAtMs:plan.start?now:checked?.refreshedAtMs??null});
 return{action:plan.action,start:plan.start,changed:[]};
}
/** 🔄️ Starts a detached refresh worker that independently admits publication before launching the promoter. */
function refreshV1(argv:readonly string[],environment:NodeJS.ProcessEnv,policy:SealedPolicyV1):number|undefined{
 try{
  const script=process.argv[1],language=sealedLanguagesV1(environment,policy)[0];
  if(!script||!language)return undefined;
  const worker=fileURLToPath(new URL("./📟️refresh.ts",import.meta.url));
  const child=spawn(process.execPath,[worker,language,script,...argv],{windowsHide:true,detached:true,stdio:"ignore",env:environment});
  child.on("error",()=>{});child.unref();return child.pid;
 }catch{return undefined;}
}

/** 🧯️ Withdraws the pointer of a snapshot that does not start here, when it still names that snapshot, so the next start promotes the tree again instead of failing on the same snapshot for ever. */
function withdrawV1(store:SealedEntryV1,digest:string):void{try{if(readSealedPointerV1(store)?.digest===digest)rmSync(store.pointer,{force:true});}catch{}}

const promoteLiveV1=async(root:string,entry:string,environment:NodeJS.ProcessEnv,write:(text:string)=>void,stage?:boolean,generation?:NxAuthorizerReadSessionV1,demand?:TrampolineDemandV1,startedAtMs?:number):Promise<TrampolinePromotionV1>=>(await import("../🔁️promoter/🟦️.ts")).promoteLiveTreeV1(root,entry,environment,write,demand?.signal,{stage:stage===true,...startedAtMs!==undefined?{commandStartedMs:startedAtMs}:{},...generation!==undefined?{generation}:{},...demand?.current===true?{current:true}:{},...demand?.due!==undefined?{due:demand.due}:{}});
const commitLiveV1=async(root:string,entry:string,staged:SealedStagedV1,environment:NodeJS.ProcessEnv,write:(text:string)=>void,tested:Readonly<Record<string,unknown>>|null,signal?:AbortSignal):Promise<SealedStagedV1>=>(await import("../🔁️promoter/🟦️.ts")).commitStagedLiveTreeV1(root,entry,staged,environment,write,tested,signal);
const discardLiveV1=async(root:string,entry:string,staged:SealedStagedV1):Promise<unknown>=>(await import("../🔁️promoter/🟦️.ts")).discardStagedLiveTreeV1(root,entry,staged);

/** 🏡️ Holds the retained implementation while scoped dependency sync operates on its matching original working directory. */
export async function withSealedDependencySyncWorkspaceV1<T>(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal:AbortSignal,body:(workspace:string)=>Promise<T>,workingDirectory=process.cwd()):Promise<T>{
 if(!args.includes("dependencies"))return body(root);
 const {parseBuildInvocationV1,readBuildDependencyInvocationV1,buildInvocationRequestsHelpV1}=await import("../../🧭️invocation/🟦️.ts"),selected=parseBuildInvocationV1(args,environment).args;
 if(selected[0]!=="dependencies"||selected[1]!=="sync"||selected[2]!=="--scope"||buildInvocationRequestsHelpV1(selected))return body(root);
 readBuildDependencyInvocationV1(selected);
 const {withSealedCaptureSourceV1}=await import("../🔁️promoter/🟦️.ts");
 return withSealedCaptureSourceV1(root,signal,async held=>{
  if(held&&held.origin!==await realpath(workingDirectory).catch(()=>undefined))throw Error("Retained dependency sync requires its original working directory / Synchronisierung aus einem festgehaltenen Quellstand erfordert dessen ursprüngliches Arbeitsverzeichnis");
  return body(held?.origin??root);
 });
}

/** 🚦️ Starts the build tool's front door from the sealed snapshot. This is the only code of the tool that runs from the live tree on every start, so it imports Node built-ins and the store reader only; everything heavier is loaded when it is needed. In `sealed` mode it compares the live tree with the tree the current snapshot was captured from (a stat fingerprint, no file read) and, when the tree drifted, promotes it from live code first (the store promotes only a tree that parses and boots, under one lock for all processes); a promotion that is blocked or fails says so in English and German and the last good snapshot runs, so a half-finished edit anywhere in the tool cannot stop a command. The live tree is never executed: `promote` promotes the whole generation (the door and every kernel) and runs nothing, a store without a snapshot that cannot be promoted, and a sealed door that ends before it reported that it started (a snapshot that no longer loads here; not on Windows, where the report cannot be trusted and a command must never run twice) end with exit 75 and, for the second, the withdrawn pointer, so the next start promotes again. Signals reach the sealed door, its exit code is ours. A light command checks the live tree only once its snapshot is older than `light.freshMilliseconds`: a drifted tree older than `light.promoteAfterMilliseconds` is promoted before the command runs, a younger one is promoted by a detached process while the command runs the snapshot (one notice, debounced), and a snapshot still older than `light.refuseAfterMilliseconds` after the promotion attempt is refused with exit 75 (under the `drift` rule; under explicit promotion a light command whose aged promotion did not move the snapshot runs the last good one, as a heavy command does). On POSIX the snapshot reaches the sealed door as an inherited read-only descriptor of its stored file (one read instead of a pipe through this process).
 * @see ../🛬️landing/🟦️.ts who promotes after a landing, ../🔁️promoter/🟦️.ts the promoter, ../🚪️entry/🟦️.ts the entry the snapshot runs, ../🟦️.ts the policy and the store */
async function startOnceV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv,options:TrampolineOptionsV1={}):Promise<void>{
 const policy=options.policy??sealedPolicyV1;
 if(sealedCurrentCommandV1(argv,policy))environment=replacementEnvironmentV1(environment);
 const collectorOnly=collectorStoredOnlyV1(argv,environment);let mode:ImplementationModeV1;
 try{mode=implementationModeV1(environment,policy);}catch(error){process.stderr.write((error as Error).message+"\n");process.exitCode=2;return;}
 if(collectorOnly)mode="sealed";
 const recoveryStored=collectorOnly||diagnosticStoredOnlyV1(argv,mode,environment);
 const entry=options.entry??repositoryCommandKernelKeyV1(fileURLToPath(new URL("../🚪️entry/🟦️.ts",import.meta.url))),pinRoot=environment.SEMIO_SEALED_PARTITION_PIN?environment.SEMIO_SEALED_PARTITION_ROOT??root:root,store=sealedEntryOfV1(pinRoot,entry,policy),languages=sealedLanguagesV1(environment),promote=options.promote??promoteLiveV1,say=(text:string)=>{try{process.stderr.write(text);}catch{}};
 const kernelArgs=argv[0]==="repo"?argv.slice(1):argv,everyKernel=everyKernelEntryV1(),plan=options.entry||mode==="promote"?undefined:repositoryCommandPartitionPlanV1(kernelArgs,environment),allKernels=options.entry?[]:mode==="promote"?everyKernel:partitionKernelEntriesV1(plan,everyKernel,Boolean(environment.SEMIO_SEALED_PARTITION_PIN));
 const entryKernel=plan===undefined?undefined:repositoryCommandKernelKeyV1(plan.hostEntry??plan.entry);
 const storedOnly=recoveryStored;
 if(mode==="promote"){
  try{
   const capacity=options.promotionCapacity??(await import("../🔁️promoter/🎟️capacity/🟦️.ts")).withSealedPromotionCapacityV1;
   const renewal=(await import("../✅️verification/🟦️.ts")).sealedVerifyCommandV1(argv,policy)===undefined;
   process.exitCode=await capacity(environment,say,undefined,async(admitted,signal,due)=>{
    try{for(const retired of retireOrphanedSealedEntriesV1(root,[entry,...allKernels],policy))say(sealedTextV1(languages,"retired",{entry:retired.split("/").slice(-2).join("/")},policy)+"\n");}catch{}
    return (await import("../✅️verification/🏃️promote/🟦️.ts")).promoteVerifiedV1({root,door:entry,kernels:allKernels,argv,environment:admitted,say,policy,signal,segmented:()=>(due as{mode?:()=>string}|undefined)?.mode?.()==="segmented",stage:(path,generation)=>promote(root,path,admitted,say,true,generation,{current:true,signal,...renewal&&due?{due}:{}}) as never,commit:(path,staged,tested)=>(options.commit??commitLiveV1)(root,path,staged,admitted,say,tested,signal),discard:(path,staged)=>(options.discard??discardLiveV1)(root,path,staged)});
   },{phased:renewal});
  }catch(error){say(sealedTextV1(languages,"promoter",{reason:sealedErrorTextV1(error,languages).replace(/\s+/gu," ").slice(0,200)})+"\n");process.exitCode=1;}
  return;
 }
 let backgroundStarted=false,foregroundStarted=false,refreshPointer:SealedPointerV1|undefined;
 let groupRefreshRequested=false;
 const requestGroupRefreshV1=async(pointer:SealedPointerV1,incoherent:boolean)=>{
  if(groupRefreshRequested||mode!=="sealed"||currentCommand||storedOnly||deferDrift||inheritedGroup||allKernels.length===0||Date.now()-pointer.promotedAtMs<policy.promotion.group.debounceMilliseconds)return;groupRefreshRequested=true;
  try{
   const {claimBackgroundPromotionV1,nameBackgroundPromotionV1}=await import("../📤️promotion/🟦️.ts"),joined=claimBackgroundPromotionV1(store,Date.now(),policy);
   if(joined!==undefined){say(sealedTextV1(languages,"joined",{pid:joined,digest:pointer.digest.slice(0,12)},policy)+"\n");return;}
   const pid=options.groupRefresh?options.groupRefresh(root,entry,allKernels,environment):(await import("./🧲️group/🟦️.ts")).startGroupRefreshV1(root,entry,allKernels,environment);
   if(pid!==undefined){nameBackgroundPromotionV1(store,pid,Date.now());say(sealedTextV1(languages,incoherent?"groupRefresh":"background",{pid,digest:pointer.digest.slice(0,12),promoted:new Date(pointer.promotedAtMs).toTimeString().slice(0,8)},policy)+"\n");}
  }catch(error){say(sealedTextV1(languages,"promoter",{reason:sealedErrorTextV1(error,languages).replace(/\s+/gu," ").slice(0,200)},policy)+"\n");}
 };
 const startBackgroundV1=async(pointer:SealedPointerV1)=>{
  if(backgroundStarted)return;
  if(!backgroundRefreshCommandV1(argv)){await requestGroupRefreshV1(pointer,false);return;}
  backgroundStarted=true;
  try{
   const {backgroundRefreshIdleV1,withIdleBackgroundRefreshClaimV1}=await import("./📟️refresh.ts");
   if(!(options.refreshIdle??backgroundRefreshIdleV1)(environment)){await requestGroupRefreshV1(pointer,false);return;}
   const {claimBackgroundPromotionV1,nameBackgroundPromotionV1}=await import("../📤️promotion/🟦️.ts");
   const start=()=>{
    const joined=claimBackgroundPromotionV1(store,Date.now(),policy);
    if(joined!==undefined){say(sealedTextV1(languages,"joined",{pid:joined,digest:pointer.digest.slice(0,12)},policy)+"\n");return;}
    const pid=(options.refresh??refreshV1)(argv,environment,policy);
    if(pid!==undefined){nameBackgroundPromotionV1(store,pid,Date.now());say((policy.promotion.rule==="explicit"?sealedTextV1(languages,"background",{pid,digest:pointer.digest.slice(0,12)},policy):sealedTextV1(languages,"stale",{digest:pointer.digest.slice(0,12),minutes:Math.floor((Date.now()-pointer.promotedAtMs)/60000),pid},policy))+"\n");}
   };
   if(options.refresh)start();
   else withIdleBackgroundRefreshClaimV1(environment,start);
  }catch(error){say(sealedTextV1(languages,"promoter",{reason:sealedErrorTextV1(error,languages).replace(/\s+/gu," ").slice(0,200)},policy)+"\n");}
 };

 const currentCommand=sealedCurrentCommandV1(argv,policy)||snapshotOriginOfRootV1(root)!==undefined,stageCommand=!currentCommand&&sealedStageCommandV1(environment,policy),commandLabel=argv.filter(token=>!token.startsWith("-")).join(" "),stop=new AbortController();
 const startedAtMs=Date.now();let promotionAccepted=true,stageReason:string|undefined,driftedServed=false,failedEntry:string|undefined,failedStatus="error",failedReason:string|undefined;const promoted=new Set<string>();
 const promoteGroup=async(paths:readonly string[],doorFirst=false):Promise<readonly(Readonly<{value:TrampolinePromotionV1}>|Readonly<{error:unknown}>)[]>=>{
  if(paths.length===0)return[];
  foregroundStarted=true;
  const capacity=options.promotionCapacity??(await import("../🔁️promoter/🎟️capacity/🟦️.ts")).withSealedPromotionCapacityV1;
  const retryBusy=currentCommand&&sealedAdoptionEnvironmentV1(environment,policy)!==undefined&&!automaticReinstallV1(argv,environment);
   const progressiveGrowth=(await import("../../🧠️memory/📋️slice-report/🏷️owner/🟦️.ts")).ownedSliceReportSinkV1(root,environment)!==undefined;
  for(;;){
  let outcomes:readonly(Readonly<{value:TrampolinePromotionV1}>|Readonly<{error:unknown}>)[]=[];
  const roundStartedMs=retryBusy?Date.now():startedAtMs;
  const status=await capacity(environment,say,stop.signal,async(admitted,signal,due)=>{
   const generation=createNxAuthorizerReadSessionV1(),demand:TrampolineDemandV1={signal,...currentCommand?{current:true as const}:{},...due?{due}:{}};
   const run=async(path:string)=>{signal.throwIfAborted();const entry=(await import("./🧲️group/🟦️.ts")).entrySessionV1(generation,due);try{const result=await promote(root,path,admitted,say,undefined,entry.session,demand,roundStartedMs);if(result.status==="drifted-served"){driftedServed=true;promoted.add(path);}else if(["fresh","refreshed","promoted","served"].includes(result.status))promoted.add(path);return promotionSummaryV1(result);}finally{entry.release();}};
   try{
    const first=doorFirst?await promoteBatchV1(paths.slice(0,1),run,1):[];
    outcomes=first.some(row=>"error" in row)?first:[...first,...await promoteBatchV1(doorFirst?paths.slice(1):paths,run,(due as{mode?:()=>string}|undefined)?.mode?.()==="segmented"?1:stageParallelOnHostV1(policy,admitted))];
    return 0;
   }finally{generation.files.clear();generation.directories.clear();generation.listings.clear();generation.kinds.clear();}
  },{phased:true,progressiveGrowth,asked:currentCommand});
  if(status!==0)throw Error("Foreground promotion capacity did not complete");
  if(retryBusy&&!stop.signal.aborted&&outcomes.some(row=>"value" in row&&row.value.status==="busy")&&outcomes.every(row=>"value" in row&&["busy","fresh","refreshed","promoted","served","drifted-served"].includes(row.value.status))){
   say(languages.map(language=>language==="de"?"[implementation] Eine Beförderung läuft; warte und versuche es erneut.":"[implementation] A promotion is running; waiting and retrying.").join(" / ")+"\n");
   await new Promise<void>(resolve=>{const done=()=>{clearTimeout(timer);stop.signal.removeEventListener("abort",done);resolve();},timer=setTimeout(done,policy.lock.pollMilliseconds);stop.signal.addEventListener("abort",done,{once:true});if(stop.signal.aborted)done();});
   continue;
  }
  for(const[index,row]of outcomes.entries())if("value" in row&&!["fresh","refreshed","promoted","served","drifted-served"].includes(row.value.status)){promotionAccepted=false;failedEntry??=paths[index];if(failedStatus==="error")failedStatus=row.value.status;}
  return outcomes;
  }
 };
 const onSignal=()=>{if(stop.signal.aborted)process.exit(130);stop.abort();};
 process.on("SIGINT",onSignal);process.on("SIGTERM",onSignal);
 const releaseSignals=()=>{process.off("SIGINT",onSignal);process.off("SIGTERM",onSignal);};
 const inheritedToken=environment.SEMIO_SEALED_PARTITION_PIN||undefined,inherited=inheritedToken?readPartitionPinV1(pinRoot,inheritedToken,policy):undefined,inheritedGroup=inherited&&inheritedPartitionValidV1(inheritedToken!==undefined,true,inherited.door.entry===entry,inherited.door.digest===environment.SEMIO_SEALED_DOOR_DIGEST&&partitionGroupDigestV1(inherited)===environment.SEMIO_SEALED_PARTITION_DIGEST,allKernels.every(path=>inherited.kernels.some(value=>value.entry===path)))?inherited:undefined;
 const failureShownV1=(path:string|undefined=failedEntry)=>promotionFailureReasonV1({rows:((path?readSealedBlockedV1(sealedEntryOfV1(root,path,policy))?.rows:undefined)??[]).slice(0,policy.shownBlockedRows).map(row=>sealedTextV1(["en"],"blockedRow",{path:row.path,line:row.line,column:row.column,message:row.message})).join("; "),cause:failedReason,status:failedStatus});
 const servesWholeV1=stageCommand||currentCommand,unservedV1=(missing:readonly string[])=>sealedTextV1(languages,"groupUnserved",{command:commandLabel,missing:missing.map(path=>path.split("/").slice(-2).join("/")).join(", "),reason:stageReason??failureShownV1()},policy)+"\n";
 let pin:string|undefined,pinned:string|undefined,noneSaid=false,pointer=inheritedGroup?.door??readSealedPointerV1(store);
 const light=sealedLightCommandV1(argv,door.light.map(row=>row.operation)),restarted=(Number.parseInt(environment[stamps.$defs.Protocol.const.reexecutionEnvironment]??"0",10)||0)>0,deferDrift=deferCapacityRunDriftV1(argv,mode,currentCommand,restarted,pointer!==undefined);
 if(inheritedToken&&!inheritedGroup){releaseSignals();say("Strict inherited partition admission required / Strikte Zulassung der geerbten Partition erforderlich\n");process.exitCode=1;return;}
 const verdict=storedOnly||inheritedGroup||deferDrift?{action:"run" as const,start:false,changed:[]}:startVerdictV1(root,store,mode,pointer,light,policy,restarted,currentCommand,stageCommand,startedAtMs,environment);
 if(!inheritedGroup&&verdict.action==="promote"){
  if(currentCommand)say(sealedTextV1(languages,"current",{command:commandLabel},policy)+"\n");
  try{
   const failed=(await promoteGroup([entry,...allKernels],true)).find(row=>"error" in row);if(failed&&"error" in failed)throw failed.error;
  }catch(error){
   const message=sealedErrorTextV1(error,languages);failedReason??=promotionCauseTextV1(error,languages);
   noneSaid=(error as{code?:string}).code==="SEMIO_IMPLEMENTATION_NONE";if(stageCommand){stageReason=message.replace(/\s+/gu," ").slice(0,200);promotionAccepted=false;}if(currentCommand){promotionAccepted=false;failedEntry??=entry;}say(noneSaid?message+"\n":sealedTextV1(languages,"promoter",{reason:message.replace(/\s+/gu," ").slice(0,200)})+"\n");
  }
  pointer=readSealedPointerV1(store);
  if(stageCommand&&pointer&&(stageReason!==undefined||!promotionAccepted)){
   const shown=failureShownV1();
   say(sealedTextV1(languages,"stageFallback",{command:commandLabel,reason:stageReason??failedStatus,rows:shown,digest:pointer.digest.slice(0,12),age:Math.max(0,Math.round((Date.now()-pointer.promotedAtMs)/60000))+" min"},policy)+"\n");
  }
  if(light&&pointer&&policy.promotion.rule!=="explicit"&&Date.now()-pointer.promotedAtMs>=policy.light.refuseAfterMilliseconds){
   const shown=failureShownV1(entry);
   say(sealedTextV1(languages,"refused",{digest:pointer.digest.slice(0,12),hours:Math.floor((Date.now()-pointer.promotedAtMs)/3600000),rows:shown,variable:policy.modeVariable},policy)+"\n");releaseSignals();process.exitCode=75;return;
  }
 }else if(!inheritedGroup&&verdict.action==="refresh"&&verdict.start&&pointer){
  refreshPointer=pointer;
 }else if(!inheritedGroup&&verdict.changed.length&&pointer)say(sealedTextV1(languages,"unpromoted",{count:verdict.changed.length,first:verdict.changed[0]!,digest:pointer.digest.slice(0,12),promoted:new Date(pointer.promotedAtMs).toTimeString().slice(0,8),variable:policy.modeVariable},policy)+"\n");
 if(stop.signal.aborted){releaseSignals();process.exitCode=130;return;}
 const selectedPointers:SealedPointerV1[]=[],due:string[]=[];
 for(const selectedEntry of inheritedGroup?[]:allKernels){
  const kernelStore=sealedEntryOfV1(root,selectedEntry,policy),selected=readSealedPointerV1(kernelStore);
  const kernelVerdict=storedOnly||deferDrift&&selected?{action:"run" as const,start:false}:startVerdictV1(root,kernelStore,mode,selected,light,policy,restarted,currentCommand,stageCommand,startedAtMs,environment);
  if(kernelVerdict.action==="refresh"&&kernelVerdict.start&&selected&&!inheritedGroup)refreshPointer??=selected;
  if((kernelVerdict.action==="promote"||kernelVerdict.action==="refresh"&&!kernelVerdict.start)&&(!selected||!promoted.has(selectedEntry)))due.push(selectedEntry);
 }
 if(stageReason!==undefined)due.length=0;
 try{for(const[index,row]of(await promoteGroup(due)).entries())if("error" in row){promotionAccepted=false;failedEntry??=due[index];const cause=promotionCauseTextV1(row.error,languages);failedReason??=cause;say(sealedTextV1(languages,"kernelFailed",{entry:due[index]!.split("/").slice(-2).join("/"),reason:cause},policy)+"\n");}}catch(error){promotionAccepted=false;failedEntry??=due[0];failedReason??=promotionCauseTextV1(error,languages);say(sealedErrorTextV1(error,languages)+"\n");}
 if(stop.signal.aborted){releaseSignals();process.exitCode=130;return;}
 for(const selectedEntry of inheritedGroup?[]:allKernels){const selected=readSealedPointerV1(sealedEntryOfV1(root,selectedEntry,policy));if(selected)selectedPointers.push(selected);}
 let lastAttemptMilliseconds=0;
 for(let attempt=0;!storedOnly&&!deferDrift&&!inheritedGroup&&allKernels.length&&pointer&&selectedPointers.length===allKernels.length;attempt++){
  const coherent=partitionUsableV1(root,partitionGroupV1(pointer,selectedPointers),policy),served=!coherent&&!currentCommand&&partitionServesV1(root,entry,allKernels,policy,root);
  if(!partitionRetryAllowedV1({attempt,accepted:promotionAccepted,driftedServed,coherent,served,elapsedMilliseconds:Date.now()-startedAtMs,lastAttemptMilliseconds,current:currentCommand},policy)){if(served)await requestGroupRefreshV1(pointer,true);break;}
  const began=Date.now();
  try{const failed=(await promoteGroup([entry,...allKernels],true)).find(row=>"error" in row);if(failed&&"error" in failed)throw failed.error;}catch(error){promotionAccepted=false;failedReason??=promotionCauseTextV1(error,languages);say(sealedErrorTextV1(error,languages)+"\n");break;}
  lastAttemptMilliseconds=Date.now()-began;
  pointer=readSealedPointerV1(store);selectedPointers.length=0;
  for(const selectedEntry of allKernels){const selected=readSealedPointerV1(sealedEntryOfV1(root,selectedEntry,policy));if(selected)selectedPointers.push(selected);}
 }
 if(refreshPointer&&!foregroundStarted&&!groupRefreshRequested&&!stop.signal.aborted)await startBackgroundV1(refreshPointer);
 releaseSignals();
 if(stop.signal.aborted){process.exitCode=130;return;}
 if(currentCommand&&!inheritedGroup&&promotionAccepted){
  const session=sealedDriftSessionV1();
  const bad=pointer&&[pointer,...selectedPointers].find(held=>!sealedExactSourceV1(root,readSealedReceiptV1(sealedEntryOfV1(root,held.entry,policy),held.digest),policy,environment,session));
  if(!pointer||selectedPointers.length!==allKernels.length||bad||(allKernels.length>0&&!partitionUsableV1(root,partitionGroupV1(pointer,selectedPointers),policy))){
   promotionAccepted=false;failedEntry??=bad?.entry??entry;failedStatus="unstable";failedReason??=sealedTextV1(languages,"currentExactSource",{},policy);
  }
 }
 if(currentCommand&&!inheritedGroup&&!promotionAccepted){
  if(stop.signal.aborted){say(sealedTextV1(languages,"currentCancelled",{command:commandLabel},policy)+"\n");process.exitCode=130;return;}
  const shown=failureShownV1();
  const adoption=pointer!==undefined&&readSealedLoaderV1(store,pointer)!==undefined?sealedAdoptionEnvironmentV1(environment,policy):undefined;
  if(adoption===undefined){say(sealedTextV1(languages,"currentRefused",{command:commandLabel,status:failedStatus,rows:shown},policy)+"\n");process.exitCode=75;return;}
  say(sealedTextV1(languages,"currentAdopting",{command:commandLabel,status:failedStatus,rows:shown,digest:pointer!.digest.slice(0,12)},policy)+"\n");
  environment={...environment,...adoption};
 }
 if(inheritedGroup&&inheritedToken){try{pin=adoptPartitionPinV1(pinRoot,inheritedToken,policy);pinned=partitionGroupDigestV1(inheritedGroup);}catch(error){say(sealedErrorTextV1(error,languages)+"\n");process.exitCode=1;return;}}
 else if(allKernels.length){try{const candidate=promotionAccepted&&pointer&&selectedPointers.length===allKernels.length?partitionGroupV1(pointer,selectedPointers):undefined,admission=acquirePartitionGroupV1(root,entry,allKernels,candidate,policy,root,entryKernel);if(currentCommand&&promotionAccepted&&!admission.committed){
  releasePartitionPinV1(pinRoot,admission.token,policy);
  say(sealedTextV1(languages,"currentRefused",{command:commandLabel,status:"unstable",rows:sealedTextV1(languages,"currentExactSource",{},policy)},policy)+"\n");process.exitCode=75;return;
 }if(servesWholeV1&&admission.missing.length){releasePartitionPinV1(pinRoot,admission.token,policy);say(unservedV1(admission.missing));process.exitCode=75;return;}pin=admission.token;pinned=partitionGroupDigestV1(admission.group);pointer=admission.group.door;if(admission.missing.length)say(sealedTextV1(languages,"partitionFallback",{missing:admission.missing.map(path=>path.split("/").slice(-2).join("/")).join(", "),promoted:new Date(pointer.promotedAtMs).toTimeString().slice(0,8)},policy)+"\n");}catch(error){const unserved=servesWholeV1||!promotionAccepted;say(unserved?unservedV1(allKernels)+sealedErrorTextV1(error,languages)+"\n":sealedErrorTextV1(error,languages)+"\n");process.exitCode=storedOnly||unserved?75:1;return;}}
 const loader=pointer&&readSealedLoaderV1(store,pointer);
 let readsGraph=false;try{readsGraph=repositoryCommandMemoryCappedV1(kernelArgs,environment);}catch{}
 if(!pointer||loader===undefined){if(pin){releasePartitionPinV1(pinRoot,pin,policy);say("Pinned authenticated door is unavailable.\n");process.exitCode=1;return;}if(!noneSaid)say(sealedTextV1(languages,"none",{rows:failureShownV1(),variable:policy.modeVariable},policy)+"\n");process.exitCode=75;return;}
 let retry=false;
 try{
 const launch=capturedLoaderArgumentsV1(loader,[pointer.digest,doorRoleV1,...argv],store.directory);
 if(!capturedCommandLineFitsV1(process.execPath,launch,policy.maximumCommandLineCharacters)){say(sealedTextV1(languages,"commandPublicationBounded",{},policy)+"\n");process.exitCode=2;return;}
 await withSealedDependencySyncWorkspaceV1(root,kernelArgs,environment,stop.signal,async workspace=>{
 let snapshot:number|undefined;
 if(process.platform!=="win32")try{snapshot=openSync(store.snapshot(pointer.digest),"r");if(fstatSync(snapshot).size!==pointer.bytes){closeSync(snapshot);if(pin){say("Pinned authenticated door changed.\n");process.exitCode=1;return;}withdrawV1(store,pointer.digest);say(sealedTextV1(languages,"startup",{reason:"snapshot size changed / Größe des Schnappschusses geändert"},policy)+"\n");process.exitCode=75;return;}}catch{if(snapshot!==undefined)try{closeSync(snapshot);}catch{}if(pin){say("Pinned authenticated door is unavailable.\n");process.exitCode=1;return;}withdrawV1(store,pointer.digest);say(sealedTextV1(languages,"startup",{reason:"snapshot missing / Schnappschuss fehlt"},policy)+"\n");process.exitCode=75;return;}
 let notStarted:SealedDoorNotStartedV1|undefined;
 const code=await runSealedDoorV1({onNotStarted:value=>{notStarted=value;},launch,snapshotPath:store.snapshot(pointer.digest),...snapshot!==undefined?{snapshotDescriptor:snapshot}:{},root:workspace,environment:{...environment,...entryKernel===undefined?{}:{[kernelSchema.properties.door.const.kernelVariable]:entryKernel},...plan?.namedFleetRun?{[kernelSchema.properties.nesting.const.namedFleetRun.fallbackEnvironment]:kernelSchema.properties.nesting.const.namedFleetRun.fallbackOff}:{}},readsGraph,...pin&&pinned?{pin,pinned,pinRoot}:{},startReportMilliseconds:policy.startReportMilliseconds});
 if(code===undefined){say(sealedTextV1(languages,"startup",{reason:"no start report / keine Startmeldung"})+"\n");if(pin&&inheritedGroup){process.exitCode=1;return;}if(notStarted!==undefined&&!failedOwnedDoorStartV1(notStarted)){process.exitCode=75;return;}withdrawV1(store,pointer.digest);for(const kernel of selectedPointers)withdrawV1(sealedEntryOfV1(root,kernel.entry,policy),kernel.digest);if(environment["SEMIO_SEALED_START_RETRY"]!=="1"){retry=true;return;}process.exitCode=75;return;}
 process.exitCode=code;
 });
 }finally{if(pin)releasePartitionPinV1(pinRoot,pin,policy);if(retry)await startOnceV1(root,argv,{...environment,SEMIO_SEALED_START_RETRY:"1"},options);}
}

/** 🗃️ The start of a copy of a checkout: the front door runs from the stored snapshots of the checkout that owns the store, working on `root`. No branch here promotes, refreshes, retires, withdraws or records a check; a reader pin, removed at the end, is its only write. What the store cannot serve ends the command as not verified. */
async function startStoredV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv,options:TrampolineOptionsV1):Promise<void>{
 const policy=options.policy??sealedPolicyV1,languages=sealedLanguagesV1(environment,policy),kernelArgs=argv[0]==="repo"?argv.slice(1):argv;
 const refuse=(what:string):void=>{process.stderr.write(sealedTextV1(languages,"storedRefused",{what},policy)+"\n");process.exitCode=75;};
 const named=(path:string):string=>path.split("/").slice(-2).join("/");
 let owner="",pin:string|undefined;
 try{
  const plan=options.entry?undefined:repositoryCommandPartitionPlanV1(kernelArgs,environment),entry=options.entry??repositoryCommandKernelKeyV1(fileURLToPath(new URL("../🚪️entry/🟦️.ts",import.meta.url)));
  const kernels=options.entry?[]:partitionKernelEntriesV1(plan,everyKernelEntryV1(),false),entryKernel=plan===undefined?undefined:repositoryCommandKernelKeyV1(plan.hostEntry??plan.entry);
  owner=sealedStoreOwnerV1(root,policy);
  const pointers=[entry,...kernels].map(path=>{const held=readSealedPointerV1(sealedEntryOfV1(owner,path,policy));if(!held)throw Error(named(path));return held;});
  let pointer=pointers[0]!,pinned:string|undefined;
  if(kernels.length){
   let admission:ReturnType<typeof acquirePartitionGroupV1>|undefined;
   try{admission=acquirePartitionGroupV1(owner,entry,kernels,undefined,policy,owner,entryKernel);}catch{}
   if(admission?.missing.length){releasePartitionPinV1(owner,admission.token,policy);admission=undefined;}
   const group=admission?.group??partitionGroupV1(pointer,pointers.slice(1));
   pin=admission?.token??pinPartitionCandidateV1(owner,group,policy);
   if(pin===undefined)throw Error(named(entry));
   pinned=partitionGroupDigestV1(group);pointer=group.door;
  }
  const store=sealedEntryOfV1(owner,entry,policy),loader=readSealedLoaderV1(store,pointer);
  if(loader===undefined)throw Error(named(entry));
  const launch=capturedLoaderArgumentsV1(loader,[pointer.digest,doorRoleV1,...argv],store.directory);
  let readsGraph=false;try{readsGraph=repositoryCommandMemoryCappedV1(kernelArgs,environment);}catch{}
  const code=await runSealedDoorV1({launch,snapshotPath:store.snapshot(pointer.digest),root,environment:{...replacementEnvironmentV1(environment),[policy.modeVariable]:policy.defaultMode,...entryKernel===undefined?{}:{[kernelSchema.properties.door.const.kernelVariable]:entryKernel},...plan?.namedFleetRun?{[kernelSchema.properties.nesting.const.namedFleetRun.fallbackEnvironment]:kernelSchema.properties.nesting.const.namedFleetRun.fallbackOff}:{}},readsGraph,...pin&&pinned?{pin,pinned,pinRoot:owner}:{},startReportMilliseconds:policy.startReportMilliseconds});
  if(code===undefined)refuse(named(entry));else process.exitCode=code;
 }catch(error){refuse(sealedErrorTextV1(error,languages).replace(/\s+/gu," ").slice(0,200));}
 finally{if(pin)releasePartitionPinV1(owner,pin,policy);}
}

/** 🛰️ Starts the front door and supervises its restarts: this process is the one restart loop of the command, so a worker that yielded to a moved implementation (it ends with the restart exit code and leaves a request) is replaced by the next start of the same command in this process, which promotes the current implementation again, instead of starting a door below the door. The chain stays this process and one worker however often the implementation changes, and the replacement is never a door for a command that already has one. A worker that only waits for host capacity ends with a ticket, and this process then becomes the small program that waits in its place (`🚶️outside`).
 * @see ../../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs the loop, ../../🧷️format-stamps/🔄️reexec/🟨️.mjs the worker side */
export async function startImplementationV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv,options:TrampolineOptionsV1={}):Promise<void>{
 environment={...scopedPinEnvironmentV1(environment)} as NodeJS.ProcessEnv;
 if(environment[TRAMPOLINE_OUTSIDE_V1.round]?.split(".")[1]!==String(process.pid)){delete environment[TRAMPOLINE_OUTSIDE_V1.round];delete environment[TRAMPOLINE_OUTSIDE_V1.since];}
 if(existsSync(new URL("../../🚪️door/🚶️outside/📜️script.ts",import.meta.url)))environment[TRAMPOLINE_OUTSIDE_V1.door]=String(process.pid);else delete environment[TRAMPOLINE_OUTSIDE_V1.door];
 const settleOffer=environment[TRAMPOLINE_OUTSIDE_V1.offer]===undefined?undefined:(await outsideV1()).watchHostQueueOfferV1(environment),policy=options.policy??sealedPolicyV1;
 const once=async(next:readonly string[],env:NodeJS.ProcessEnv)=>{
  if(sealedRunsStoredV1(root,env,policy)){await startStoredV1(root,next,env,options);return;}
  if(!automaticReinstallV1(next,env)&&!(env[policy.modeVariable]==="promote"&&backgroundPromotionV1(env))){await startOnceV1(root,next,env,options);return;}
  try{await(options.backgroundAdmission??withBackgroundPromotionCapacityV1)(env,policy.promotion.verify.stageMegabytes,(admitted,admittedMode="full",stop)=>startOnceV1(root,next,admitted,{...options,promotionCapacity:options.promotionCapacity??admittedPromotionCapacityV1(admittedMode,stop)}));}
  catch(error){process.stderr.write(sealedErrorTextV1(error,sealedLanguagesV1(env,policy))+"\n");process.exitCode=automaticReinstallV1(next,env)?75:1;}
 };
 const code=await superviseWorkersV1({argv,environment,run:async(next,env)=>{process.exitCode=undefined;await once(next,(env[TRAMPOLINE_OUTSIDE_V1.ticket]===undefined?env:(await outsideV1()).standOutsideV1(next,env)) as NodeJS.ProcessEnv);return typeof process.exitCode==="number"?process.exitCode:undefined;}});
 settleOffer?.();process.exitCode=code;
}
