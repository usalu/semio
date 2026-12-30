import {createHash} from "node:crypto";
import {pinScopeV1} from "../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {partitionGroupDigestV1,partitionRootOfV1,readPartitionPinV1,type PartitionGroupV1} from "../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {repositoryCommandKernelKeyV1} from "../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import {readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {dirname,join,relative,resolve,sep} from "node:path";
import {guardPlanVerdictV1} from "./🏁️verdict/🟦️.ts";
import {requestPerTargetPlansV1} from "./🎯️per-target/🟦️.ts";
import {progressOutputV1} from "./🪵️progress/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {buildInvocationGraphSelectionV1} from "../../🕸️graph/🚪️admission/🟦️.ts";
import type {BuildGraphV1} from "../../🕸️graph/📋️model/🟦️.ts";
import residentSchema from "../../🏡️resident/🧬️schema/🔣️.json" with {type:"json"};
import residentInputs from "../../📥️inputs/⌨️command/🏡️resident/🧬️schema/🔣️.json" with {type:"json"};
import scopeSchema from "../../🧭️selection/🎯️scope/🧬️schema/🔣️.json" with {type:"json"};
import {BUILD_TEXTS_V1,refuseBuildV1} from "../../📖️texts/🟦️.ts";
import {settleHostImplementationV1,type SettledRecordV1} from "../🕰️settled/🟦️.ts";
import type {ConsentProbeV1} from "../../🏡️resident/🔐️consent/🟨️.mjs";
import {textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {parseBuildInvocationV1,resolveBuildInvocationV1,buildInvocationRequestsHelpV1} from "../🟦️.ts";

export {PLANNED_COMMANDS_V1}from"../../🌡️host-capacity/🎯️planned-commands/🟦️.ts";
import {PLANNED_COMMANDS_V1} from "../../🌡️host-capacity/🎯️planned-commands/🟦️.ts";

/** 🪢️ The environment variable that hands the verified reply of the service to the process that executes the invocation. */
export const PLAN_HANDOFF_V1="SEMIO_BUILD_PLAN_REPLY";

/** 📨️ What one invocation asks the host service for. */
export type InvocationPlanRequestV1=Readonly<{arguments:readonly string[];tool:string;buildMode?:string;graphPolicy?:"fresh"|"current";targets:readonly string[]}>;

/** 📋️ The plan of the service as the invocation consumes it. */
export type ScopedPlanV1=Readonly<{version:1;scope:Readonly<{version:1;targets:readonly {project:string;target:string}[];includeToolClosure:boolean}>;projects:readonly string[];tasks:readonly {project:string;target:string}[];edges:readonly {from:{project:string;target:string};to:{project:string;target:string}}[];projectsRead:number}>;

/** 🧾️ The reply of the service, verified. */
export type InvocationPlanV1=Readonly<{keys:Readonly<Record<string,string>>;revision:string;manifest?:string;pin?:Readonly<{version:1;revision:string;holder:string;expiresMs:number}>;scoped:ScopedPlanV1;stale:readonly string[];cacheHits:number;handoff:Readonly<{path:string;hash:string;size:number}>;generationKey:string;selectedInputsSlice?:string}>;

/** 🔗️ The reply on the wire of the service. */
type PlanReplyV1={revision:string;manifest?:string;pin?:InvocationPlanV1["pin"];plan:{tasks:readonly {id:string;dependsOn:readonly string[];stale:boolean;key?:string|null}[]};slice?:{hash:string;size:number};cacheHits:number};

const ref=(id:string)=>{const split=id.lastIndexOf(":");return{project:id.slice(0,split),target:id.slice(split+1)};};

/** 🔎️ Decides from the resolved arguments whether the host service plans this invocation, and what it is asked: nothing for help, native recovery, dashboard launches or commands that plan no task graph. */
export async function invocationPlanRequestV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv):Promise<InvocationPlanRequestV1|undefined>{
 if(environment.SEMIO_BUILD_REUSE_GRAPH==="true"||environment[PLAN_HANDOFF_V1]!==undefined)return undefined;
 const selected=parseBuildInvocationV1(args,environment);
 if(!PLANNED_COMMANDS_V1.includes(selected.args[0]??"")||buildInvocationRequestsHelpV1(selected.args))return undefined;
 if(selected.args[0]==="run"&&selected.args[1]?.startsWith("@semio-tech/repo-dashboard-rs:"))return undefined;
 const {args:resolved,env:{SEMIO_BUILD_MODE:buildMode}}=resolveBuildInvocationV1(root,selected.args,environment);
 const {readNativeRepoRecoveryPlanV1}=await import("../../🚀️bootstrap/⌨️cli/🟦️.ts");
 if(readNativeRepoRecoveryPlanV1(root,resolved))return undefined;
 const selection=buildInvocationGraphSelectionV1(resolved);
 const roots=selection.kind==="closure"?selection.roots:selection.kind==="tasks"?selection.tasks:undefined;
 const targets=roots?.map(({project,target})=>project+":"+target)??["*:*"];
 return Object.freeze({arguments:resolved,tool:selected.tool,...buildMode===undefined?{}:{buildMode},...selected.graphPolicy?{graphPolicy:selected.graphPolicy}:{},targets});
}

const revisionLibraryV1=fileURLToPath(new URL("../../",import.meta.url)),revisionSkippedV1=new Set(["🧪️tests","📖️texts"]),revisionFileV1=/\.(?:ts|mjs|json)$/u,revisionImportV1=/(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)(["'])(\.{1,2}\/[^"'\n]+)\1/gu;

/** 📂️ The files of the service code, relative to the build library, in policy order: the files `HostPolicy.serviceRevisionFiles` names, then the modules of every named folder (the host capacity rules the service decides with) that the named files import, directly or through each other, in UTF-8 byte order. A name ending in `/` is only the boundary of that closure: a module of the folder that no service file imports (the disk recovery, the admission command, the cargo grant, a warden entry point) is not service code, so an edit of it never replaces the service, while a module the service gains an import of is part of the identity without a hand-kept list. Tests and texts folders never count; a file or folder that cannot be read stands for no file. `also` adds names under the same rules.
 * @see ../../🏡️resident/🧪️tests/🔖️revision/🟦️.ts */
export function hostServiceRevisionPathsV1(library:string=revisionLibraryV1,also:readonly string[]=[]):readonly string[]{
 const names=[...residentSchema.definitions.HostPolicy.const.serviceRevisionFiles as string[],...also],files=names.filter(path=>!path.endsWith("/")),bounds=names.filter(path=>path.endsWith("/")).map(path=>resolve(library,path)+sep);
 const inside=(path:string):boolean=>bounds.some(bound=>path.startsWith(bound))&&!path.split(sep).some(part=>revisionSkippedV1.has(part))&&revisionFileV1.test(path);
 const importsOf=(path:string):string[]=>{let text:string;try{text=readFileSync(path,"utf8");}catch{return[];}return/\.(?:ts|mjs)$/u.test(path)?[...text.matchAll(revisionImportV1)].map(match=>resolve(dirname(path),match[2]!)):[];};
 const stack=files.flatMap(path=>importsOf(resolve(library,path))),found=new Set<string>();
 while(stack.length>0){
  const path=stack.pop()!;
  if(found.has(path)||!inside(path))continue;
  try{if(!statSync(path).isFile())continue;}catch{continue;}
  found.add(path);stack.push(...importsOf(path));
 }
 const listed=new Set(files),closure=[...found].map(path=>relative(library,path).split(sep).join("/")).filter(path=>!listed.has(path)).sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right)));
 return Object.freeze([...files,...closure]);
}

/** 🔖️ The digest of the code the host service runs on (the files of `hostServiceRevisionPathsV1`): a service started on older code of these files is another implementation than a client on the current code, so it is replaced and retires, instead of a service that has run since the night holding the budget of its old rules. A file that cannot be read counts as absent. */
export function hostServiceRevisionV1(library:string=revisionLibraryV1):string{
 const hash=createHash("sha256");
 for(const path of hostServiceRevisionPathsV1(library)){hash.update(path+"\0");try{hash.update(readFileSync(join(library,path)));}catch{hash.update("absent");}}
 return hash.digest("hex");
}

/** 🔐️ Verifies the pinned partition, its door and required utility before naming the host. */
export function pinnedHostIdentityV1(group:PartitionGroupV1,door:string|undefined,digest:string|undefined,utility:string):string{
 const actual=partitionGroupDigestV1(group);
 if(!digest||actual!==digest)throw Error("The sealed host partition digest disagrees");
 if(!door||group.door.digest!==door)throw Error("The sealed host door digest disagrees");
 if(!group.kernels.some(row=>row.entry===utility))throw Error("The sealed host utility is unavailable");
 return actual;
}

/** 🏷️ The identity of the implementation the host service must run: the verified pinned partition digest, else the sealed door or this root with its seal and the revision of the service code (`hostServiceRevisionV1`), so a promoted or edited implementation starts its own service and the old one retires. */
export function hostImplementationV1(root:string,environment:NodeJS.ProcessEnv,revision:()=>string=hostServiceRevisionV1):string{
 const token=environment.SEMIO_SEALED_PARTITION_PIN;
 if(token){
  if(pinScopeV1(environment)!=="inherit")throw Error("An owned sealed host partition is required");
  const group=readPartitionPinV1(partitionRootOfV1(root,environment),token);
  if(!group)throw Error("The sealed host partition pin is unavailable");
  const utility=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../⌨️command/🧰️utility/🟦️.ts",import.meta.url)));
  return pinnedHostIdentityV1(group,environment.SEMIO_SEALED_DOOR_DIGEST,environment.SEMIO_SEALED_PARTITION_DIGEST,utility);
 }
 const sealed=environment.SEMIO_SEALED_DOOR_DIGEST;
 return sealed&&/^[0-9a-f]{64}$/u.test(sealed)?sealed:createHash("sha256").update("live\0"+root+"\0"+(environment.SEMIO_REPO_SEAL??"")+"\0"+revision()).digest("hex");
}

/** 🗓️ The implementation a live client asks for: the one a service of this checkout already runs while the service files are still being edited (see `settleHostImplementationV1`), else `wanted`; the record lives next to the descriptors of the service in the runtime directory and is best effort (any failure asks for `wanted`). A pinned partition or sealed door is never deferred.
 * @see ../🕰️settled/🧪️tests/🟦️.ts */
export async function settledHostImplementationV1(root:string,environment:NodeJS.ProcessEnv,wanted:string,now:number=Date.now()):Promise<string>{
 if(wanted===environment.SEMIO_SEALED_PARTITION_DIGEST||wanted===environment.SEMIO_SEALED_DOOR_DIGEST)return wanted;
 try{
  const resident=await import("../../🏡️resident/🟨️.mjs"),file=join(resident.hostEndpointsV1(wanted,environment).directory,"settled-"+createHash("sha256").update(root).digest("hex").slice(0,12)+".json");
  let record:SettledRecordV1|undefined;try{record=JSON.parse(readFileSync(file,"utf8"));}catch{}
  const moved=record!==undefined&&record.settled!==wanted;
  const editedAt=moved?Math.max(0,...hostServiceRevisionPathsV1().map(path=>{try{return statSync(join(revisionLibraryV1,path)).mtimeMs;}catch{return 0;}})):0;
  const answers=moved&&await resident.requestHostStatusV1({implementation:record!.settled,environment}).then(status=>status!==undefined,()=>false);
  const policy=residentSchema.definitions.HostPolicy.const.reload,runtime=resident.hostEndpointsV1(wanted,environment,undefined,undefined,root),live=resident.liveGenerationsV1({directory:runtime.directory,identity:runtime.identity}).map((row:{implementation:string})=>row.implementation),settled=settleHostImplementationV1({wanted,record,now,editedAt,answers:answers===true,quietMilliseconds:policy.quietMilliseconds,maximumDeferralMilliseconds:policy.maximumDeferralMilliseconds,generations:{live,maximum:policy.maximumGenerations,maximumMilliseconds:policy.generationDeferralMilliseconds}});
  if(JSON.stringify(settled.record)!==JSON.stringify(record)){const temporary=file+"."+process.pid+".tmp";writeFileSync(temporary,JSON.stringify(settled.record));renameSync(temporary,file);}
  return settled.implementation;
 }catch{return wanted;}
}

/** 🧮️ Reads the tasks of a reply as the scoped plan of its closure: unique tasks, the unique edges between them and the projects they belong to; refuses a task that depends on a task outside the plan and names the violated rule, path and counts when the plan breaks the closed schema. */
export function scopedPlanOfReplyV1(request:InvocationPlanRequestV1,tasks:PlanReplyV1["plan"]["tasks"]):ScopedPlanV1{
 const known=new Set(tasks.map(task=>task.id)),ids=[...known],projects=new Set<string>(),seen=new Set<string>(),edges:{from:{project:string;target:string};to:{project:string;target:string}}[]=[];
 for(const task of tasks){
  projects.add(ref(task.id).project);
  for(const dependency of task.dependsOn){
   if(!known.has(dependency))throw refuseBuildV1("invalid","invocation.plan-task-depends-outside-the-plan",{id:String(task.id),dependency:String(dependency)});
   const key=task.id+"\0"+dependency;if(seen.has(key))continue;seen.add(key);edges.push({from:ref(task.id),to:ref(dependency)});
  }
 }
 const named=[...new Set(request.targets.filter(target=>target!=="*:*"))],needed=new Set(edges.map(edge=>edge.to.project+":"+edge.to.target)),roots=ids.filter(id=>!needed.has(id)),plan:ScopedPlanV1={version:1,scope:{version:1,targets:(named.length?named:roots.length?roots:ids).map(ref),includeToolClosure:true},projects:[...projects].sort(),tasks:ids.map(ref),edges,projectsRead:projects.size};
 const violations=validateJsonSchemaSubset({...scopeSchema,$ref:"#/definitions/ScopedPlan"},plan,scopeSchema);
 if(violations.length){throw refuseBuildV1("refused","graph.plan-not-closed",{detail:violations.slice(0,4).map(rule=>rule.slice(0,300)).join("; "),tasks:String(ids.length),edges:String(edges.length),projects:String(projects.size),targets:String(plan.scope.targets.length)});}
 return plan;
}

/** 🧮️ The count of consecutive hand-overs without progress after one more hand-over, or `undefined` when the client gives up: an ask that observed original work (a slice frame with `observed`) resets the count, so a read that keeps progressing is asked again as long as it progresses however often the services that carry it end; only `maximum` hand-overs in a row without any progress end it.
 * @see ../../🏡️resident/🧪️tests/🤝️handover/🔣️.json */
export const stalledHandoversAfterV1=({stalled,progressed,maximum}:Readonly<{stalled:number;progressed:boolean;maximum:number}>):number|undefined=>progressed?0:stalled>=maximum?undefined:stalled+1;

/** 🚨️ A failed plan request as a localized refusal of the build catalog, so the command line reports it in the language it resolved and ends with a failing exit status: the service refusal carries its text in the language of the request, a service that could not answer names its reason; a graph read the fleet did not serve in time (`unserved`, retry later) keeps its own class and so ends with exit status 75, a service that macOS keeps from reading the checkout (`consent`) ends with exit status 4; any other failure is kept as it is. */
export function refusalOfPlanV1(error:unknown,language:string,resident:Readonly<{PlanRefusedErrorV1:new(...rest:never[])=>Error;HostUnavailableErrorV1:new(...rest:never[])=>Error}>):unknown{
 if(error instanceof resident.PlanRefusedErrorV1){const refusal=error as Error&{message_:Readonly<Record<string,string>>};return refuseBuildV1(((error as Error&{code?:string;retry?:string}).code==="unserved"?"unserved":(error as Error&{code?:string}).code==="consent"?"consent":"refused"),"graph.plan-refused",{text:refusal.message_[language]??refusal.message},{cause:error});}
 if(error instanceof resident.HostUnavailableErrorV1)return refuseBuildV1("failed","graph.host-unavailable",{reason:(error as Error&{notice(language:string):string}).notice(language)},{cause:error});
 return error;
}

const SEALED_DIGEST_V1=/^[0-9a-f]{64}$/u;

/** 🤝️ What a client does when the service it asks for is not the one it started with: the original implementation is started as asked; a successor of a live tree is started by the same command, which runs the current files and so the successor itself; a successor of a sealed door cannot be started by a client that runs the old seal, so the client joins it instead: it waits as for a service another client started (the lock and the start rows serialise the starters, and a client of the new seal starts it), for `graceMilliseconds` or as long as a start row of the successor names a living process, and then reports the service as lost so the start is tried again, never a refusal for a race.
 * @see ../../🏡️resident/🧪️tests/🤝️handover/📡️follow.json, ../../🏡️resident/🧾️exit-log/🟨️.mjs `startingServiceV1` */
export function successorSpawnV1({original,sealed,spawn,starting,graceMilliseconds,now=Date.now}:Readonly<{original:string;sealed:boolean;spawn:(options:any)=>any;starting:(directory:string,tag:string,options:{maximumAge:number})=>{alive:()=>boolean}|undefined;graceMilliseconds:number;now?:()=>number}>):(options:{implementation:string;runtime?:{directory:string;tag:string};[key:string]:unknown})=>any{
 return options=>{
  if(options.implementation===original||!sealed)return spawn(options);
  const began=now(),runtime=options.runtime;
  return{alive:()=>now()-began<graceMilliseconds||(runtime!==undefined&&starting(runtime.directory,runtime.tag,{maximumAge:2*graceMilliseconds})?.alive()===true)};
 };
}

/** 🚦 A foreground run is interactive (1) and is served before agent (5) and background (8) slice reads; the graph background marker lowers it. */
export const planPriorityV1=(environment:NodeJS.ProcessEnv):number=>environment.SEMIO_GRAPH_BACKGROUND==="1"?8:1;

/** 🛰️ Asks the host service for the plan of one invocation: first probes the checkout (a machine without the macOS file access consent ends here with the typed refusal `consent`, exit status 4, before a service is started or asked), starts the service when none runs (a service that is denied after all is retired and replaced once by a service under the access of the caller, when the caller can read the checkout itself; a second denial is exit status 4 only when the caller cannot read the checkout either, otherwise the failure `graph.service-denied` that carries the place, route, pid and parent of the service), reports its progress and withdraws the request when the signal aborts. */
async function requestInvocationPlanInnerV1(options:Readonly<{root:string;request:InvocationPlanRequestV1;environment:NodeJS.ProcessEnv;agent:string;signal?:AbortSignal;write:(line:string)=>void}>&{ports?:Readonly<{gateConsentBlockedV1?:(root:string,options:{door:"cli";environment:NodeJS.ProcessEnv})=>Promise<{fault?:unknown}>;requestPlanV1?:(options:any)=>Promise<any>;spawnHostServiceV1?:(options:any)=>any;probeConsentV1?:(root:string)=>Promise<ConsentProbeV1>;retireHostServiceV1?:(options:{implementation:string;root?:string;environment:NodeJS.ProcessEnv;only?:number;signal?:AbortSignal})=>Promise<unknown>;lastAccessDenialV1?:(options:{implementation:string;root?:string;environment:NodeJS.ProcessEnv;since?:number})=>Readonly<{route?:string;place?:string}>|undefined;rememberLaunchdRefusalV1?:(root:string,options:{place:string})=>void;restartOwnerV1?:(options:{implementation:string;root?:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal},owned:()=>Promise<any>,joined:()=>Promise<any>)=>Promise<any>;writeAccessReceiptV1?:(directory:string,receipt:any)=>void;invalidateLauncherMarkerV1?:(root:string)=>void}>}):Promise<InvocationPlanV1>{
 const{root:sourceRoot,request,environment,agent,signal,write}=options,resident=await import("../../🏡️resident/🟨️.mjs"),ask=options.ports?.requestPlanV1??resident.requestPlanV1,spawn=options.ports?.spawnHostServiceV1??resident.spawnHostServiceV1;
 const snapshotPorts=await import("../../📸️snapshot/📌️read/🟦️.ts"),binding=await snapshotPorts.snapshotPlanRootsV1(environment,sourceRoot),{root}=binding;
 const language=resolveLanguageV1(["en","de"] as const,request.arguments,environment).language,implementation=options.ports?.requestPlanV1===undefined?await settledHostImplementationV1(root,environment,hostImplementationV1(root,environment)):hostImplementationV1(root,environment),script=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts");
 const probeOf=options.ports?.probeConsentV1??resident.probeConsentV1,launcherSha=():Record<string,string>=>{const identity=resident.consentIdentityV1(),sha=identity&&resident.launcherDigestV1(identity.path);return sha?{launcherSha256:sha}:{};};
 const retire=options.ports?.retireHostServiceV1??(options.ports?.requestPlanV1===undefined?resident.retireHostServiceV1:async()=>undefined),restart=options.ports?.restartOwnerV1??(options.ports?.requestPlanV1===undefined?resident.withRestartOwnerV1:(_:unknown,owned:()=>Promise<any>)=>owned());
 const began=Date.now()-5000,probe=await probeOf(root);
 if(probe.state!=="unprotected")try{(options.ports?.writeAccessReceiptV1??resident.writeAccessReceiptV1)(resident.accessDirectoryV1(root),{version:1,role:"client",pid:process.pid,state:probe.state,root,folder:probe.folder,identity:resident.consentIdentityV1()?.path??"",at:Date.now(),...launcherSha()});}catch{}
 if(probe.state==="denied"||probe.state==="waiting"){const fields={folder:probe.folder,root,identity:resident.consentIdentityV1()?.path??"repo"};throw probe.state==="denied"?refuseBuildV1("consent","graph.consent-denied",{...fields,place:(probe as {place?:string}).place??root}):refuseBuildV1("consent","graph.consent-waiting",fields);}
 if(probe.state==="ok"){
  const gate=await(options.ports?.gateConsentBlockedV1??(options.ports?.requestPlanV1===undefined?resident.gateConsentBlockedV1:async()=>({fault:undefined})))(root,{door:"cli",environment});
  if(gate.fault!==undefined){
   const fault=gate.fault as Parameters<typeof resident.refuseConsentBlockedV1>[0];
   try{(options.ports?.writeAccessReceiptV1??resident.writeAccessReceiptV1)(resident.accessDirectoryV1(root),{version:1,role:"client",pid:process.pid,state:fault.cause==="denied"?"denied":"waiting",root,folder:fault.folder,identity:fault.binary,at:Date.now(),place:fault.place,...launcherSha()});}catch{}
   throw resident.refuseConsentBlockedV1(fault);
  }
 }
 const followImplementation=async()=>{
  if(environment.SEMIO_SEALED_PARTITION_PIN)return implementation;
  const {hostReloadIdentityV1}=await import("../🔄️reload/🟦️.ts"),{verifiedHostSuccessorV1}=await import("../🔄️reload/📡️successor/🟦️.ts");
  const identity=resident.hostEndpointsV1(implementation,environment,undefined,undefined,root).identity;
  const checked=hostReloadIdentityV1(root,{...environment,SEMIO_SEALED_DOOR_DIGEST:implementation},implementation);
  return verifiedHostSuccessorV1({current:implementation,identity,checked,status:(next:string)=>resident.requestHostStatusV1({implementation:next,root,environment})});
 };
 const identifyImplementation=async()=>{
  const {startupHostImplementationV1}=await import("../🔄️reload/📡️successor/🟦️.ts");
  return startupHostImplementationV1({current:implementation,verified:followImplementation,liveIdentity:()=>hostImplementationV1(root,environment)});
 };
 const progressOutput=progressOutputV1(write);
 const askWith=(starting:NodeJS.ProcessEnv,ignorePids:readonly number[]=[],observe:(frame:{observed?:boolean})=>void=()=>undefined)=>{
  const serviceEnvironment=binding.snapshot===undefined?starting:{...snapshotPorts.snapshotWorkerV1(binding,starting).environment,SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root};
  const originalSpawn=spawn({command:[process.execPath,script,"repo","service","host","run"],environment:serviceEnvironment,cwd:root});
  const spawnService=successorSpawnV1({original:implementation,sealed:SEALED_DIGEST_V1.test(environment.SEMIO_SEALED_DOOR_DIGEST??""),spawn:originalSpawn,starting:resident.startingServiceV1,graceMilliseconds:resident.HOST_POLICY_V1.startTimeoutMilliseconds});
  return requestPerTargetPlansV1<any,{message?:Record<string,string>;observed?:boolean;phase?:string}>({targets:request.targets,...signal?{signal}:{},notice:write,onProgress:frame=>{const text=frame.message?.[language]??frame.message?.en;if(text)progressOutput(frame.phase,text,frame.observed);},ask:own=>ask({root:sourceRoot,implementation,identify:identifyImplementation,equivalent:(running:string)=>environment.SEMIO_SEALED_PARTITION_PIN?Promise.resolve(running===implementation):import("../🔄️reload/🔖️equivalent/🟦️.ts").then(module=>module.sealedServicesEquivalentV1(root,undefined,implementation,running)),settled:async()=>{const next=await followImplementation();return next!==implementation?next:settledHostImplementationV1(root,environment,hostImplementationV1(root,environment));},targets:own.targets,...own.batch?{batch:own.batch}:{},agent,priority:planPriorityV1(environment),language,signal:own.signal,environment,arguments:request.arguments,tool:request.tool,...request.graphPolicy?{graphPolicy:request.graphPolicy}:{},spawnService,...ignorePids.length>0?{ignorePids}:{},onProgress:(frame:{message?:Record<string,string>;observed?:boolean;phase?:string})=>{observe(frame);own.onProgress(frame);}})});
 };
 const handovers=(await import("../../🕸️graph/🕰️generations/🔐️custody/🟨️.mjs")).CUSTODY_POLICY_V1.maximumStalledHandovers;
 const askHanded=async(stalled:number):Promise<any>=>{
  let progressed=false;
  return askWith(environment,[],frame=>{if(frame.observed===true)progressed=true;}).catch((error:unknown)=>{
   const next=error instanceof resident.PlanRefusedErrorV1&&(error as Error&{code?:string}).code==="handover"?stalledHandoversAfterV1({stalled,progressed,maximum:handovers}):undefined;
   if(next===undefined)throw error;
   write("The graph read handed over to current code; asking again / Das Lesen des Graphen wurde an aktuellen Code übergeben; die Anfrage wird erneut gestellt");
   return askHanded(next);
  });
 };
 const result=await askHanded(0).catch(async(error:unknown)=>{
  if(!(error instanceof resident.PlanRefusedErrorV1&&(error as Error&{code?:string}).code==="consent"))throw refusalOfPlanV1(error,language,resident);
  const again=await probeOf(root);
  if(again.state!=="ok")throw refusalOfPlanV1(error,language,resident);
  const denied=(error as {servicePid?:number}).servicePid,starting={...environment,SEMIO_SERVICE_LAUNCHD:"off"},previous=(...pids:(number|undefined)[]):number[]=>pids.filter((pid):pid is number=>pid!==undefined);
  const again2=(second:unknown):Promise<never>=>{
   if(!(second instanceof resident.PlanRefusedErrorV1&&(second as Error&{code?:string}).code==="consent"))return Promise.reject(refusalOfPlanV1(second,language,resident));
   return probeOf(root).then(state=>{
    if(state.state!=="ok")throw refusalOfPlanV1(second,language,resident);
    const refusal=second as Error&{message_:Readonly<Record<string,string>>};
    throw refuseBuildV1("failed","graph.service-denied",{text:refusal.message_[language]??refusal.message},{cause:second});
   });
  };
  return restart({implementation,root,environment,...signal?{signal}:{}},async()=>{
   write("The graph service under the launcher was denied access; it is started again under the access of the calling app / Der Graphdienst unter dem Launcher wurde abgewiesen; er wird erneut mit dem Zugriff der aufrufenden App gestartet");
   const retired=await retire({implementation,root,environment,...denied!==undefined?{only:denied}:{},...signal?{signal}:{}}).catch(error=>{throw refusalOfPlanV1(error,language,resident);}) as{pid?:number}|undefined;
   const readDenial=()=>(options.ports?.lastAccessDenialV1??resident.lastAccessDenialV1)({implementation,root,environment,since:began}) as{route?:string;place?:string;pid?:number}|undefined;
   let denial=readDenial();
   for(let waited=0;options.ports?.lastAccessDenialV1===undefined&&denied!==undefined&&denial?.pid!==denied&&waited<2000;waited+=50){await new Promise(done=>setTimeout(done,50));denial=readDenial();}
   if(denial?.route===undefined||denial.route==="launchd"){
    (options.ports?.invalidateLauncherMarkerV1??resident.invalidateLauncherMarkerV1)(root);
    (options.ports?.rememberLaunchdRefusalV1??resident.rememberLaunchdRefusalV1)(root,{place:denial?.place??root});
   }
   return askWith(starting,previous(denied,retired?.pid)).catch(again2);
  },()=>askWith(starting,previous(denied)).catch(again2));
 });
 const reply=result.reply as PlanReplyV1;
 if(!reply.slice)throw refuseBuildV1("failed","invocation.the-host-service-answered-without-a-graph");
 const handoff={path:join(result.runtime.directory,"plans-"+result.runtime.tag,reply.slice.hash+".json"),hash:reply.slice.hash,size:reply.slice.size};
 const body=readVerifiedSliceBytesV1(handoff),document=JSON.parse(body) as ReturnType<typeof readSliceV1>,plan=result.plan as PlanReplyV1["plan"];
 const residentWorker=residentInputs.definitions.Worker.const;
 const retainInputs=environment[residentWorker.environment]==="1"&&handoff.size<=residentInputs.definitions.Request.properties.size.maximum&&
  request.graphPolicy==="current"&&request.tool==="semio"&&request.arguments[0]==="inputs"&&request.arguments.length===2;
 const selectedInputsSlice=retainInputs?body:undefined;
 const answer=Object.freeze({keys:Object.fromEntries(plan.tasks.filter(task=>typeof task.key==="string").map(task=>[task.id,task.key as string])),revision:reply.revision,...reply.manifest?{manifest:reply.manifest}:{},...reply.pin?{pin:reply.pin}:{},scoped:scopedPlanOfReplyV1(request,plan.tasks),stale:plan.tasks.filter(task=>task.stale).map(task=>task.id),cacheHits:reply.cacheHits,handoff,...selectedInputsSlice===undefined?{}:{selectedInputsSlice},generationKey:createHash("sha256").update(document.generationPin??reply.manifest??reply.revision).digest("hex")});
 write(textV1(BUILD_TEXTS_V1.catalog,"graph.plan-verified",language));
 return answer;
}

/** 🛰️ Asks the host service for the plan of one invocation; whatever happens, the request ends with the plan, a typed error or the bilingual final verdict of `guardPlanVerdictV1` (nonzero exit code), never silently.
 * @see ./🏁️verdict/🟦️.ts */
export async function requestInvocationPlanV1(options:Parameters<typeof requestInvocationPlanInnerV1>[0]):ReturnType<typeof requestInvocationPlanInnerV1>{
 const guard=guardPlanVerdictV1();
 try{return await requestInvocationPlanInnerV1(options);}finally{guard.done();}
}

/** 📦️ Reads and verifies the content-addressed slice document the service wrote. */
export function readSliceV1(handoff:Readonly<{path:string;hash:string;size:number}>):{graph:unknown;generationPin?:string}{
 return JSON.parse(readVerifiedSliceBytesV1(handoff));
}

function readVerifiedSliceBytesV1(handoff:Readonly<{path:string;hash:string;size:number}>):string{
 const body=readFileSync(handoff.path,"utf8");
 if(Buffer.byteLength(body)!==handoff.size||createHash("sha256").update(body).digest("hex")!==handoff.hash)throw refuseBuildV1("invalid","invocation.plan-slice-does-not-match-its-digest");
 return body;
}

/** 🪢️ The environment the executing process receives: where the verified slice lives and what it must hash to. */
export function planHandoffEnvironmentV1(plan:InvocationPlanV1):Record<string,string>{return{[PLAN_HANDOFF_V1]:JSON.stringify(plan.handoff)};}

/** 🕸️ The graph of the handed-over plan, read and validated by the graph reader; records the generation pin the service served so descendants pin the same generation. */
export async function takePlannedGraphV1(environment:NodeJS.ProcessEnv):Promise<BuildGraphV1>{
 const wire=environment[PLAN_HANDOFF_V1];
 if(wire===undefined)throw refuseBuildV1("invalid","invocation.a-host-service-plan-is-required-run");
 const document=readSliceV1(JSON.parse(wire)),{readBuildGraphV1,recordSealedGenerationPinV1}=await import("../../🕸️graph/🟦️.ts");
 recordSealedGenerationPinV1(document.generationPin);
 return readBuildGraphV1(document.graph);
}
