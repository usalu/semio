import {existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join,posix,relative,sep} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {cargoLockManifestsV1} from "../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import {cargoLockMemberManifestsV1} from "../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/members.ts";
import limitsPolicy from "../../../🚧️limits/🔣️.json" with {type:"json"};
import {asynchronousLimitsInventoryV1} from "../../../🚧️limits/📁️inventory/🟦️.ts";
import {limitsAllRootsV1} from "../../../🚧️limits/🟦️.ts";
import {lockCheckV1} from "../../../🚧️limits/🔒️lock/🟦️.ts";
import {landCheckoutV1,landChangesetV1,landDeleteV1,landHashV1,readLandStageV1} from "../../🟦️.ts";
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

type Table=Record<string,any>;
const rule=STAGE_LOCK_PROTOCOL_V1;
const read=(root:string,path:string):Table|undefined=>{try{return runtimeParseTomlV1(readFileSync(join(root,path),"utf8")) as Table;}catch{return undefined;}};
const isManifest=(path:string):boolean=>posix.basename(path)===rule.manifest;
const relativeV=(root:string,path:string):string=>relative(root,path).split(sep).join("/");

/** 🪡️ The manifests of the members of one workspace (a lone package is its own member), as checkout-relative paths of the manifests that exist; `*` globs and `exclude` as Cargo reads them.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html */
export function stageLockMembersV1(root:string,directory:string,manifest:Table,inventory?:readonly string[]):readonly string[]{
 const space=manifest.workspace as Table|undefined,own=posix.join(directory,rule.manifest);
 if(space===undefined)return [own];
 const members=cargoLockMemberManifestsV1(root,directory,space,inventory);
 return manifest.package===undefined?members:[...new Set([own,...members])].sort();
}

/** 🫧️ The workspaces of one tree and the manifests that decide each lock: every workspace root, every lone package with a lock, and every `extra` manifest that no root owns; the inputs are the members, their path dependencies, the owning roots and the Cargo configuration.
 * @see ../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts the input closure of one lock */
export function stageLockWorkspacesV1(root:string,manifests:readonly string[],extra:readonly string[]=[]):ReadonlyMap<string,Readonly<{members:readonly string[];inputs:ReadonlySet<string>}>>{
 const found=new Map<string,readonly string[]>(),owned=new Set<string>(),parsed=new Map<string,Table|undefined>();
 for(const path of manifests){
  const manifest=read(root,path);parsed.set(path,manifest);
  if(manifest?.workspace!==undefined){const members=stageLockMembersV1(root,posix.dirname(path),manifest,manifests);found.set(posix.dirname(path),members);for(const member of members)owned.add(member);}
 }
 for(const path of manifests){
  const directory=posix.dirname(path);
  if(found.has(directory)||parsed.get(path)===undefined)continue;
  if(existsSync(join(root,directory,rule.lock))||(extra.includes(path)&&!owned.has(path)))found.set(directory,[path]);
 }
 return new Map([...found].sort(([left],[right])=>left<right?-1:1).map(([directory,members])=>[directory,{members,inputs:new Set(cargoLockManifestsV1(join(root,directory),members.map(path=>join(root,path))).map(path=>relativeV(root,path)).filter(path=>!path.startsWith("..")))}]));
}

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
const tail=(output:string):string=>output.split("\n").filter(Boolean).slice(-3).join(" | ").slice(0,300);

/** 🔐️ `repo stage lock`: regenerates, inside the overlay of the stage, the Cargo.lock of every workspace whose manifests the stage changes, adds or deletes (the path-dependency closure of the workspace, read from the overlay and, for deletions, from the live tree) with the offline Cargo ingress command of the protocol, one workspace after the other with a progress line each and cancellation between and during the calls; every lock must then resolve its manifests (the lock check of `repo limits`). Only when all of that holds are the locks written into the stage (a new base per live lock, a staged deletion for the lock of a vanished workspace), so a later `repo land` applies manifests and locks atomically; a failed or cancelled run stages nothing.
 * @see ../../🟦️.ts landCheckoutV1 the staging of a base */
export async function stageLockV1(request:StageRunRequestV1,ports:StageLockPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),seconds=():number=>Math.round((now()-begin)/100)/10;
 const answer=(overlay:string,status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"lock",stage:request.directory,overlay,status,seconds:seconds(),lines});
 if(request.files.length)throw refuseStageRunV1("usage","lock.files");
 const early=landChangesetV1(request.directory);
 if(!early.entries.some(entry=>isManifest(entry.path)))return answer("","passed",[text("none.lock")]);
 return withStageOverlayV1(request,ports,async(overlay,changeset)=>{
  const entries=changeset.entries.filter(entry=>isManifest(entry.path)),changed=entries.map(entry=>entry.path),deleted=entries.filter(entry=>entry.op==="delete").map(entry=>entry.path);
  notice(text("progress.lock.scan"));
  const inventory=async(root:string)=>(await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),limitsPolicy,request.signal)).manifests;
  const here=stageLockWorkspacesV1(overlay,await inventory(overlay),changed.filter(path=>existsSync(join(overlay,path)))),there=deleted.length?stageLockWorkspacesV1(request.root,await inventory(request.root)):new Map<string,{inputs:ReadonlySet<string>;members:readonly string[]}>();
  const plan=stageLockPlanV1(here,there,changed,deleted,path=>existsSync(join(overlay,path)));
  notice(text("progress.lock.affected",{affected:plan.regenerate.length+plan.remove.length,total:plan.total}));
  if(!plan.regenerate.length&&!plan.remove.length)return answer(overlay,"passed",[text("none.lock")]);
  const lines:string[]=[],run=ports.cargo??stageCargoIngressV1,environment=stageCargoEnvironmentV1(request),store=rule.store,configuration=STAGE_CARGO_PROTOCOL_V1.defaultConfiguration;
  for(const [index,workspace] of plan.regenerate.entries()){
   if(request.signal?.aborted)return answer(overlay,"cancelled",lines);
   notice(text("progress.lock",{index:index+1,count:plan.regenerate.length,workspace}));
   const manifest=posix.join(workspace,rule.manifest);
   let outcome:Awaited<ReturnType<typeof stageCargoIngressV1>>;
   try{outcome=await run({overlay,store,configuration,arguments:rule.arguments.map(argument=>argument.replace("{manifest}",manifest)),environment,...request.signal?{signal:request.signal}:{}});}
   catch(error){if(request.signal?.aborted)return answer(overlay,"cancelled",lines);throw error;}
   if(outcome.status!==0)return answer(overlay,"failed",[...lines,text("lock.failed",{workspace,status:outcome.status??"-",detail:tail(outcome.output)})]);
  }
  const unresolved=lockCheckV1(overlay,[...new Set(plan.regenerate.flatMap(workspace=>here.get(workspace)?.members??[]))]);
  if(unresolved.length)return answer(overlay,"failed",unresolved.map(finding=>text("lock.unresolved",{file:finding.file,item:finding.item,code:finding.code})));
  const directory=request.directory,staged=new Set(readLandStageV1(directory).deletes);
  for(const workspace of plan.regenerate){
   const path=posix.join(workspace,rule.lock),bytes=readFileSync(join(overlay,path)),held=existsSync(join(request.root,path))?readFileSync(join(request.root,path)):undefined;
   if(held!==undefined&&landHashV1(held)===landHashV1(bytes)&&!existsSync(join(directory,"tree",path))){lines.push(text("lock.current",{path}));continue;}
   landCheckoutV1(request.root,directory,[path],{lane:"",title:""},request.root);atomic(join(directory,"tree",path),bytes);lines.push(text("lock.staged",{path}));
  }
  for(const workspace of plan.remove){
   const path=posix.join(workspace,rule.lock);
   if(!existsSync(join(request.root,path))||staged.has(path)){lines.push(text("lock.current",{path}));continue;}
   landDeleteV1(request.root,directory,[path],request.root);lines.push(text("lock.deleted",{path}));
  }
  return answer(overlay,"passed",lines);
 });
}
