import {existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import {stageLockWorkspacesV1} from "./🫧️owners/🟦️.ts";
import limitsPolicy from "../../../🚧️limits/🔣️.json" with {type:"json"};
import {asynchronousLimitsInventoryV1} from "../../../🚧️limits/📁️inventory/🟦️.ts";
import {limitsAllRootsV1} from "../../../🚧️limits/🟦️.ts";
import {lockCheckV1} from "../../../🚧️limits/🔒️lock/🟦️.ts";
import {landCheckoutV1,landChangesetV1,landDeleteV1,landHashV1,readLandStageV1} from "../../🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";
import {withStageOverlayV1,type StageRunRequestV1,type StageRunResultV1} from "../🟦️.ts";
import {stageCargoEnvironmentV1,stageCargoIngressV1,STAGE_CARGO_PROTOCOL_V1,type StageCargoPortsV1} from "../🦀️cargo/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {refuseStageRunV1,stageRunTextV1,type StageRunTextKeyV1} from "../📖️texts/🟦️.ts";

/** 🪬️ The declared Cargo ingress command and file names of the lock regeneration (`../🧬️schema/🔣️.json`, definition `Lock`). */
export const STAGE_LOCK_PROTOCOL_V1=Object.freeze({...schema.definitions.Lock.const});

/** 🫙️ The seams of `stage lock`: those of the Cargo operations of a stage (`../🦀️cargo/🟦️.ts`). */
export type StageLockPortsV1=StageCargoPortsV1;
/** 🧶️ The workspaces a set of staged manifests touches: those whose lock is regenerated and those whose lock goes away with the workspace. */
export type StageLockPlanV1=Readonly<{regenerate:readonly string[];remove:readonly string[];total:number}>;

const rule=STAGE_LOCK_PROTOCOL_V1;
const isManifest=(path:string):boolean=>posix.basename(path)===rule.manifest;

/** 🧷️ Names the workspaces a stage affects: those of the overlay whose inputs hold a changed manifest and, for deleted manifests, those of the live tree that held one (a workspace whose manifest is gone loses its lock). */
export function stageLockPlanV1(overlay:ReadonlyMap<string,Readonly<{inputs:ReadonlySet<string>}>>,live:ReadonlyMap<string,Readonly<{inputs:ReadonlySet<string>}>>,changed:readonly string[],deleted:readonly string[],exists:(path:string)=>boolean):StageLockPlanV1{
 const touched=(workspace:Readonly<{inputs:ReadonlySet<string>}>,paths:readonly string[]):boolean=>paths.some(path=>workspace.inputs.has(path));
 const regenerate=new Set([...overlay].filter(([,workspace])=>touched(workspace,changed)).map(([directory])=>directory)),remove=new Set<string>();
 for(const [directory,workspace] of live)if(touched(workspace,deleted)){
  if(overlay.has(directory))regenerate.add(directory);
  else if(!exists(posix.join(directory,rule.manifest)))remove.add(directory);
 }
 return {regenerate:[...regenerate].sort(),remove:[...remove].sort(),total:new Set([...overlay.keys(),...live.keys()]).size};
}

const atomic=(path:string,bytes:Uint8Array):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=path+"."+process.pid+".tmp";writeFileSync(temporary,bytes);renameSync(temporary,path);};
/** 🩺️ The workspaces whose own Cargo.lock fails the lock check of `repo limits`, one check per workspace (manifest faults that no resolution repairs name no lock and are left out); `undefined` once cancelled. */
async function stageLockFailingV1(overlay:string,workspaces:ReadonlyMap<string,Readonly<{members:readonly string[]}>>,signal?:AbortSignal):Promise<readonly string[]|undefined>{
 const parsed=new Map<string,unknown>(),toml=(source:string):unknown=>parsed.get(source)??parsed.set(source,runtimeParseTomlV1(source)).get(source),failing:string[]=[];
 for(const [directory,{members}] of workspaces){
  await new Promise(next=>setImmediate(next));
  if(signal?.aborted)return undefined;
  if(lockCheckV1(overlay,members,{toml}).some(finding=>finding.detail.lock===posix.join(directory,rule.lock)))failing.push(directory);
 }
 return failing;
}
const tail=(output:string):string=>output.split("\n").filter(Boolean).slice(-3).join(" | ").slice(0,300);

/** 🎛️ A lock request: `stale` also regenerates every lock of the overlay that fails the lock check, whether or not the stage touches its manifests. */
export type StageLockRequestV1=StageRunRequestV1&Readonly<{stale?:boolean}>;

/** 🔐️ `repo stage lock`: regenerates, inside the overlay of the stage, the Cargo.lock of every workspace whose manifests the stage changes, adds or deletes (the path-dependency closure of the workspace, read from the overlay and, for deletions, from the live tree) with the offline Cargo ingress command of the protocol, one workspace after the other with a progress line each and cancellation between and during the calls; every lock must then resolve its manifests (the lock check of `repo limits`). Only when all of that holds are the locks written into the stage (a new base per live lock, a staged deletion for the lock of a vanished workspace), so a later `repo land` applies manifests and locks atomically; a failed or cancelled run stages nothing. With `stale` the locks that already fail the lock check are regenerated too; one of these that cannot be regenerated is named and fails the run, while every other lock is still staged.
 * @see ../../🟦️.ts landCheckoutV1 the staging of a base */
export async function stageLockV1(request:StageLockRequestV1,ports:StageLockPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),seconds=():number=>Math.round((now()-begin)/100)/10;
 const answer=(overlay:string,status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"lock",stage:request.directory,overlay,status,seconds:seconds(),lines});
 if(request.files.length)throw refuseStageRunV1("usage","lock.files");
 const early=landChangesetV1(request.directory);
 if(!request.stale&&!early.entries.some(entry=>isManifest(entry.path)))return answer("","passed",[text("none.lock")]);
 return withStageOverlayV1(request,ports,async(overlay,changeset)=>{
  const entries=changeset.entries.filter(entry=>isManifest(entry.path)),changed=entries.map(entry=>entry.path),deleted=entries.filter(entry=>entry.op==="delete").map(entry=>entry.path);
  notice(text("progress.lock.scan"));
  const inventory=async(root:string)=>(await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),limitsPolicy,request.signal)).manifests;
  const here=stageLockWorkspacesV1(overlay,await inventory(overlay),changed.filter(path=>existsSync(join(overlay,path)))),there=deleted.length?stageLockWorkspacesV1(request.root,await inventory(request.root)):new Map<string,{inputs:ReadonlySet<string>;members:readonly string[]}>();
  const plan=stageLockPlanV1(here,there,changed,deleted,path=>existsSync(join(overlay,path)));
  notice(text("progress.lock.affected",{affected:plan.regenerate.length+plan.remove.length,total:plan.total}));
  let regenerate=plan.regenerate;
  if(request.stale){
   notice(text("progress.lock.check",{total:here.size}));
   const failing=await stageLockFailingV1(overlay,here,request.signal);
   if(!failing)return answer(overlay,"cancelled",[]);
   notice(text("progress.lock.failing",{count:failing.length,total:here.size}));
   regenerate=[...new Set([...regenerate,...failing])].sort();
  }
  if(!regenerate.length&&!plan.remove.length)return answer(overlay,"passed",[text(request.stale?"none.stale":"none.lock")]);
  const lines:string[]=[],failed:string[]=[],locked:string[]=[],required=new Set(plan.regenerate),run=ports.cargo??stageCargoIngressV1,environment=stageCargoEnvironmentV1(request),store=rule.store,configuration=STAGE_CARGO_PROTOCOL_V1.defaultConfiguration;
  for(const [index,workspace] of regenerate.entries()){
   if(request.signal?.aborted)return answer(overlay,"cancelled",lines);
   notice(text("progress.lock",{index:index+1,count:regenerate.length,workspace}));
   const manifest=posix.join(workspace,rule.manifest);
   let outcome:Awaited<ReturnType<typeof stageCargoIngressV1>>;
   try{outcome=await run({root:request.root,overlay,store,configuration,arguments:rule.arguments.map(argument=>argument.replace("{manifest}",manifest)),environment,...request.signal?{signal:request.signal}:{}});}
   catch(error){if(request.signal?.aborted)return answer(overlay,"cancelled",lines);throw error;}
   if(outcome.status!==0){const line=text("lock.failed",{workspace,status:outcome.status??"-",detail:tail(outcome.output)});if(required.has(workspace))return answer(overlay,"failed",[line]);notice(line);failed.push(line);continue;}
   const unresolved=lockCheckV1(overlay,here.get(workspace)?.members??[]);
   if(unresolved.length){const found=unresolved.map(finding=>text("lock.unresolved",{file:finding.file,item:finding.item,code:finding.code}));if(required.has(workspace))return answer(overlay,"failed",found);failed.push(...found);continue;}
   locked.push(workspace);
  }
  const directory=request.directory,staged=new Set(readLandStageV1(directory).deletes);
  for(const workspace of locked){
   const path=posix.join(workspace,rule.lock),bytes=readFileSync(join(overlay,path)),held=existsSync(join(request.root,path))?landLiveBytesV1(join(request.root,path)):undefined;
   if(held!==undefined&&landHashV1(held)===landHashV1(bytes)&&!existsSync(join(directory,"tree",path))){lines.push(text("lock.current",{path}));continue;}
   landCheckoutV1(request.root,directory,[path],{lane:"",title:""},request.root);atomic(join(directory,"tree",path),bytes);lines.push(text("lock.staged",{path}));
  }
  for(const workspace of plan.remove){
   const path=posix.join(workspace,rule.lock);
   if(!existsSync(join(request.root,path))||staged.has(path)){lines.push(text("lock.current",{path}));continue;}
   landDeleteV1(request.root,directory,[path],request.root);lines.push(text("lock.deleted",{path}));
  }
  return answer(overlay,failed.length?"failed":"passed",[...lines,...failed]);
 });
}
