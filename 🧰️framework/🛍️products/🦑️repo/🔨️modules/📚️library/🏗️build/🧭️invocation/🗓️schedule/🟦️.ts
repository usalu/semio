import {createHash,randomUUID} from "node:crypto";
import {formatStampProtocolV1,staleImplementationOfV1} from "../../🧷️format-stamps/🟨️.mjs";
import {staleImplementationV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {lstat,opendir} from "node:fs/promises";
import {dirname,isAbsolute,join,relative} from "node:path";
import {rustCrateOfPathV1,rustGraphV1,rustMountedRootsByCrateV1,type RustGraphV1} from "../../🦀️rust-change/🟦️.ts";
import {cargoFingerprintRootsV1,createRustCargoSourceReaderV1} from "../../🦀️rust-change/📖️cargo-source/🟦️.ts";
import {currentAgentSessionV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {queueRequestArgumentsV1} from "../../📋️queue-view/🟦️.ts";
import {openHostSchedulerStoreV1,scheduledEstimateV1} from "../../🗓️scheduler/📈️learn/🟦️.ts";
import {runScheduledV1,SCHEDULED_JOB_V1,type ScheduledContextV1,type ScheduledResultV1} from "../../🗓️scheduler/🎟️ticket/🟦️.ts";
import {SCHEDULER_POLICY_V1,schedulerTextV1,type JobMergeV1,type JobRequestV1,type SchedulerLanguageV1,type SchedulerPolicyV1} from "../../🗓️scheduler/🟦️.ts";
import type {SchedulerStoreV1} from "../../🗓️scheduler/💾️store/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import {appendTaskLogV1,followTaskLogV1,openTaskLogV1,taskLogPathV1} from "./📜️task-log/🟦️.ts";
import {cargoCommandIsLightV1,cargoLightScheduledEstimateV1,cargoScheduledEstimateV1} from "./🏷️work-class/🟦️.ts";
import {UNIT_CEILING_POLICY_V1,unitGrantMegabytesV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts";

/** 🧬️ The content identity of the work a plan asks for: SHA-256 over the sorted `project:target=key` of every scoped task (the key is the fingerprint of its declaration, its inputs and its dependencies), so two plans of different tree revisions are the same work exactly when every task has the same key; a plan without task keys falls back to its generation. */
export function planFingerprintV1(plan:Readonly<{keys:Readonly<Record<string,string>>;scoped:Readonly<{tasks:readonly Readonly<{project:string;target:string}>[]}>;generationKey:string}>):string{
 const rows=plan.scoped.tasks.map(task=>`${task.project}:${task.target}`).filter(id=>plan.keys[id]!==undefined).sort().map(id=>`${id}=${plan.keys[id]}`);
 return createHash("sha256").update(rows.length>0?rows.join("\n"):"generation:"+plan.generationKey).digest("hex");
}

/** 🧬️ Hashes the sorted path, size and modification time of each file in a script command's working directory. The walk skips the declared output and dependency trees. An unreadable or oversized walk gets a unique fingerprint, while cancellation ends the read. */
export async function commandFingerprintV1(cwd:string,policy:Pick<SchedulerPolicyV1,"fingerprintEntries"|"fingerprintSkips"|"fingerprintSkipPrefixes">=SCHEDULER_POLICY_V1,signal?:AbortSignal):Promise<string>{
 const rows:string[]=[],pending=[cwd];
 let visited=0;
 try{
  while(pending.length>0){
   signal?.throwIfAborted();
   const directory=pending.pop()!;
   for await(const entry of await opendir(directory)){
    signal?.throwIfAborted();
    if(++visited>policy.fingerprintEntries)return"unbounded:"+randomUUID();
    if(policy.fingerprintSkips.includes(entry.name)||policy.fingerprintSkipPrefixes.some(prefix=>entry.name.startsWith(prefix)))continue;
    const path=join(directory,entry.name);
    if(entry.isDirectory()){pending.push(path);continue;}
    const status=await lstat(path);rows.push(`${path.slice(cwd.length)}\0${status.size}\0${Math.floor(status.mtimeMs)}`);
   }
  }
 }catch{signal?.throwIfAborted();return"unreadable:"+randomUUID();}
 signal?.throwIfAborted();
 const hash=createHash("sha256").update(cwd).update("\n");
 rows.sort().forEach((row,index)=>{if(index)hash.update("\n");hash.update(row);});
 return hash.digest("hex");
}

const CARGO_ENVIRONMENT_V1=/^(?:RUSTFLAGS|RUSTDOCFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_BUILD_.*|CARGO_PROFILE_.*|CARGO_TARGET_.*|CARGO_TARGET_DIR|RUSTC_WRAPPER|RUSTUP_TOOLCHAIN)$/u;
const CARGO_ROOT_FILES_V1=["Cargo.toml","Cargo.lock","rust-toolchain","rust-toolchain.toml",".cargo/config.toml",".cargo/config"];

/** 🧾️ Validates the named environment inputs shared by Cargo fingerprinting and test merging. */
export function cargoRuntimeInputsV1(environment:NodeJS.ProcessEnv):ReadonlySet<string>|undefined{
 const names=environment.SEMIO_CARGO_RUNTIME_INPUTS?.split(",")??[];
 const inputs=new Set(names);
 if(names.length>32||inputs.size!==names.length||names.some(name=>!(/^[A-Z_][A-Z0-9_]{0,127}$/u.test(name))||environment[name]===undefined))return undefined;
 return inputs;
}

/** 🌡️ The Cargo environment that changes what a command compiles (`RUSTFLAGS`, `CARGO_BUILD_*`, `CARGO_PROFILE_*`, ...) plus the named runtime inputs, sorted by name. */
export function cargoEnvironmentStampV1(environment:NodeJS.ProcessEnv,runtimeInputs:ReadonlySet<string>=new Set()):readonly (readonly [string,string])[]{
 return Object.entries(environment).filter((row):row is [string,string]=>row[1]!==undefined&&(CARGO_ENVIRONMENT_V1.test(row[0])||runtimeInputs.has(row[0]))).sort(([left],[right])=>left<right?-1:1);
}

/** 🦀️ The package selection of a cargo command line (the arguments after `--`): the names after `-p`, `--package` (also `--package=x`, `-px`), `workspace` for `--workspace` and `--all`, the names after `--exclude`; nothing named selects the package of the working directory. */
export function cargoSelectionV1(cargoArguments:readonly string[]):Readonly<{packages:readonly string[];workspace:boolean;excluded:readonly string[]}>{
 const packages:string[]=[],excluded:string[]=[];let workspace=false;
 for(let at=0;at<cargoArguments.length;at++){
  const token=cargoArguments[at]!,next=cargoArguments[at+1];
  if(token==="--workspace"||token==="--all"){workspace=true;continue;}
  const named=token.startsWith("--package=")?token.slice(10):token.startsWith("--exclude=")?token.slice(10):token.startsWith("-p")&&token.length>2&&!token.startsWith("--")?token.slice(2):undefined;
  if(named!==undefined){(token.startsWith("--exclude=")?excluded:packages).push(named);continue;}
  if((token==="-p"||token==="--package")&&next!==undefined){packages.push(next);at++;}
  else if(token==="--exclude"&&next!==undefined){excluded.push(next);at++;}
 }
 return{packages,workspace,excluded};
}

/** 🔭️ The packages a cargo selection compiles: the selected packages (the whole workspace, the `-p` names, or the package of the working directory when nothing is named) without the excluded ones, plus every workspace member they depend on; `undefined` when a named package or the working directory belongs to no member.
 * @see ./🧪️tests/🏷️work-class/🟦️.test.ts */
export function cargoReachV1(selection:ReturnType<typeof cargoSelectionV1>,graph:Pick<RustGraphV1,"directories"|"dependencies">,ownerOfWorkingDirectory:()=>string|undefined):ReadonlySet<string>|undefined{
 const seeds=selection.workspace?[...graph.directories.keys()].sort():[...selection.packages];
 if(!selection.workspace&&seeds.length===0){
  const owner=ownerOfWorkingDirectory();
  if(owner===undefined)return undefined;
  seeds.push(owner);
 }
 if(seeds.some(name=>!graph.directories.has(name)))return undefined;
 const reach=new Set<string>(seeds.filter(name=>!selection.excluded.includes(name))),pending=[...reach];
 while(pending.length>0)for(const dependency of graph.dependencies.get(pending.pop()!)??[])if(!reach.has(dependency)){reach.add(dependency);pending.push(dependency);}
 return reach;
}

/** 📐️ How many packages a cargo command line compiles, for the reservation of its closure bucket; `undefined` for a whole-workspace command, a command without a `--` part or a selection that cannot be resolved (the flat compile reservation then applies). */
export function cargoClosureSizeV1(args:readonly string[],graph:Pick<RustGraphV1,"directories"|"dependencies">,ownerOfWorkingDirectory:()=>string|undefined):number|undefined{
 const boundary=args.indexOf("--");
 if(boundary<0)return undefined;
 const selection=cargoSelectionV1(args.slice(boundary+1));
 return selection.workspace?undefined:cargoReachV1(selection,graph,ownerOfWorkingDirectory)?.size||undefined;
}

/** 📏️ The class and reservation of a `repo cargo` command: a subcommand that never compiles (`metadata`, `tree`, ...) is a `script` job that books the light class; any other command books a reservation scaled by the size of the package closure it compiles (see {@link cargoScheduledEstimateV1}), and an unreadable graph or selection books the flat compile reservation. */
export async function scheduledCargoWorkV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,ports:Readonly<{graph?:RustGraphV1|null}>={}):Promise<Readonly<{class?:"script";estimate:Awaited<ReturnType<typeof cargoScheduledEstimateV1>>}>>{
 if(cargoCommandIsLightV1(args))return{class:"script",estimate:await cargoLightScheduledEstimateV1(environment)};
 let closure:number|undefined;
 try{if(ports.graph!==null){const graph=ports.graph??rustGraphV1(root);closure=cargoClosureSizeV1(args,graph,()=>rustCrateOfPathV1((isAbsolute(cwd)?relative(root,cwd):cwd).split("\\").join("/"),graph)?.crate);}}catch{}
 return{estimate:await cargoScheduledEstimateV1(closure,environment)};
}

/** 🧬️ The content identity of what a `repo cargo` command compiles, from its real inputs and not from a directory scan: the selected packages (the workspace, `-p` names, or the package of the working directory), the whole command line after `--` (profile, features, target, test selection), the cargo environment that changes the output (`RUSTFLAGS`, \`CARGO_BUILD_*\`, \`CARGO_PROFILE_*\`, ...), the workspace root files (manifest, lock file, toolchain, cargo config) and the Cargo workspace manifest and lock file of those members, and the SHA-256 of every file of every workspace member the selection depends on (the forward closure of the dependency graph of the checkout, `rustCrateFilesV1`, with the source roots mounted for a member from outside its directory). A selection that cannot be resolved, a command without a `--` part or a graph that cannot be read gets a unique fingerprint, so such a command is never merged. Names listed in SEMIO_CARGO_RUNTIME_INPUTS also bind their exact environment values to the scheduled job. Invalid or missing declarations prevent coalescing. */
export async function cargoFingerprintV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,ports:Readonly<{graph?:RustGraphV1;reader?:ReturnType<typeof createRustCargoSourceReaderV1>;signal?:AbortSignal}>={}):Promise<string>{
 const unique=():string=>"unresolved:"+randomUUID(),boundary=args.indexOf("--");
 ports.signal?.throwIfAborted();
 if(boundary<0)return unique();
 try{
  const runtimeInputs=cargoRuntimeInputsV1(environment);
  if(runtimeInputs===undefined)return unique();
  const cargoArguments=args.slice(boundary+1),selection=cargoSelectionV1(cargoArguments),graph=ports.graph??rustGraphV1(root);
  const reach=cargoReachV1(selection,graph,()=>rustCrateOfPathV1((isAbsolute(cwd)?relative(root,cwd):cwd).split("\\").join("/"),graph)?.crate);
  if(reach===undefined)return unique();
  const reader=ports.reader??createRustCargoSourceReaderV1(root,graph,ports.signal);
  const mounts=rustMountedRootsByCrateV1(graph,reach);
  const crates:(readonly [string,string])[]=[];
  for(const name of [...reach].sort()){
   ports.signal?.throwIfAborted();
   const own=graph.directories.get(name)!,hash=createHash("sha256");
   for(const directory of cargoFingerprintRootsV1(own,mounts.get(name)??[],graph))
    for await(const file of reader.files(directory))hash.update((directory===own?"":directory+"/")+file.name+"\0").update(file.digest).update("\n");
   crates.push([name,hash.digest("hex")]);
  }
  const workspaces:(readonly [string,string,string])[]=[],rootFiles:(readonly [string,string])[]=[];
  const paths=[...new Set([...reach].map(name=>graph.workspaces.get(name)).filter((path):path is string=>path!==undefined))].sort();
  for(const path of paths)workspaces.push([path,await reader.digest(path)??"absent",await reader.digest(join(dirname(path),"Cargo.lock"))??"absent"]);
  for(const name of CARGO_ROOT_FILES_V1){const digest=await reader.digest(name);if(digest!==undefined)rootFiles.push([name,digest]);}
  ports.signal?.throwIfAborted();
  const stamp=cargoEnvironmentStampV1(environment,runtimeInputs);
  return createHash("sha256").update(JSON.stringify({selection:{workspace:selection.workspace,packages:[...selection.packages].sort(),excluded:[...selection.excluded].sort()},command:cargoArguments,environment:stamp,rootFiles,workspaces,crates})).digest("hex");
 }catch{ports.signal?.throwIfAborted();return unique();}
}

/** 🧰️ Uses one Cargo graph for the exact fingerprint and the scheduler estimate. */
export async function planScheduledCargoV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,graph?:RustGraphV1|null){
 let current:RustGraphV1|null=null;
 try{if(graph!==null)current=graph??rustGraphV1(root);}catch{}
 const fingerprint=current===null?"unresolved:"+randomUUID():await cargoFingerprintV1(root,cwd,args,environment,{graph:current});
 return {fingerprint,...await scheduledCargoWorkV1(root,cwd,args,environment,{graph:current})};
}

/** 🌐️ Whether a command line is a machine-wide target of the scheduler policy (`repo-mcp:install`, which replaces the host's installed command). */
export function machineWideV1(args:readonly string[],policy:Pick<SchedulerPolicyV1,"machineWideTargets">=SCHEDULER_POLICY_V1):boolean{return machineWideIdentityV1(args,policy)!==undefined;}

/** 🏷️ The canonical machine-wide identity of a command line (`run repo-mcp:install`): the one release configuration these targets are fixed to names the same run as the bare target, so every spelling shares one lease. */
export function machineWideIdentityV1(args:readonly string[],policy:Pick<SchedulerPolicyV1,"machineWideTargets">=SCHEDULER_POLICY_V1):readonly [string,string]|undefined{const normalized=queueRequestArgumentsV1(args),target=normalized[1]??"";if(normalized[0]!=="run")return undefined;const bare=policy.machineWideTargets.find(row=>target===row||target===row+":release");return bare===undefined?undefined:["run",bare];}

/** 🔄️ What a waiter does when the machine-wide run it waited for has finished: it reuses the result only when the input digest the holder installed equals the current one; otherwise it runs again, and as the scheduler admits exactly one such run at a time under the one key, the other waiters join that run (and compare again when it finishes). */
export function machineWideFollowV1(installed:string|undefined,current:string):"reuse"|"rerun"{return installed!==undefined&&installed===current?"reuse":"rerun";}

/** 🔑️ The single-flight key of a job: the command line without presentation flags (language, agent, JSON, progress) plus the input fingerprint of the planned work, both hashed whole (SHA-256 over their JSON, never a truncated prefix, so two different fingerprints can never share a key), so whatever agent or launcher asks for the same build of the same inputs joins the one run. A machine-wide target (`machineWideTargets` of the scheduler policy, e.g. `repo-mcp:install`, which replaces the host's installed command) is keyed by its operation and target alone (`run repo-mcp:install`, whatever flags tune that run, e.g. `--parallel`): whatever the inputs, one run holds the machine-wide lease for the whole flow, compile included, and every later caller waits for it and reuses its result. */
export function scheduledKeyV1(args:readonly string[],fingerprint:string,policy:Pick<SchedulerPolicyV1,"machineWideTargets">=SCHEDULER_POLICY_V1):string{
 const normalized=queueRequestArgumentsV1(args),boundary=normalized.indexOf("--"),label=(boundary<0?normalized:normalized.slice(0,boundary)).slice(0,2).join(" ").slice(0,200),identity=machineWideIdentityV1(args,policy);
 return (identity?identity.join(" "):label)+"#"+createHash("sha256").update(JSON.stringify(identity?[identity]:[normalized,fingerprint])).digest("hex");
}

/** 🚦 The serial lane of a run identity: `serialLanePrefix` plus the hash of the command line without presentation flags and without the input fingerprint (a machine-wide target by its operation and target alone). Identical requests share the key of `scheduledKeyV1` and join one run; a request of the same identity whose inputs changed has another key and queues behind the in-flight run in this lane of capacity one, so one identity never runs twice at once and edits landed after the first snapshot still run afterwards.
 * @see ../../🗓️scheduler/🧬️schema/🔣️.json serialLanePrefix */
export function scheduledSerialLaneV1(args:readonly string[],policy:Pick<SchedulerPolicyV1,"machineWideTargets"|"serialLanePrefix">=SCHEDULER_POLICY_V1):string{
 const identity=machineWideIdentityV1(args,policy),normalized=queueRequestArgumentsV1(args);
 return policy.serialLanePrefix+createHash("sha256").update(JSON.stringify(identity??normalized)).digest("hex");
}

const capacityRunHeadV1=(args:readonly string[]):readonly string[]|undefined=>{
 if(args[0]!=="capacity"||args[1]!=="run")return undefined;
 const boundary=args.indexOf("--");
 return args.slice(2,boundary<0?undefined:boundary);
};
const capacityRunFlagV1=(head:readonly string[],name:string):string|undefined=>{
 for(let i=0;i<head.length;i++){
  const arg=head[i]!;
  if(arg===name)return head[i+1];
  if(arg.startsWith(name+"="))return arg.slice(name.length+1);
 }
 return undefined;
};

/** 🎟️ The explicit reservation of a plain capacity run, excluding unit-sized runs whose host grant may be larger. */
export function explicitCapacityMemoryV1(args:readonly string[]):number|undefined{
 const head=capacityRunHeadV1(args);
 if(head===undefined||capacityRunFlagV1(head,"--unit")!==undefined)return undefined;
 const memory=Number(capacityRunFlagV1(head,"--memory"));
 return Number.isSafeInteger(memory)&&memory>0?memory:undefined;
}

/** 🏔️ The memory floor of a unit-sized capacity run (`--unit=<crate>|<target>|<final|library>`): the larger of the unit grant of the compile-memory policy and the explicit `--memory`, as the Rust gate sizes it; `undefined` for a run without a valid unit.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🦀️.rs */
export function unitCapacityFloorV1(args:readonly string[]):number|undefined{
 const head=capacityRunHeadV1(args),spec=head===undefined?undefined:capacityRunFlagV1(head,"--unit");
 const [crate,target,kind,...rest]=spec?.split("|")??[];
 if(head===undefined||!crate||!target||rest.length>0||kind!=="final"&&kind!=="library")return undefined;
 const memory=Number(capacityRunFlagV1(head,"--memory")),asked=Number.isSafeInteger(memory)&&memory>0?memory:0;
 return Math.max(asked,unitGrantMegabytesV1(UNIT_CEILING_POLICY_V1,{crate,target,final:kind==="final"}));
}

/** 📏️ Uses an explicit capacity reservation (the `--memory` of the arguments, else the memory the prepared run was sized to) as its scheduler forecast; a unit-sized run raises the floor of its learned forecast to the unit grant and keeps the larger measured limit; other invocations retain their learned forecast. */
export async function scheduledInvocationEstimateV1<T extends Readonly<{class:string;floorMegabytes:number;limitMegabytes:number}>>(args:readonly string[],fallback:()=>Promise<T>,sizedMegabytes?:number):Promise<T|Readonly<{class:string;floorMegabytes:number;limitMegabytes:number}>>{
 const unit=unitCapacityFloorV1(args);
 if(unit!==undefined){
  const learned=await fallback(),floor=Math.max(unit,sizedMegabytes??0);
  return{...learned,floorMegabytes:floor,limitMegabytes:Math.max(floor,learned.limitMegabytes)};
 }
 const memory=explicitCapacityMemoryV1(args)??sizedMegabytes;
 return memory===undefined?fallback():{class:"capacity:explicit",floorMegabytes:memory,limitMegabytes:memory};
}

/** 🖥️ Classifies only an explicit interactive capacity service as a service before scheduler admission. */
export function scheduledInvocationClassV1(args:readonly string[]):JobRequestV1["class"]{
 if(args[0]!=="capacity"||args[1]!=="run")return "compile";
 const boundary=args.indexOf("--"),head=args.slice(2,boundary<0?undefined:boundary);
 for(let i=0;i<head.length;i++){
  const arg=head[i]!,value=arg==="--operation"?head[i+1]:arg.startsWith("--operation=")?arg.slice(12):undefined;
  if(value!==undefined)return value==="interactive-service"?"service":"compile";
 }
 return "compile";
}

type InvocationWorkContextV1=Pick<ScheduledContextV1,"jobId"|"signal"|"progress">&Partial<Pick<ScheduledContextV1,"ticket"|"parts">>;
/** 🧩️ What the work of a merged job answers: the exit of every part by ticket. */
export type InvocationWorkResultV1=void|Readonly<{parts?:ScheduledResultV1["parts"];code?:number;output?:string}>;

/** 🚧 The typed refusal of a machine-wide follower whose inputs changed at the end of every run it waited for, `maximumFollowerReruns` times (scheduler policy): it neither waits nor re-runs forever. */
export class FollowerRerunsExhaustedV1 extends Error{readonly code="follower-reruns-exhausted";}

/** 🗓️ Runs one heavy invocation through the host-wide scheduler: dedupe by key, merge by `merge.group` into a queued job (the work then serves every part and answers per ticket), fair order by agent, admission by the learned estimate, cancellation by signal; nested calls of a running job run inside it (with only their own part). */
export async function runScheduledInvocationV1(options:Readonly<{args:readonly string[];fingerprint:string|(()=>string);workspace:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;write:(line:string)=>void;work:(context:InvocationWorkContextV1)=>Promise<InvocationWorkResultV1>;onAttached?:()=>void;store?:SchedulerStoreV1;depth?:number;followerReruns?:number;privateOutput?:true;merge?:JobMergeV1;class?:JobRequestV1["class"];estimate?:Readonly<{class:string;floorMegabytes:number;limitMegabytes:number}>}>):Promise<{exit:string;shared:boolean;jobId?:string;ticket?:string;code?:number;output?:string}>{
 return profilePhaseV1("scheduler.admission",async()=>{
  const{args,environment,write}=options;
  if(environment[SCHEDULED_JOB_V1]!==undefined){await profilePhaseV1("scheduler.execution",()=>options.work({jobId:environment[SCHEDULED_JOB_V1]!,signal:options.signal??new AbortController().signal,progress:()=>undefined}));return{exit:"ok",shared:false};}
  const language=resolveLanguageV1(["en","de"] as const,args,environment).language,session=currentAgentSessionV1({environment}),store=options.store??openHostSchedulerStoreV1(environment,Date.now,wait=>write(wait.line[language]));
  const className=args[0]==="inputs"?"phase:plan":"phase:compile",estimate=options.estimate??await scheduledInvocationEstimateV1(args,()=>scheduledEstimateV1(className,512,environment));
  const id=randomUUID(),current=():string=>typeof options.fingerprint==="function"?options.fingerprint():options.fingerprint,started=current(),key=scheduledKeyV1(args,started),wide=machineWideV1(args);
  const request:JobRequestV1={id,agent:session.agent.id,workspace:options.workspace,class:options.class??scheduledInvocationClassV1(args),priority:"agent",depth:options.depth??0,key:options.privateOutput?key+"/"+id:key,...options.privateOutput||options.merge!==undefined?{}:{lane:scheduledSerialLaneV1(args)},weight:Math.max(1,Math.round(session.budget.weight)),estimate,...options.merge===undefined?{}:{merge:options.merge}};
  let joined=false;
  const log=taskLogPathV1(options.workspace,request.key),follow=followTaskLogV1(log,store.policy.taskLogTailLines,environment),replay=(lines:readonly string[]):void=>{for(const line of lines)write(line);};
  const outcome=await runScheduledV1(store,request,async(context):Promise<ScheduledResultV1>=>{
   const previous=environment[SCHEDULED_JOB_V1];environment[SCHEDULED_JOB_V1]=context.jobId;
   try{openTaskLogV1(log,environment);if(wide)writeFileSync(log+".installed",started);const answer=await profilePhaseV1("scheduler.execution",()=>options.work(context));return{exit:"ok",...answer?.parts===undefined?{}:{parts:answer.parts},...answer?.code===undefined?{}:{code:answer.code},...answer?.output===undefined?{}:{output:answer.output}};}
   catch(error){if(context.signal.aborted)return{exit:"cancelled"};try{appendTaskLogV1(log,error instanceof Error?error.stack??error.message:String(error));}catch{}throw error;}
   finally{if(previous===undefined)delete environment[SCHEDULED_JOB_V1];else environment[SCHEDULED_JOB_V1]=previous;}
  },{codeOf:error=>staleImplementationOfV1(error)===undefined?undefined:formatStampProtocolV1().exitCode,...options.signal?{signal:options.signal}:{},...options.onAttached?{onAttached:options.onAttached}:{},onMerged:()=>write(schedulerTextV1(language,"merged")),onSplit:()=>write(schedulerTextV1(language,"split")),onQueued:position=>write(schedulerTextV1(language,"queuedAt",{position})),onWatching:progress=>{if(!joined){joined=true;write(schedulerTextV1(language,"joined"));write(schedulerTextV1(language,"sharedLog",{path:log}));}if(progress!==undefined)write(schedulerTextV1(language,"watchProgress",progress));},onWatchPoll:()=>replay(follow.read()),onResubmitted:attempt=>{follow.reset();write(schedulerTextV1(language,"resubmitted",{attempt,max:store.policy.maxResubmits}));}});
  if(outcome.shared&&outcome.exit!=="cancelled"){replay(follow.flush());if(outcome.exit==="failed"&&outcome.code===formatStampProtocolV1().exitCode){write(schedulerTextV1(language,"leaderReadmitted"));throw staleImplementationV1(schedulerTextV1("en","leaderReadmitted")+" | "+schedulerTextV1("de","leaderReadmitted"));}if(outcome.exit==="failed"){write(schedulerTextV1(language,"sharedLogFailed",{lines:store.policy.taskLogTailLines,path:log}));write(follow.tail());}}
  if(wide&&outcome.shared&&outcome.exit==="ok"){const installed=existsSync(log+".installed")?readFileSync(log+".installed","utf8"):undefined;if(machineWideFollowV1(installed,current())==="rerun"){const used=options.followerReruns??0,max=store.policy.maximumFollowerReruns;if(used>=max)throw new FollowerRerunsExhaustedV1(schedulerTextV1("en","followerRerunsExhausted",{max})+" | "+schedulerTextV1("de","followerRerunsExhausted",{max}));write(schedulerTextV1(language,"inputsChanged"));return runScheduledInvocationV1({...options,followerReruns:used+1});}}
  return{exit:outcome.exit,shared:outcome.shared,jobId:outcome.jobId,ticket:outcome.ticket,...outcome.code===undefined?{}:{code:outcome.code},...outcome.output===undefined?{}:{output:outcome.output}};
 });
}

/** 🔁️ Whether a failed run is tried again: only while attempts are left and only when the inputs of the work changed since the failed run began (the failure may come from another agent's edit that was in flight); an unchanged fingerprint is a real failure and ends the run at once. */
export function breakRetryV1(policy:Pick<SchedulerPolicyV1,"breakRetries">,state:Readonly<{attempt:number;failed:string;current:string}>):"retry"|"fail"{
 return state.attempt<policy.breakRetries&&state.failed!==state.current?"retry":"fail";
}

/** 🔁️ Runs a plan through the scheduler and, when the run fails (the error of the work is rethrown as it is) because inputs changed meanwhile, waits `policy.breakDelayMs` (cancellable) and runs the freshly planned work again, at most `policy.breakRetries` times, instead of failing through another agent's in-flight break; a cancelled run or a failure with unchanged inputs ends at once. */
export async function runThroughBreaksV1<Plan>(options:Readonly<{policy:Pick<SchedulerPolicyV1,"breakRetries"|"breakDelayMs">;first:Plan;fingerprintOf:(plan:Plan)=>string;replan:()=>Promise<Plan>;run:(plan:Plan)=>Promise<Readonly<{exit:string;shared:boolean}>>;language:SchedulerLanguageV1;write:(line:string)=>void;signal?:AbortSignal;sleep?:(milliseconds:number)=>Promise<void>}>):Promise<Readonly<{exit:string;shared:boolean;plan:Plan;attempts:number}>>{
 const sleep=options.sleep??((milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds)));
 let plan=options.first,attempt=0;const cancelled=():boolean=>options.signal?.aborted===true;
 for(;;){
  let failure:{error:unknown}|undefined;
  const outcome=await options.run(plan).catch((error:unknown)=>{failure={error};return{exit:"failed",shared:false};});
  const settle=():Readonly<{exit:string;shared:boolean;plan:Plan;attempts:number}>=>{if(failure!==undefined)throw failure.error;return{...outcome,plan,attempts:attempt};};
  if(outcome.exit==="ok"||outcome.exit==="cancelled"||cancelled()||attempt>=options.policy.breakRetries)return settle();
  const stale=failure===undefined?undefined:staleImplementationOfV1(failure.error);
  if(stale?.origin==="load"||stale?.dependencyReadmission===true)return settle();
  const next=await options.replan().catch(()=>undefined);
  if(next===undefined||breakRetryV1(options.policy,{attempt,failed:options.fingerprintOf(plan),current:options.fingerprintOf(next)})==="fail")return settle();
  attempt++;options.write(schedulerTextV1(options.language,"breakRetry",{seconds:Math.round(options.policy.breakDelayMs/1000),attempt,max:options.policy.breakRetries}));
  await sleep(options.policy.breakDelayMs);
  if(cancelled())return settle();
  plan=next;
 }
}

/** 🚪️ The exit code of a command that ran as the shared job of a single flight. */
export class SharedCommandExitV1 extends Error{
 readonly code:number;
 constructor(code:number){super("exit "+code);this.code=code;}
}

/** 🛫️ Uses a short host reservation for the working-directory fingerprint before submitting the exact single-flight key. A nested request reuses its scheduler job. */
export async function runSingleFlightCommandV1(options:Readonly<{args:readonly string[];cwd:string;environment:NodeJS.ProcessEnv;write:(line:string)=>void;run:(context:InvocationWorkContextV1)=>Promise<number>;signal?:AbortSignal;onAttached?:()=>void;store?:SchedulerStoreV1;estimate?:JobRequestV1["estimate"];fingerprint?:typeof commandFingerprintV1;fingerprintCapacity?:typeof import("../../🌡️host-capacity/🟦️.ts").withCommandFingerprintCapacityV1}>):Promise<number>{
 const {args,cwd,environment,write,signal}=options;
 if(signal?.aborted)return 130;
 try{
  const inherited=environment[SCHEDULED_JOB_V1];
  if(inherited!==undefined)return await options.run({jobId:inherited,signal:signal??new AbortController().signal,progress:()=>undefined});
  const policy=options.store?.policy??SCHEDULER_POLICY_V1,asked=explicitCapacityMemoryV1(args)??options.estimate?.floorMegabytes;
  const megabytes=Math.min(policy.fingerprintMegabytes,Math.max(1,asked??policy.fingerprintMegabytes));
  const fingerprintEntries=Math.max(1,Math.floor(policy.fingerprintEntries*megabytes/policy.fingerprintMegabytes));
  const admit=options.fingerprintCapacity??(await import("../../🌡️host-capacity/🟦️.ts")).withCommandFingerprintCapacityV1;
  const observed=await admit({environment,megabytes,write,...signal?{signal}:{}},
   admitted=> (options.fingerprint??commandFingerprintV1)(cwd,{...policy,fingerprintEntries},admitted));
  if(signal?.aborted)return 130;
  const fingerprint=observed??"unresolved:"+randomUUID();
  const outcome=await runScheduledInvocationV1({args,fingerprint,workspace:cwd,environment,write,...options.store?{store:options.store}:{},
   work:async context=>{const code=await options.run(context);if(code!==0)throw new SharedCommandExitV1(code);},
   ...signal?{signal}:{},...options.onAttached?{onAttached:options.onAttached}:{},...options.estimate?{estimate:options.estimate}:{}});
  if(outcome.shared&&outcome.exit==="failed")write(schedulerTextV1(resolveLanguageV1(["en","de"] as const,args,environment).language,"sharedFailed"));
  return outcome.exit==="ok"?0:outcome.exit==="cancelled"?130:1;
 }catch(error){
  if(signal?.aborted)return 130;
  if(error instanceof SharedCommandExitV1)return error.code;
  throw error;
 }
}
