import {lstat,readFile,stat} from "node:fs/promises";
import {join} from "node:path";
import type {HealthFindingV1} from "../../../🛡️resilience/🟦️.ts";
import type {ReplicaV1} from "../../🟦️.ts";
import {MODULE_HOLD_POLICY_V1,ModuleHoldV1,moduleEligibleV1,moduleHoldTextV1,parseModuleV1,syntaxEligibleV1,syntaxErrorV1,type ModuleDecisionV1} from "../🟦️.ts";

/** ⚙️ What a test or an operator may change of the module hold: switch it off or shorten the bound. */
export type ModuleHoldOptionsV1=Readonly<{enabled?:boolean;holdMilliseconds?:number}>;
type Holder={readonly hold:ModuleHoldV1;readonly enabled:boolean;readonly stamps:Map<string,string>;readonly announced:Set<string>;order:string[]|undefined;cursor:number;revision:number;scan:{ids:number[];at:number;found:string[];revision:number}|undefined};
const holders=new WeakMap<ReplicaV1,Holder>();
/** 🔁️ How many importers of a lost name one changed module re-reads from disk before it is held: an importer fixed a moment ago releases the module in the same turn. */
const MODULE_IMPORTER_ROUNDS=8;

/** 🔌️ Gives a replica its module hold; every replica of the TypeScript daemon has one unless it is switched off. */
export function attachModuleHoldV1(replica:ReplicaV1,options?:ModuleHoldOptionsV1):void{
 holders.set(replica,{hold:new ModuleHoldV1({...MODULE_HOLD_POLICY_V1,...options?.holdMilliseconds===undefined?{}:{holdMilliseconds:options.holdMilliseconds}}),enabled:options?.enabled!==false&&process.env.SEMIO_MODULE_HOLD!=="off",stamps:new Map(),announced:new Set(),order:undefined,cursor:0,revision:-1,scan:undefined});
}

const onDisk=(replica:ReplicaV1,path:string):string=>join(replica.settings.worktree,...path.split("/"));
const present=(replica:ReplicaV1,path:string):Promise<boolean>=>lstat(onDisk(replica,path)).then(()=>true,()=>false);
const both=(key:string,variables:Readonly<Record<string,string|number>>):string=>`${moduleHoldTextV1("en",key,variables)} / ${moduleHoldTextV1("de",key,variables)}`;

/** 📣️ Raises the events of a decision (one `module-held` per hold, one `module-forced` per forced publish) and tells whether the file waits. */
function announce(replica:ReplicaV1,holder:Holder,path:string,decision:ModuleDecisionV1):boolean{
 const heldKey=`module-held:${path}`,forcedKey=`module-forced:${path}`,variables={path,detail:decision.detail??"",importer:decision.importer??"",seconds:Math.round(holder.hold.policy.holdMilliseconds/1000)};
 if(decision.action==="hold"){
  if(!holder.announced.has(heldKey)){holder.announced.add(heldKey);replica.say({event:"module-held",path,reason:decision.reason,message:both(`event.module-held.${decision.reason}`,variables)});}
  return true;
 }
 holder.announced.delete(heldKey);
 if(decision.action==="force"&&!holder.announced.has(forcedKey)){holder.announced.add(forcedKey);replica.say({event:"module-forced",path,reason:decision.reason,message:both(`event.module-forced.${decision.reason}`,variables)});}
 if(decision.action==="pass")holder.announced.delete(forcedKey);
 return false;
}

/** 🛑️ Tells whether a changed module is held back this turn: it lost an export that another module still imports, or imports a relative target that does not exist, and the hold bound has not passed. It reads this one file and asks the disk about its few probes, so the cost grows with the changed file only; a module past the bound is let through with a `module-forced` event and a health finding. */
export async function moduleHeldV1(replica:ReplicaV1,entry:Readonly<{path:string;bytes:number}>):Promise<boolean>{
 const holder=holders.get(replica);
 if(holder===undefined||!holder.enabled)return false;
 const isModule=moduleEligibleV1(entry.path,entry.bytes,holder.hold.policy),checked=syntaxEligibleV1(entry.path,entry.bytes,holder.hold.policy);
 if(!isModule&&!checked)return false;
 let text:string;
 try{text=await readFile(onDisk(replica,entry.path),"utf8");}catch{return false;}
 const error=checked?syntaxErrorV1(entry.path,text,holder.hold.policy):null;
 if(error!==null||!isModule)return announce(replica,holder,entry.path,holder.hold.decideSyntax(entry.path,error,replica.settings.now()));
 const facts=parseModuleV1(text),found=new Set<string>();
 await Promise.all(holder.hold.index.probes(entry.path,facts).map(async probe=>{if(await present(replica,probe))found.add(probe);}));
 let decision=holder.hold.decide(entry.path,facts,probe=>found.has(probe),replica.settings.now());
 for(let round=0;round<MODULE_IMPORTER_ROUNDS&&decision.action==="hold"&&decision.reason==="lost-export"&&decision.importer!==null;round++){
  try{holder.hold.index.observe(decision.importer,parseModuleV1(await readFile(onDisk(replica,decision.importer),"utf8")));}catch{break;}
  const next=holder.hold.decide(entry.path,facts,probe=>found.has(probe),replica.settings.now());
  const same=next.action===decision.action&&next.reason===decision.reason&&next.detail===decision.detail&&next.importer===decision.importer;
  decision=next;
  if(same)break;
 }
 const heldKey=`module-held:${entry.path}`,forcedKey=`module-forced:${entry.path}`,variables={path:entry.path,detail:decision.detail??"",importer:decision.importer??"",seconds:Math.round(holder.hold.policy.holdMilliseconds/1000)};
 if(decision.action==="hold"){
  if(!holder.announced.has(heldKey)){holder.announced.add(heldKey);replica.say({event:"module-held",path:entry.path,reason:decision.reason,message:both(`event.module-held.${decision.reason}`,variables)});}
  return true;
 }
 holder.announced.delete(heldKey);
 if(decision.action==="force"&&!holder.announced.has(forcedKey)){holder.announced.add(forcedKey);replica.say({event:"module-forced",path:entry.path,reason:decision.reason,message:both(`event.module-forced.${decision.reason}`,variables)});}
 if(decision.action==="pass")holder.announced.delete(forcedKey);
 return false;
}

/** 🧵️ How many published paths one turn decodes while it rebuilds the module order after the first build: the rebuild spreads over turns instead of decoding every known path in one. */
const MODULE_RESCAN_SLICE=64;

/** 🧵️ Reads one bounded slice of the published modules into the importer index, resuming where the last turn stopped and starting again after the last row; a module whose published stamp did not change since it was read costs one table lookup. */
export async function moduleWarmV1(replica:ReplicaV1):Promise<void>{
 const holder=holders.get(replica);
 if(holder===undefined||!holder.enabled)return;
 const policy=holder.hold.policy;
 const finished=holder.order===undefined||holder.cursor>=holder.order.length;
 if(finished&&holder.scan===undefined&&holder.order!==undefined&&holder.revision===replica.folds.writes)holder.cursor=0;
 else if(finished&&holder.scan===undefined){
  const ids:number[]=[];
  for(const id of replica.files.ids())if(replica.files.operationAt(id)==="put")ids.push(id);
  holder.scan={ids,at:0,found:[],revision:replica.folds.writes};
 }
 if(holder.scan!==undefined){
  const scan=holder.scan,limit=holder.order===undefined?scan.ids.length:scan.at+MODULE_RESCAN_SLICE;
  try{
   while(scan.at<scan.ids.length&&scan.at<limit){const name=replica.book.name(scan.ids[scan.at++]!);if(moduleEligibleV1(name,0,policy))scan.found.push(name);}
  }catch{scan.at=scan.ids.length;}
  if(scan.at>=scan.ids.length){holder.order=scan.found;holder.cursor=0;holder.revision=scan.revision;holder.scan=undefined;}
 }
 if(holder.order===undefined)return;
 let visits=0,reads=0;
 while(holder.cursor<holder.order.length&&visits<policy.warmVisits&&reads<policy.warmFiles){
  const path=holder.order[holder.cursor++]!;
  visits++;
  const state=replica.files.get(path);
  if(state?.operation!=="put"||state.bytes===undefined||state.mtimeMs===undefined||!moduleEligibleV1(path,state.bytes,policy))continue;
  const stamp=`${state.mtimeMs}:${state.bytes}`;
  if(holder.stamps.get(path)===stamp)continue;
  reads++;
  try{
   const facts=parseModuleV1(await readFile(onDisk(replica,path),"utf8"));
   holder.hold.index.observe(path,facts);
   if((await stat(onDisk(replica,path))).mtimeMs===state.mtimeMs)holder.hold.index.commit(path,facts);
   holder.stamps.set(path,stamp);
  }catch{}
 }
}

/** 🩺️ The findings of the modules this replica published inconsistent after the hold bound. */
export function moduleFindingsV1(replica:ReplicaV1):readonly HealthFindingV1[]{
 const holder=holders.get(replica);
 return holder===undefined?[]:holder.hold.findings(replica.settings.originId,replica.settings.now());
}

/** 🗑️ Tells whether the delete of a module is held back this turn: a module that still exists on disk imports it and the hold bound has not passed. Only the index and the few importers are asked; a delete that is not a module costs nothing. */
export async function moduleDeleteHeldV1(replica:ReplicaV1,path:string):Promise<boolean>{
 const holder=holders.get(replica);
 if(holder===undefined||!holder.enabled||!moduleEligibleV1(path,0,holder.hold.policy))return false;
 const importers=holder.hold.index.probes(path,{exports:[],open:false,imports:[]}),found=new Set<string>();
 await Promise.all(importers.map(async probe=>{if(await present(replica,probe))found.add(probe);}));
 let decision=holder.hold.decideDelete(path,probe=>found.has(probe),replica.settings.now());
 for(let round=0;round<MODULE_IMPORTER_ROUNDS&&decision.action==="hold"&&decision.importer!==null;round++){
  const importer=decision.importer;
  try{holder.hold.index.observe(importer,parseModuleV1(await readFile(onDisk(replica,importer),"utf8")));}catch{break;}
  const next=holder.hold.decideDelete(path,probe=>found.has(probe),replica.settings.now());
  const same=next.action===decision.action&&next.importer===decision.importer;
  decision=next;
  if(same)break;
 }
 const heldKey=`module-held:${path}`,forcedKey=`module-forced:${path}`,variables={path,detail:"",importer:decision.importer??"",seconds:Math.round(holder.hold.policy.holdMilliseconds/1000)};
 if(decision.action==="hold"){
  if(!holder.announced.has(heldKey)){holder.announced.add(heldKey);replica.say({event:"module-held",path,reason:decision.reason,message:both(`event.module-held.${decision.reason}`,variables)});}
  return true;
 }
 holder.announced.delete(heldKey);
 if(decision.action==="force"&&!holder.announced.has(forcedKey)){holder.announced.add(forcedKey);replica.say({event:"module-forced",path,reason:decision.reason,message:both(`event.module-forced.${decision.reason}`,variables)});}
 if(decision.action==="pass")holder.announced.delete(forcedKey);
 return false;
}
