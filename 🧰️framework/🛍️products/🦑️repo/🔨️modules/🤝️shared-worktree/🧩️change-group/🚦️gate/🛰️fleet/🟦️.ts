/** 🛰️ The real port of the gate. A type check is one checkout gate on an idle worker, which builds an overlay of its replica with the author's bytes. A `cargo check` is one `cargo carried` run: the source of the checked crates is laid here with the author's bytes and travels by content hash, so the worker needs no current replica; a lock that does not fit is seen by reading before any worker is asked. This port has no way to compile here: a fleet that cannot answer is "no verdict", never a local run.
 * @see ../🚚️carried/🟦️.ts
 * @see ../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts */
import {createHash} from "node:crypto";
import {readdirSync,realpathSync} from "node:fs";
import {posix} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {arrivalImportersV1} from "../../🛬️arrival/🏃️check/📜️script.ts";
import {liveBytesV1} from "../../🟦️.ts";
import {namesCheckV1} from "../🏷️names/🟦️.ts";
import {gateTaxonomyConcernsV1,gateTaxonomyV1} from "../🏷️taxonomy/🟦️.ts";
import {gateFrozenConcernsV1,gateFrozenV1} from "../🧊️frozen/🟦️.ts";
import {parseTypecheckTailV1} from "../../../../📚️library/🏗️build/🛰️fleet-run/🟦️.ts";
import {typecheckCacheDirectoryV1,typecheckImportersV1} from "../../../../📚️library/🏗️build/🔬️typecheck/🟦️.ts";
import {rustCrateOfPathV1,rustDirectDependentsV1,rustKindOfWorkspaceV1,type RustGraphV1} from "../../../../📚️library/🏗️build/🦀️rust-change/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {gateCratesV1,gateDiskTreeV1,gateLockGapsV1,gateLockLineV1,gateNeighbourhoodV1,type GateLockGapV1,type GateTreeV1} from "../🦀️crates/🟦️.ts";
import {gateLaySourceV1,gateSourceV1} from "../🧳️source/🟦️.ts";
import {gateCargoRowV1,gateCargoRunV1} from "../🚚️carried/🟦️.ts";
import {checkoutTestMemoRootV1,offloadCheckoutTestV1,type CheckoutTestOutcomeV1} from "../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import type {CheckoutTestOverlayEntryV1} from "../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {fleetCheckoutReplicaV1} from "../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
import {GATE_POLICY_V1,type GateCheckV1,type GateCrateV1,type GateFactsV1,type GatePolicyV1,type GatePortsV1,type GateProgressV1,type GateRunV1,type GateCauseV1} from "../🟦️.ts";

/** 🩹️ The delta of a set over the replica of a worker. */
export type GateOverlayV1=Readonly<{entries:readonly CheckoutTestOverlayEntryV1[];bytes:ReadonlyMap<string,Uint8Array>}>;
/** 🦀️ The workspace of a cargo check and the crate of each of its directories. */
export type GateRustFactsV1=Readonly<{workspace:string;names:ReadonlyMap<string,string>}>;
/** 🎚️ What the real port needs; `read`, `origin`, `offload`, `graph`, `tree`, `lay` and `carried` are replaced by tests; `journaled` names the files the journals know, so that a manifest git does not track yet counts. `published` is the content hash of the version the workers hold (`null` for a file they do not have), `avoid` the machines never asked and never believed (the author's own and the hubs), `previous` the text of a member before its edit and `scripts` the paths the journals name, both for the names check, which there is none without `previous`. */
export type GateFleetOptionsV1=Readonly<{
 root:string;environment:NodeJS.ProcessEnv;members:readonly string[];
 published(path:string):string|null;
 previous?:(path:string)=>string|null|undefined;
 scripts?:()=>readonly string[];
 read?:(path:string)=>Uint8Array|null;
 origin?:()=>string;
 offload?:typeof offloadCheckoutTestV1;
 graph?:()=>RustGraphV1;
 journaled?:()=>readonly string[];
 tree?:(over:ReadonlyMap<string,string|null>)=>GateTreeV1;
 lay?:typeof gateLaySourceV1;
 carried?:typeof gateCargoRunV1;
 progress?:(event:GateProgressV1)=>void;
 policy?:GatePolicyV1;
 avoid?:readonly string[];
}>;

const hashOf=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const CARRIED_NO_WORKER:readonly string[]=["unavailable","no-headroom","no-capability","worker-checkout-unavailable","not-ready","fleet-store-full"],CARRIED_LOST:readonly string[]=["infrastructure","deadline","timeout","upload-timeout","failed","unreadable"];
const LOCK_REFUSAL=/[^\n]*(?:needs to be updated but --locked|cannot update the lock file)[^\n]*/u;
const NO_WORKER:readonly string[]=["no-idle-machine","queue-timeout","no-compatible-worker"],WORKER_LOST:readonly string[]=["infrastructure","deadline","silent","requeue","operation-lost","remote-failed-local-redo"];
const none=(cause:GateCauseV1,reason:string):GateRunV1&{kind:"none"}=>({kind:"none",cause,reason});

/** 🧳️ The delta a worker lays over its replica: each file written or deleted against the published version, the written bytes addressed by their hash. */
export function gateOverlayV1(paths:readonly string[],read:(path:string)=>Uint8Array|null,published:(path:string)=>string|null):GateOverlayV1{
 const entries:CheckoutTestOverlayEntryV1[]=[],bytes=new Map<string,Uint8Array>();
 for(const path of [...paths].sort()){
  const content=read(path),base=published(path);
  if(content===null){if(base!==null)entries.push({path,op:"delete",base});continue;}
  const after=hashOf(content);
  bytes.set(after,content);entries.push({path,op:"write",...base===null?{}:{base},after});
 }
 return {entries,bytes};
}

/** 📮️ The call of one type check: a checkout gate on a worker that is idle now (never queued and never this machine, which the scheduler excludes by origin). */
export function gateRequestV1(check:GateCheckV1,overlay:GateOverlayV1,context:Readonly<{root:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;onOutput?:(text:string)=>void;avoid?:readonly string[]}>,policy:GatePolicyV1=GATE_POLICY_V1):Parameters<typeof offloadCheckoutTestV1>[0]{
 const {root,environment,signal,onOutput,avoid}=context;
 return {root,memoRoot:checkoutTestMemoRootV1(root),environment:{...environment,SEMIO_WORKSPACE_ROOT:environment.SEMIO_WORKSPACE_ROOT||root},file:check.paths[0]!,overlay:{value:{entries:overlay.entries,gate:{kind:"typecheck",paths:[...check.paths]}},bytes:overlay.bytes},budgetSeconds:Math.ceil(policy.deadlineMs/1000),retryMilliseconds:0,language:"en",...avoid?.length?{avoid}:{},...signal?{signal}:{},...onOutput?{onOutput}:{}};
}

/** 📥️ Reads the answer of the fleet: the printed type check through its closed reader, the structured cargo answer row by row. Only exit code 0 with a readable result that agrees is clean, only the failure code of the tool with its errors is red; every other code or a result that contradicts it is "no verdict" with its cause. */
export function gateResultV1(check:GateCheckV1,outcome:CheckoutTestOutcomeV1,own:string,policy:GatePolicyV1=GATE_POLICY_V1,rust?:GateRustFactsV1):GateRunV1{
 if(outcome.kind==="unmet")return none("refused",outcome.detail);
 if(outcome.kind==="local")return none(NO_WORKER.includes(outcome.reason)?"no-worker":WORKER_LOST.includes(outcome.reason)?"worker-lost":"refused",`${outcome.reason}: ${outcome.detail}`);
 if(outcome.origin===own&&!policy.runHere)return none("refused","ranHere");
 const row=outcome.result as {kind?:string;exitCode?:number;tail?:string;errors?:Record<string,{code?:string;message:string;file?:string;line?:number}>;built?:readonly string[]};
 const unreadable=none("refused","unreadable: "+(row.tail??"").slice(-300));
 if(check.kind==="typecheck"){
  const result=parseTypecheckTailV1(row.tail??"");
  if(result===undefined||row.exitCode!==(result.status==="passed"?0:policy.failedExitCodes.typecheck)||(result.status==="passed")!==(result.errors+result.drift.length===0)||result.errors>result.diagnostics.length)return unreadable;
  return {kind:"done",errors:[...result.diagnostics.map(item=>({path:item.file,reason:`${item.code}: ${item.message}`})),...result.drift.map(item=>({path:item.declaration,reason:`drift ${item.kind}: ${item.name}`}))],blocked:[]};
 }
 const failed=Object.entries(row.errors??{}),built=new Set(row.built??[]);
 if(row.kind!=="cargo"||row.exitCode!==(failed.length?policy.failedExitCodes.cargo:0))return unreadable;
 const home=posix.dirname(rust?.workspace??""),manifestOf=(crate:string):string=>{const found=[...rust?.names??[]].find(entry=>entry[1]===crate);return found?posix.join(found[0],policy.rustManifest):"";};
 const errors=failed.map(([crate,error])=>({path:error.file===undefined?manifestOf(crate):posix.isAbsolute(error.file)?error.file:posix.join(home,error.file),reason:`${error.code?error.code+": ":""}${error.line===undefined?"":"line "+error.line+": "}${error.message}`}));
 const blocked=check.scope.filter(directory=>{const crate=rust?.names.get(directory);return crate===undefined||!built.has(crate)&&!row.errors?.[crate];});
 return {kind:"done",errors,blocked};
}

/** 🔌️ The ports of one set on this checkout: importers from the index of the type check, crates and their direct dependents from the Rust change graph, checks on the fleet. */
export function gateFleetPortsV1(options:GateFleetOptionsV1):GatePortsV1{
 const {root,environment,published}=options,policy=options.policy??GATE_POLICY_V1,read=options.read??(path=>liveBytesV1(root,path)),offload=options.offload??offloadCheckoutTestV1;
 const origin=options.origin??(()=>fleetCheckoutReplicaV1(root)?.origin??""),crateNames=new Map<string,string>(),workspaces=new Map<string,string>();
 const hash=(path:string):string|null=>{const bytes=read(path);return bytes===null?null:hashOf(bytes);};
 const text=(path:string):string|undefined=>{const bytes=read(path);return bytes===null?undefined:new TextDecoder().decode(bytes);};
 const over=(state:"after"|"before"):ReadonlyMap<string,string|null>=>new Map(options.members.flatMap(path=>{const earlier=state==="before"?options.previous?.(path):undefined,found=earlier===undefined?text(path)??null:earlier;return [[path,found] as const];}));
 const tree=(state:"after"|"before"):GateTreeV1=>(options.tree??(laid=>gateDiskTreeV1(root,laid,options.journaled)))(over(state));
 const laying=new Map<string,Promise<unknown>>();
 const plan=async(query:Parameters<GatePortsV1["plan"]>[0]):Promise<GateFactsV1>=>{
  const now=tree("after");
  const cache=query.importersOf.length?typecheckCacheDirectoryV1(realpathSync(root),environment):"",importers=Object.fromEntries(query.importersOf.map(member=>[member,typecheckImportersV1(root,[member],cache).filter(path=>hash(path)!==null)]));
  if(!query.rust.length)return {importers,owners:{},crates:[]};
  if(!options.graph)await now.prepare?.();
  const graph=options.graph?.()??gateNeighbourhoodV1(query.rust,now),sources=gateCratesV1(now),owners=Object.fromEntries(query.rust.flatMap(path=>{const found=rustCrateOfPathV1(path,graph);return found?[[path,found.crate]]:[];}));
  const wanted=new Set(Object.values(owners).flatMap(crate=>[crate,...rustDirectDependentsV1(graph,crate)]));
  const crates:GateCrateV1[]=[...wanted].sort().map(name=>{const directory=graph.directories.get(name)!,workspace=graph.workspaces.get(name)!;const roots=[...new Set(sources.targets(directory).map(path=>posix.dirname(path)).filter(path=>path!==directory&&!path.startsWith(directory+"/")))].sort();for(const held of [directory,...roots]){crateNames.set(held,name);workspaces.set(held,workspace);}return {name,directory,workspace,manifest:posix.join(directory,policy.rustManifest),dependents:rustDirectDependentsV1(graph,name).filter(other=>wanted.has(other)),...roots.length?{roots}:{}};});
  return {importers,owners,crates};
 };
 const ask=async(check:GateCheckV1,files:readonly string[],signal:AbortSignal):Promise<GateRunV1>=>{
  if(check.paths.length>policy.maximumPaths||files.length>policy.maximumPaths)return none("refused","tooManyPaths");
  const overlay=gateOverlayV1(files,read,published);
  if(!overlay.entries.length)return none("refused","nothing");
  const started=Date.now(),onOutput=options.progress&&((text:string)=>options.progress!({stage:"output",check:check.id,text,elapsedMs:Date.now()-started}));
  const outcome=await offload(gateRequestV1(check,overlay,{root,environment,signal,...onOutput?{onOutput}:{},...options.avoid?{avoid:options.avoid}:{}},policy));
  signal.throwIfAborted();
  if(outcome.kind==="done"&&options.avoid?.includes(outcome.origin))return none("refused","ranHere");
  return gateResultV1(check,outcome,origin(),policy,{workspace:workspaces.get(check.scope[0]??"")??"",names:crateNames});
 };
 const cargo=async(check:GateCheckV1,state:"after"|"before",signal:AbortSignal):Promise<GateRunV1>=>{
  const manifest=workspaces.get(check.scope[0]??"")??"",workspace=manifest.includes("/")?posix.dirname(manifest):"",seen=tree(state),key=(gap:object)=>JSON.stringify(gap);
  const gaps=gateLockGapsV1(manifest,seen),earlier=state==="after"?gateLockGapsV1(manifest,tree("before")):gaps,unfit=(found:readonly GateLockGapV1[]):GateRunV1=>state==="before"?none("refused","lockUnfit"):{kind:"held",reason:"lockUnfit",problems:found.slice(0,8).map(gap=>({path:gap.lock,reason:`live's lock of workspace ${workspace||"."} does not fit: it lacks ${gateLockLineV1(gap)}, declared by ${gap.manifest}`}))};
  if(earlier.length)return unfit(earlier);
  if(gaps.length)return {kind:"done",blocked:[],errors:gaps.map(gap=>({path:options.members.includes(gap.manifest)||!options.members.includes(gap.lock)?gap.manifest:gap.lock,reason:`lock: ${gap.lock} of workspace ${workspace||"."} lacks ${gateLockLineV1(gap)}, declared by ${gap.manifest}`}))};
  const sources=gateCratesV1(seen),crates=[...new Set(check.paths.map(path=>posix.dirname(path)))].map(directory=>({name:sources.manifest(directory)?.name??"",directory,roots:[directory,...sources.targets(directory).map(path=>posix.dirname(path))]})).filter(crate=>crate.name!=="");
  if(!crates.length)return none("refused","nothing");
  const packages=crates.map(crate=>crate.name).sort(),folder=machinePathV1(root,".cache","f","gate-source",hashOf(new TextEncoder().encode(JSON.stringify([workspace,packages]))).slice(0,16));
  const turn=(laying.get(folder)??Promise.resolve()).catch(()=>{}).then(async()=>{
   const selected=gateSourceV1(root,seen,manifest,crates.map(crate=>crate.directory),options.members),bytes=new Map(options.members.map(path=>{const earlier=state==="before"?options.previous?.(path):undefined;return [path,earlier===undefined?read(path):earlier===null?null:new TextEncoder().encode(earlier)] as const;}));
   await (options.lay??gateLaySourceV1)(root,folder,selected.files,bytes,signal);
   const started=Date.now(),onOutput=options.progress&&((output:string)=>options.progress!({stage:"output",check:check.id,text:output,elapsedMs:Date.now()-started}));
   return (options.carried??gateCargoRunV1)({root,environment,source:folder,workspace,packages,libraries:crates.every(crate=>sources.manifest(crate.directory)!.library!==undefined||seen.text(posix.join(crate.directory,"src/lib.rs"))!==undefined),seconds:Math.ceil(policy.deadlineMs/1000),avoid:options.avoid??[],signal,...onOutput?{onOutput}:{}});
  });
  laying.set(folder,turn);
  const answer=await turn;
  signal.throwIfAborted();
  if(answer.kind==="fault")return none(CARRIED_NO_WORKER.includes(answer.code)?"no-worker":CARRIED_LOST.includes(answer.code)?"worker-lost":"refused",`${answer.code}: ${answer.detail}`);
  if(options.avoid?.includes(answer.worker))return none("refused","ranHere");
  const lock=posix.join(workspace,"Cargo.lock"),refusal=answer.exitCode===0?undefined:LOCK_REFUSAL.exec(answer.log)?.[0];
  if(refusal!==undefined){
   const changed=options.members.some(path=>path===lock||posix.basename(path)===policy.rustManifest);
   return changed&&state==="after"?{kind:"done",blocked:[],errors:[{path:options.members.includes(lock)?lock:options.members.find(path=>posix.basename(path)===policy.rustManifest)!,reason:`lock: Cargo refuses ${lock} of workspace ${workspace||"."}: ${refusal}`}]}:state==="before"?none("refused","lockUnfit"):{kind:"held",reason:"lockUnfit",problems:[{path:lock,reason:`Cargo refuses the lock of workspace ${workspace||"."}: ${refusal}`}]};
  }
  const row=gateCargoRowV1(answer.log,answer.exitCode,workspace,crates);
  return gateResultV1(check,{kind:"done",origin:answer.worker,result:row,exitCode:answer.exitCode,stderr:"",streamed:false,seconds:answer.seconds},origin(),policy,{workspace:manifest,names:new Map([...crateNames,...crates.flatMap(crate=>crate.roots.map(held=>[held,crate.name] as const))])});
 };
 const names=options.previous&&((members:readonly string[],signal:AbortSignal)=>namesCheckV1(members,{after:{text},previous:options.previous!,facts:typescriptFactsV1,importers:async(path,wanted,stopped)=>{
  const barrels=new Set<string>(),found=await arrivalImportersV1(root,path,wanted,options.scripts?.()??[],policy.namesSearchMs,{barrels,...stopped?{signal:stopped}:{}});
  return {importers:found.importers,barrels:[...barrels]};
 }},signal));
 const below=(folder:string):string[]=>{try{return readdirSync(posix.join(root,folder),{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?below(posix.join(folder,entry.name)):[posix.join(folder,entry.name)]);}catch{return [];}};
 const taxonomy=options.previous&&(async(members:readonly string[])=>gateTaxonomyConcernsV1(members)?gateTaxonomyV1(members,{read:path=>text(path)??null,previous:options.previous!,files:below}):undefined);
 const frozen=options.previous&&(async(members:readonly string[])=>gateFrozenConcernsV1(members)?gateFrozenV1(members,{read:path=>text(path)??null,previous:options.previous!}):undefined);
 return {
  ...frozen?{frozen}:{},
  ...taxonomy?{taxonomy}:{},
  ...names?{names}:{},
  policy,now:Date.now,hash,plan,
  sleep:async(milliseconds,signal)=>{await delay(milliseconds,undefined,{signal});},
  ...options.progress?{progress:options.progress}:{},
  run:(check,signal)=>check.kind==="cargo"?cargo(check,"after",signal):ask(check,options.members,signal),
  async greenBefore(check,files,signal){
   const answer=check.kind==="cargo"?await cargo(check,"before",signal):await ask({...check,paths:files},files.filter(path=>hash(path)!==null),signal);
   if(answer.kind==="held")return none("refused",answer.reason);
   if(answer.kind==="none")return answer;
   const failed=new Set(answer.errors.map(error=>error.path)),broken=check.scope.filter(directory=>answer.blocked.includes(directory)||answer.errors.some(error=>error.path.startsWith(directory+"/")));
   return {kind:"done",green:files.filter(path=>!failed.has(path)&&!broken.some(directory=>path.startsWith(directory+"/")))};
  },
 };
}
