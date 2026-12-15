import {lstat,readdir} from "node:fs/promises";
import {LOOSE_DRAIN_POLICY_V1,createLooseWitnessCacheV1,drainLooseObjectsV1,loadLooseWitnessV1,looseObjectIdV1,localWitnessV1,loosePublishVerdictV1,looseWitnessV1,newLooseDrainBudgetV1,takeLooseDrainV1,type LooseDrainBudgetV1,type LooseDrainPolicyV1,type LooseDrainV1,type LooseWitnessCacheV1,type LooseWitnessV1} from "../🧷️packgate/🪨️loose/🟦️.ts";
import {packDirectoryV1,packPartsV1,readPackAuthorisationV1} from "../🧷️packgate/🟦️.ts";
import {parseHlcV1} from "../../📒️journal/🟦️.ts";
import {absolute,dequeueIdV1,setFile,type ReplicaV1} from "../🟦️.ts";

/** 🪨️ The drain of one replica: the witness and its table cache, the token bucket, the fan-out cursor, when the next step and the next witness read are due, and how many loose objects it drained (unlinked) or absorbed (never written, or found missing and held by a witness). */
type DrainState={cache:LooseWitnessCacheV1;localCache:LooseWitnessCacheV1;witness?:LooseWitnessV1;witnessAt:number;local?:LooseWitnessV1;localAt:number;loading?:Promise<LooseWitnessV1>;budget?:LooseDrainBudgetV1;cursor:number;stepAt:number;drained:number;absorbed:number};
const drains=new WeakMap<ReplicaV1,DrainState>();
const stateOf=(replica:ReplicaV1):DrainState=>{
 let held=drains.get(replica);
 if(held===undefined){held={cache:createLooseWitnessCacheV1(),localCache:createLooseWitnessCacheV1(),witnessAt:-Infinity,localAt:-Infinity,cursor:0,stepAt:-Infinity,drained:0,absorbed:0};drains.set(replica,held);}
 return held;
};

/** 📊️ The counters of the drain of a replica since it opened. */
export type LooseDrainCountsV1=Readonly<{drained:number;absorbed:number;witnessObjects:number;stems:readonly string[]}>;
/** 📊️ Reads the counters of the drain of `replica`. */
export function looseDrainCountsV1(replica:ReplicaV1):LooseDrainCountsV1{
 const state=stateOf(replica);
 return {drained:state.drained,absorbed:state.absorbed,witnessObjects:state.witness?.objects??0,stems:state.witness?.stems??[]};
}

/** 🧾️ The stems of `.git/objects/pack` that may witness loose objects on this machine (`looseWitnessV1`): the fleet register holds `.pack`, `.idx` and `.keep` as puts, this replica applied `.pack` and `.idx` at the register's version or published that version itself (the consolidator's own pack is never applied on its machine), the `.pack` on disk has the register's size, and the consolidator of this machine has not authorised the stem to retire. */
export async function looseWitnessStemsV1(replica:ReplicaV1):Promise<string[]>{
 const {manifest,files,book,settings}=replica,retire=readPackAuthorisationV1(settings.worktree).retire,stems:string[]=[];
 const put=(id:number|undefined):id is number=>id!==undefined&&manifest.operationAt(id)==="put";
 const live=(id:number|undefined):boolean=>put(id)&&((files.live(id)&&files.operationAt(id)==="put"&&files.sameHlcAs(manifest,id))||parseHlcV1(manifest.hlcAt(id)).originId===settings.originId);
 for(const idx of book.packIndexIds()){
  const parts=packPartsV1(book.name(idx));
  if(parts===undefined||parts.extension!=="idx"||parts.stem==="multi-pack-index")continue;
  const pack=book.find(`${packDirectoryV1}${parts.stem}.pack`),keep=book.find(`${packDirectoryV1}${parts.stem}.keep`);
  const size=put(pack)?await lstat(absolute(settings.worktree,book.name(pack))).then(info=>info.isFile()?info.size:-1,()=>-1):-1;
  if(looseWitnessV1({packPut:put(pack),idxPut:put(idx),keepPut:put(keep),packLive:live(pack),idxLive:live(idx),packComplete:put(pack)&&size===manifest.bytes[pack],retireAuthorised:retire.has(parts.stem)}))stems.push(parts.stem);
 }
 return stems.sort();
}

/** 🧾️ The stems of kept packs that only this machine holds (`localWitnessV1`): `.pack`, `.idx` and `.keep` on disk, none of `.pack` or `.idx` a put of the fleet register, not authorised to retire. They absorb queued loose objects and never drain them. */
export async function localWitnessStemsV1(replica:ReplicaV1):Promise<string[]>{
 const {manifest,book,settings}=replica,retire=readPackAuthorisationV1(settings.worktree).retire,stems=new Set<string>();
 const names=await readdir(absolute(settings.worktree,packDirectoryV1.slice(0,-1))).catch(()=>[] as string[]);
 for(const name of names){const parts=packPartsV1(`${packDirectoryV1}${name}`);if(parts!==undefined&&parts.extension==="idx"&&parts.stem!=="multi-pack-index")stems.add(parts.stem);}
 const held=(path:string):boolean=>{const id=book.find(path);return id!==undefined&&manifest.operationAt(id)==="put";};
 const onDisk=(path:string):Promise<boolean>=>lstat(absolute(settings.worktree,path)).then(info=>info.isFile(),()=>false);
 const local:string[]=[];
 for(const stem of [...stems].sort()){
  const path=(extension:string):string=>`${packDirectoryV1}${stem}.${extension}`;
  if(localWitnessV1({packOnDisk:await onDisk(path("pack")),idxOnDisk:await onDisk(path("idx")),keepOnDisk:await onDisk(path("keep")),fleetHolds:held(path("pack"))||held(path("idx")),retireAuthorised:retire.has(stem)}))local.push(stem);
 }
 return local;
}

/** 🔎️ The witness of `replica` at `now`: read again once `witnessMilliseconds` passed since the last read (one read at a time). */
export async function looseWitnessOfV1(replica:ReplicaV1,now:number=replica.settings.now(),signal?:AbortSignal,policy:LooseDrainPolicyV1=LOOSE_DRAIN_POLICY_V1):Promise<LooseWitnessV1>{
 const state=stateOf(replica);
 if(state.witness!==undefined&&now-state.witnessAt<policy.witnessMilliseconds)return state.witness;
 state.loading??=(async()=>{
  try{
   const witness=await loadLooseWitnessV1(replica.settings.worktree,await looseWitnessStemsV1(replica),state.cache,signal);
   state.witness=witness;state.witnessAt=now;
   return witness;
  }finally{state.loading=undefined;}
 })();
 return state.loading;
}

/** 🔎️ The witness of the kept packs that only this machine holds at `now`: read again once `witnessMilliseconds` passed since the last read. */
async function localWitnessOfV1(replica:ReplicaV1,now:number,signal?:AbortSignal,policy:LooseDrainPolicyV1=LOOSE_DRAIN_POLICY_V1):Promise<LooseWitnessV1>{
 const state=stateOf(replica);
 if(state.local===undefined||now-state.localAt>=policy.witnessMilliseconds){state.local=await loadLooseWitnessV1(replica.settings.worktree,await localWitnessStemsV1(replica),state.localCache,signal);state.localAt=now;}
 return state.local;
}

/** 🛡️ Whether a kept pack of this machine (a fleet pack applied here or a pack only this machine holds) contains the loose object `path`: the publish walk never puts such an object (`loosePublishVerdictV1`), whatever its register row says, because a restart gives an absorbed row no live head and the file that is still or again on disk would go out as new on every machine again. */
export async function looseHeldV1(replica:ReplicaV1,path:string,signal?:AbortSignal,policy:LooseDrainPolicyV1=LOOSE_DRAIN_POLICY_V1):Promise<boolean>{
 const oid=looseObjectIdV1(path);
 if(oid===undefined)return false;
 const now=replica.settings.now(),witness=await looseWitnessOfV1(replica,now,signal,policy),local=await localWitnessOfV1(replica,now,signal,policy);
 return loosePublishVerdictV1({path,held:witness.holds(oid)||local.holds(oid)})==="held";
}

/** 🧽️ Marks the loose object `path` as absorbed when the fleet holds it as a put: the applied row becomes a deletion at the register's version, so walks, the trust check and `verify` stop counting a file the pack holds, and the state still agrees with the manifest. A row already absorbed stays untouched (nothing to persist); `true` when the row changed. */
function absorb(replica:ReplicaV1,path:string):boolean{
 const {book,manifest,files}=replica,id=book.find(path);
 if(id===undefined||manifest.operationAt(id)!=="put")return false;
 if(files.live(id)&&files.operationAt(id)==="delete"&&files.sameHlcAs(manifest,id))return false;
 setFile(replica,path,{hlc:manifest.hlcAt(id),operation:"delete",mtimeMs:0,unverified:true as const});
 return true;
}

/** 🪨️ Whether the loose object `path` need not exist here because a kept pack of this machine (a fleet witness or a pack only this machine holds) holds its id; when it does, its applied row is absorbed. Used by the apply (a replicated loose object is never written) and by the heal sweep (a missing one is not queued again). */
export async function absorbLooseV1(replica:ReplicaV1,path:string,signal?:AbortSignal):Promise<boolean>{
 const oid=looseObjectIdV1(path);
 if(oid===undefined)return false;
 const now=replica.settings.now();
 if(!(await looseWitnessOfV1(replica,now,signal)).holds(oid)&&!(await localWitnessOfV1(replica,now,signal)).holds(oid))return false;
 if(absorb(replica,path))stateOf(replica).absorbed++;
 return true;
}

/** 🧺️ Decides every queued loose object that a witness pack of this machine holds, within `budgetMilliseconds`: each one that is not on disk is absorbed (its applied row becomes a deletion at the register's version) and leaves the incoming queue, so a backlog of replicated loose objects costs state rows and no store read or write. A loose object that exists on disk stays queued for the apply. The count of the objects taken out of the queue; `0` when no witness pack exists. */
export async function absorbQueuedLooseV1(replica:ReplicaV1,budgetMilliseconds:number,signal?:AbortSignal):Promise<number>{
 if(replica.queue.size===0)return 0;
 const witness=await looseWitnessOfV1(replica,replica.settings.now(),signal),state=stateOf(replica);
 const local=await loadLooseWitnessV1(replica.settings.worktree,await localWitnessStemsV1(replica),state.localCache,signal);
 if(witness.stems.length===0&&local.stems.length===0)return 0;
 const started=performance.now();
 let taken=0;
 for(const id of replica.queue.snapshot()){
  signal?.throwIfAborted();
  if(performance.now()-started>=budgetMilliseconds)break;
  const path=replica.book.name(id),oid=looseObjectIdV1(path);
  if(oid===undefined||!(witness.holds(oid)||local.holds(oid))||replica.manifest.operationAt(id)!=="put")continue;
  if(await lstat(absolute(replica.settings.worktree,path)).then(()=>true,()=>false))continue;
  if(absorb(replica,path))state.absorbed++;
  dequeueIdV1(replica,id);taken++;
 }
 return taken;
}

/** 🪨️ One paced drain step of `replica`, due every `stepMilliseconds`: refills the bucket, unlinks at most the granted number of witnessed, idle, old loose objects (`drainLooseObjectsV1`), spends only what it unlinked and absorbs every drained row; says `progress` of stage `loose-drain` when it drained something. `undefined` when the step is not due or no witness pack exists. */
export async function drainLooseStepV1(replica:ReplicaV1,now:number=replica.settings.now(),signal?:AbortSignal,policy:LooseDrainPolicyV1=LOOSE_DRAIN_POLICY_V1):Promise<LooseDrainV1|undefined>{
 const state=stateOf(replica);
 if(now<state.stepAt)return undefined;
 state.stepAt=now+policy.stepMilliseconds;
 const witness=await looseWitnessOfV1(replica,now,signal,policy);
 if(witness.stems.length===0)return undefined;
 const refilled=takeLooseDrainV1(state.budget??newLooseDrainBudgetV1(now),now,0,policy).budget,granted=Math.floor(refilled.credit/policy.windowMilliseconds);
 state.budget=refilled;
 if(granted===0)return {examined:0,drained:0,directories:0,cursor:state.cursor};
 const step=await drainLooseObjectsV1(replica.settings.worktree,{witness,take:granted,cursor:state.cursor,now,policy,signal,queued:path=>replica.queue.has(path),drained:path=>absorb(replica,path)});
 state.budget=takeLooseDrainV1(refilled,now,step.drained,policy).budget;
 state.cursor=step.cursor;state.drained+=step.drained;
 if(step.drained>0)replica.say({event:"progress",stage:"loose-drain",count:step.drained,done:state.drained,total:witness.objects});
 return step;
}
