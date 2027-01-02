import {existsSync,lstatSync,mkdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {basename,dirname,join,posix,relative,resolve,sep} from "node:path";
import {stageLockWorkspacesV1} from "./🫧️owners/🟦️.ts";
import limitsPolicy from "../../../🚧️limits/🔣️.json" with {type:"json"};
import {asynchronousLimitsInventoryV1} from "../../../🚧️limits/📁️inventory/🟦️.ts";
import {limitsAllRootsV1} from "../../../🚧️limits/🟦️.ts";
import {lockCheckV1} from "../../../🚧️limits/🔒️lock/🟦️.ts";
import {landAreaOfV1,landChangesetV1,landDeleteV1,landHashV1,landLockGroupIdentityV1,landStageWriteV1,readLandPolicyV1,readLandStageV1,type LandChangesetV1} from "../../🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";
import {withStageOverlayV1,type StageRunRequestV1,type StageRunResultV1} from "../🟦️.ts";
import {stageBatchInputsV1} from "../🧺️batch-input/🟦️.ts";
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
const capacityWaitLine=new RegExp(rule.capacityWaitLine,"u");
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
export type StageLockRequestV1=StageRunRequestV1&Readonly<{stale?:boolean;online?:boolean}>;

/** 🔐️ `repo stage lock`: regenerates, inside the overlay of the stage, the Cargo.lock of every workspace whose manifests the stage changes, adds or deletes (the path-dependency closure of the workspace, read from the overlay and, for deletions, from the live tree) with the Cargo ingress command of the protocol (offline unless explicitly online), one workspace after the other with a progress line each and cancellation between and during the calls; every lock must then resolve its manifests (the lock check of `repo limits`). Only when all of that holds are the locks written into the stage (a new base per live lock, a staged deletion for the lock of a vanished workspace), so a later `repo land` applies manifests and locks atomically; a failed or cancelled run stages nothing. With `stale` the locks that already fail the lock check are regenerated too; one of these that cannot be regenerated is named and fails the run, while every other lock is still staged.
 * @see ../../🟦️.ts landCheckoutV1 the staging of a base */
export async function stageLockV1(request:StageLockRequestV1,ports:StageLockPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 return stageLockCoreV1(request,ports,now);
}

/** 🧺️ Resolves locks against disjoint staged inputs and publishes a separately receipted compact stage. */
export async function stageLockBatchV1(request:StageLockRequestV1&Readonly<{inputs:readonly string[]}>,ports:StageLockPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const chosen=resolve(request.directory),output=join(realpathSync(dirname(chosen)),basename(chosen)),inputs=request.inputs.map(path=>realpathSync(resolve(path))),policy=ports.policy??readLandPolicyV1();
 if(existsSync(output)||request.files.length||inputs.some(path=>{const inside=relative(path,output);return inside===""||(!inside.startsWith(".."+sep)&&inside!=="..");}))throw refuseStageRunV1("usage","usage");
 const held=stageBatchInputsV1(request.root,inputs,policy);
 return stageLockCoreV1({...request,directory:inputs[0]!},ports,now,{output,inputs,receipts:held.receipts});
}

async function stageLockCoreV1(request:StageLockRequestV1,ports:StageLockPortsV1,now:()=>number,batch?:Readonly<{output:string;inputs:readonly string[];receipts:Readonly<Record<string,string>>}>):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),seconds=():number=>Math.round((now()-begin)/100)/10;
 const answer=(overlay:string,status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"lock",stage:request.directory,overlay,status,seconds:seconds(),lines});
 if(request.files.length)throw refuseStageRunV1("usage","lock.files");
 const early=batch===undefined?landChangesetV1(request.directory):stageBatchInputsV1(request.root,batch.inputs,ports.policy??readLandPolicyV1()).changeset;
 if(batch===undefined&&!request.stale&&!early.entries.some(entry=>isManifest(entry.path)))return answer("","passed",[text("none.lock")]);
 return withStageOverlayV1(request,ports,async(overlay,changeset)=>{
  const entries=changeset.entries.filter(entry=>isManifest(entry.path)),changed=entries.map(entry=>entry.path),deleted=entries.filter(entry=>entry.op==="delete").map(entry=>entry.path);
  notice(text("progress.lock.scan"));
  if(request.online)notice(text("progress.lock.online"));
  const inventory=async(root:string)=>(await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),limitsPolicy,request.signal)).manifests;
  const overlayInventory=await inventory(overlay),liveInventory=batch!==undefined||deleted.length?await inventory(request.root):[];
  const needsOwners=changed.length>0||request.stale===true;
  const noOwners=new Map<string,{inputs:ReadonlySet<string>;members:readonly string[]}>();
  const here=needsOwners?stageLockWorkspacesV1(overlay,overlayInventory,changed.filter(path=>existsSync(join(overlay,path)))):noOwners;
  const there=deleted.length?stageLockWorkspacesV1(request.root,liveInventory):noOwners;
  const inventoryKey=(paths:readonly string[])=>JSON.stringify([...paths].sort());
  if(batch!==undefined){
   const expected=new Set(liveInventory);
   for(const entry of entries)if(entry.op==="delete")expected.delete(entry.path);else expected.add(entry.path);
   if(request.signal?.aborted)return answer(overlay,"cancelled",[]);
   const seen=new Set(overlayInventory),different=[...new Set([...expected,...seen])].sort().find(path=>expected.has(path)!==seen.has(path));
   if(different!==undefined)return answer(overlay,"failed",[text("lock.batch.inventory",{path:different})]);
  }
  const plan=stageLockPlanV1(here,there,changed,deleted,path=>existsSync(join(overlay,path)));
  if(needsOwners)notice(text("progress.lock.affected",{affected:plan.regenerate.length+plan.remove.length,total:plan.total}));
  else notice(text("none.lock"));
  let regenerate=plan.regenerate;
  if(request.stale){
   notice(text("progress.lock.check",{total:here.size}));
   const failing=await stageLockFailingV1(overlay,here,request.signal);
   if(!failing)return answer(overlay,"cancelled",[]);
   notice(text("progress.lock.failing",{count:failing.length,total:here.size}));
   regenerate=[...new Set([...regenerate,...failing])].sort();
  }
  if(batch===undefined&&!regenerate.length&&!plan.remove.length)return answer(overlay,"passed",[text(request.stale?"none.stale":"none.lock")]);
  const lockPaths=new Set([...regenerate,...plan.remove].map(workspace=>posix.join(workspace,rule.lock)));
  const stagedLock=batch===undefined?undefined:changeset.entries.find(entry=>lockPaths.has(entry.path));
  if(stagedLock!==undefined)return answer(overlay,"failed",[text("lock.batch.staged-lock",{path:stagedLock.path})]);
  const stagedPaths=new Set(changeset.entries.map(entry=>entry.path)),closure=new Map<string,string|null>();
  if(batch!==undefined)for(const name of new Set([...regenerate,...plan.remove]))for(const workspace of [here.get(name),there.get(name)])for(const path of workspace?.inputs??[])if(!stagedPaths.has(path)){
   const live=join(request.root,path),view=join(overlay,path),before=existsSync(live)?landHashV1(landLiveBytesV1(live)):null,seen=existsSync(view)?landHashV1(landLiveBytesV1(view)):null;
   if(before!==seen)return answer(overlay,"failed",[text("lock.batch.retained-input",{path,workspace:name,live:before??"-",overlay:seen??"-"})]);
   closure.set(path,before);
  }
  const bases=new Map([...lockPaths].map(path=>{const file=join(request.root,path);return [path,existsSync(file)?landLiveBytesV1(file):undefined] as const;}));
  const lines:string[]=[],failed:string[]=[],locked:string[]=[],required=new Set(plan.regenerate),run=ports.cargo??stageCargoIngressV1,environment=stageCargoEnvironmentV1(request),store=rule.store,configuration=STAGE_CARGO_PROTOCOL_V1.defaultConfiguration;
  const argumentsTemplate=request.online?rule.onlineArguments:rule.arguments;
  for(const [index,workspace] of regenerate.entries()){
   if(request.signal?.aborted)return answer(overlay,"cancelled",lines);
   notice(text("progress.lock",{index:index+1,count:regenerate.length,workspace}));
   const manifest=posix.join(workspace,rule.manifest);
   let outcome:Awaited<ReturnType<typeof stageCargoIngressV1>>,capacityReported=false;
   const line=(value:string):void=>{
    if(capacityReported||request.signal?.aborted||!capacityWaitLine.test(value))return;
    capacityReported=true;
    notice(text("progress.lock.capacity",{index:index+1,count:regenerate.length,workspace}));
   };
   try{outcome=await run({root:request.root,overlay,store,configuration,arguments:argumentsTemplate.map(argument=>argument.replace("{manifest}",manifest)),environment,line,...request.signal?{signal:request.signal}:{}});}
   catch(error){if(request.signal?.aborted)return answer(overlay,"cancelled",lines);throw error;}
   if(outcome.status!==0){const line=text("lock.failed",{workspace,status:outcome.status??"-",detail:tail(outcome.output)});if(required.has(workspace))return answer(overlay,"failed",[line]);notice(line);failed.push(line);continue;}
   const unresolved=lockCheckV1(overlay,here.get(workspace)?.members??[]);
   if(unresolved.length){const found=unresolved.map(finding=>text("lock.unresolved",{file:finding.file,item:finding.item,code:finding.code}));if(required.has(workspace))return answer(overlay,"failed",found);failed.push(...found);continue;}
   locked.push(workspace);
  }
  if(batch!==undefined){
   if(request.signal?.aborted)return answer(overlay,"cancelled",lines);
   if(failed.length)return answer(overlay,"failed",failed);
   const policy=ports.policy??readLandPolicyV1();
   const fresh=async():Promise<boolean>=>{
    try{
     if(request.signal?.aborted)return false;
     if(inventoryKey(await inventory(request.root))!==inventoryKey(liveInventory)||request.signal?.aborted)return false;
     const current=stageBatchInputsV1(request.root,batch.inputs,policy).receipts;
     if(JSON.stringify(current)!==JSON.stringify(batch.receipts))return false;
     for(const [path,before] of bases){const file=join(request.root,path),after=existsSync(file)?landLiveBytesV1(file):undefined;if((before===undefined?null:landHashV1(before))!==(after===undefined?null:landHashV1(after)))return false;}
     for(const [path,before] of closure){const file=join(request.root,path),after=existsSync(file)?landHashV1(landLiveBytesV1(file)):null;if(before!==after)return false;}
     return true;
    }catch{return false;}
   };
   if(!await fresh())return request.signal?.aborted?answer(overlay,"cancelled",[]):answer(overlay,"failed",[text("lock.batch.changed")]);
   const id=basename(batch.output).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"lock";
   if(Object.hasOwn(batch.receipts,id))return answer(overlay,"failed",[text("lock.batch.output-id",{id})]);
   const descriptor={version:1 as const,id,lane:changeset.stage.lane,title:"Batch Cargo locks",bases:{} as Record<string,string|null>,deletes:[] as string[],objects:{} as Record<string,string>,closure:readLandStageV1(batch.inputs[0]!).closure!,sourcePins:Object.fromEntries(closure),manifestInventory:landHashV1(new TextEncoder().encode(inventoryKey(liveInventory))),after:Object.keys(batch.receipts),requires:{...batch.receipts}};
   const payloads=new Map<string,Uint8Array>(),originals=new Map<string,Uint8Array>();
   for(const workspace of locked){
    const path=posix.join(workspace,rule.lock),bytes=landLiveBytesV1(join(overlay,path)),before=bases.get(path),hash=landHashV1(bytes),base=before===undefined?null:landHashV1(before);
    if(hash===base)continue;
    descriptor.bases[path]=base;descriptor.objects[path]=hash;payloads.set(hash,bytes);if(before!==undefined)originals.set(base!,before);
   }
   for(const workspace of plan.remove){
    const path=posix.join(workspace,rule.lock),before=bases.get(path);if(before===undefined)continue;
    const base=landHashV1(before);descriptor.bases[path]=base;descriptor.deletes.push(path);originals.set(base,before);
   }
   const partitions:{paths:string[];bytes:number}[]=[{paths:[],bytes:0}];
   for(const path of Object.keys(descriptor.bases).sort()){
    const size=descriptor.objects[path]===undefined?0:payloads.get(descriptor.objects[path]!)!.byteLength;
    if(size>policy.limits.maximumBytes)return answer(overlay,"failed",[text("lock.batch.output-limits")]);
    let part=partitions[partitions.length-1]!;
    if(part.paths.length>=policy.limits.maximumEntries||part.bytes+size>policy.limits.maximumBytes){part={paths:[],bytes:0};partitions.push(part);}
    part.paths.push(path);part.bytes+=size;
   }
   if(batch.inputs.length+partitions.length>policy.cadence.batch.maximumChangesets)return answer(overlay,"failed",[text("lock.batch.output-limits")]);
   const slices=partitions.map((part,index)=>{
    const sliceId=index===0?id:`${id.slice(0,55)}-p${index}`;
    const bases=Object.fromEntries(part.paths.map(path=>[path,descriptor.bases[path]!])),objects=Object.fromEntries(part.paths.filter(path=>Object.hasOwn(descriptor.objects,path)).map(path=>[path,descriptor.objects[path]!]));
    return {...descriptor,id:sliceId,bases,objects,deletes:part.paths.filter(path=>descriptor.deletes.includes(path))};
   });
   if(new Set(slices.map(slice=>slice.id)).size!==slices.length||slices.some(slice=>Object.hasOwn(batch.receipts,slice.id)))return answer(overlay,"failed",[text("lock.batch.output-id",{id})]);
   const changesets:LandChangesetV1[]=slices.map(slice=>({stage:slice,entries:Object.keys(slice.bases).sort().map(path=>({path,op:Object.hasOwn(slice.objects,path)?"write" as const:"delete" as const,base:slice.bases[path]!,after:slice.objects[path]??null,area:landAreaOfV1(path,policy).area})),bytes:new Map(Object.entries(slice.objects).map(([path,hash])=>[path,payloads.get(hash)!]))}));
   const group=slices.length>1?{count:slices.length,sha256:landLockGroupIdentityV1(changesets)}:undefined;
   if(existsSync(batch.output))return answer(overlay,"failed",[text("lock.batch.output-exists")]);
   mkdirSync(batch.output);
   const identity=lstatSync(batch.output);
   try{
    for(const [index,slice] of slices.entries()){
     const directory=index===0?batch.output:join(batch.output,"parts",String(index));
     if(index!==0)mkdirSync(directory,{recursive:true});
     const objects=new Set(Object.values(slice.objects)),base=new Set(Object.values(slice.bases).filter((value):value is string=>value!==null));
     for(const [folder,values,selected] of [["objects",payloads,objects],["base",originals,base]] as const)if(selected.size){mkdirSync(join(directory,folder));for(const hash of selected)writeFileSync(join(directory,folder,hash),values.get(hash)!,{flag:"wx"});}
     if(index!==0)writeFileSync(join(directory,"stage.json"),JSON.stringify({...slice,lockGroup:group},null,1),{flag:"wx"});
    }
    if(!await fresh())return request.signal?.aborted?answer(overlay,"cancelled",[]):answer(overlay,"failed",[text("lock.batch.changed")]);
    const current=lstatSync(batch.output,{throwIfNoEntry:false});
    if(current?.dev!==identity.dev||current.ino!==identity.ino)return answer(overlay,"failed",[text("lock.batch.changed")]);
    writeFileSync(join(batch.output,"stage.json"),JSON.stringify({...slices[0],...(group===undefined?{}:{lockGroup:group})},null,1),{flag:"wx"});
    return {...answer(overlay,"passed",lines),stage:batch.output,...group===undefined?{}:{stages:slices.map((_,index)=>index===0?batch.output:join(batch.output,"parts",String(index)))} };
   }finally{
    const named=lstatSync(batch.output,{throwIfNoEntry:false});
    if(named?.dev===identity.dev&&named.ino===identity.ino&&!existsSync(join(batch.output,"stage.json")))rmSync(batch.output,{recursive:true,force:true});
   }
  }
  const directory=request.directory,staged=new Set(readLandStageV1(directory).deletes);
  for(const workspace of locked){
   const path=posix.join(workspace,rule.lock),bytes=landLiveBytesV1(join(overlay,path)),held=existsSync(join(request.root,path))?landLiveBytesV1(join(request.root,path)):undefined;
   const objects=readLandStageV1(directory).objects,alreadyStaged=objects===undefined?existsSync(join(directory,"tree",path)):Object.hasOwn(objects,path);
   if(held!==undefined&&landHashV1(held)===landHashV1(bytes)&&!alreadyStaged){lines.push(text("lock.current",{path}));continue;}
   landStageWriteV1(request.root,directory,path,bytes,request.root);lines.push(text("lock.staged",{path}));
  }
  for(const workspace of plan.remove){
   const path=posix.join(workspace,rule.lock);
   if(!existsSync(join(request.root,path))||staged.has(path)){lines.push(text("lock.current",{path}));continue;}
   landDeleteV1(request.root,directory,[path],request.root);lines.push(text("lock.deleted",{path}));
  }
  return answer(overlay,failed.length?"failed":"passed",[...lines,...failed]);
 },batch?.inputs);
}
