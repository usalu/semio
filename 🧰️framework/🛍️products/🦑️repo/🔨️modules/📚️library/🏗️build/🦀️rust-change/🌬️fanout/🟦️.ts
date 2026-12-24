import policy from "../🔣️.json" with {type:"json"};
import {rustTextV1,type RustLanguageV1} from "../📖️texts/🟦️.ts";
import type {RustLocalPortV1} from "../🚦️gate/🟦️.ts";
import type {RustPolicyV1} from "../🟦️.ts";

/** 🌬️ How the crates under check are spread over workers: `inline` (within `gate.maximumCrates`, `gate.parallel` groups at a time), `fanout` (above the cap, up to `gate.fanout.workers` groups at a time), `refused` (more groups than the fleet takes in `gate.fanout.rounds` rounds). The numbers are the policy's, nothing else is declared here.
 * @see ../🧬️schema/🔣️.json */
export type RustFanoutV1=Readonly<{kind:"inline"|"fanout"|"refused";crates:number;groups:number;cap:number;parallel:number;workers:number;rounds:number;maximumGroups:number;maximumCrates:number}>;
/** 📒️ What one group of a fan-out did: its number, the worker that ran it (`local` natively, `none` when nothing ran) and the crates in it that failed. */
export type RustFanoutRowV1=Readonly<{id:number;worker:string;failed:readonly string[]}>;

const rules=policy as RustPolicyV1;

/** 🌬️ Decides how `crates` crates planned as `groups` groups are checked: inline up to the cap, fanned out over the fleet above it as long as the groups fit `workers` x `rounds`, refused beyond (a group count below the bound also bounds the crates, since every group holds at most `groupCrates`). */
export function rustFanoutV1(input:Readonly<{crates:number;groups:number}>,limits:RustPolicyV1=rules):RustFanoutV1{
 const {workers,rounds}=limits.gate.fanout,maximumGroups=workers*rounds,kind=input.crates<=limits.gate.maximumCrates?"inline":input.groups<=maximumGroups?"fanout":"refused";
 return {kind,crates:input.crates,groups:input.groups,cap:limits.gate.maximumCrates,parallel:kind==="fanout"?workers:limits.gate.parallel,workers,rounds,maximumGroups,maximumCrates:maximumGroups*limits.gate.groupCrates};
}

/** 🧺️ One native run that several groups share: its number, how many groups and which crates it holds, and whether this group is the lead (the one that carries a fault of the whole run and the errors of crates outside every group). */
export type RustNativeBatchV1=Readonly<{id:number;groups:number;crates:readonly string[];lead:boolean;workspace:string}>;
/** 🏃️ What a native run answered, with the batch it belonged to. */
export type RustNativeRunV1=Readonly<{exitCode:number;output:string;signal?:string;batch:RustNativeBatchV1}>;
/** 🔌️ The native port of a fan-out: like {@link RustLocalPortV1}, answering with the shared run. */
export type RustNativePortV1=(request:Parameters<RustLocalPortV1>[0])=>Promise<RustNativeRunV1>;

/** 📏️ The most crates one native `cargo check` takes: the free memory (the policy's cap when unknown) over `native.crateMegabytes`, at least one group. */
export function rustNativeBoundV1(freeMegabytes?:number,limits:RustPolicyV1=rules):number{
 const room=freeMegabytes===undefined?limits.gate.memory.capMegabytes:Math.min(limits.gate.memory.capMegabytes,freeMegabytes);
 return Math.max(limits.gate.groupCrates,Math.floor(room/limits.gate.fanout.native.crateMegabytes));
}

/** 🧺️ Merges pending groups into native runs: groups of one Cargo workspace and family (and phase) share a run, in group order, packed until the next group would pass `bound` crates; runs come in order of workspace, family, phase and first group. Returns the indexes of the groups of each run. */
export function rustNativeBatchesV1(groups:readonly Readonly<{workspace:string;family?:string;phase:string;crates:number}>[],bound:number):readonly (readonly number[])[]{
 const keyed=new Map<string,number[]>();
 groups.forEach((group,at)=>{const key=[group.workspace,group.family??"",group.phase].join("\0");keyed.set(key,[...keyed.get(key)??[],at]);});
 const runs:number[][]=[];
 for(const [,members] of [...keyed].sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0)){
  let current:number[]=[],size=0;
  for(const at of members){
   if(current.length>0&&size+groups[at]!.crates>bound){runs.push(current);current=[];size=0;}
   current.push(at);size+=groups[at]!.crates;
  }
  if(current.length>0)runs.push(current);
 }
 return runs;
}

/** 🧵️ The native fallback of a fan-out: groups the fleet declined wait `native.coalesceMilliseconds` for company, then every pending group of one workspace goes into one shared `repo cargo check -p ...` (chunked by {@link rustNativeBoundV1}); runs go one after another, never two cargos here. Each group gets the answer of its run with the batch it was in, so the caller attributes failures per crate; a cancelled signal ends a waiting group and a queued run before it starts, a running batch ends once every group in it is cancelled, and `report` announces each run. */
export function rustNativeBatcherV1(inner:RustLocalPortV1,ports:Readonly<{limits?:RustPolicyV1;freeMegabytes?:()=>number|undefined;sleep?:(milliseconds:number)=>Promise<void>;report?:(batch:RustNativeBatchV1)=>void}>={}):RustNativePortV1{
 const limits=ports.limits??rules,sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>{setTimeout(done,milliseconds);}));
 type Entry=Readonly<{request:Parameters<RustLocalPortV1>[0];done:(run:RustNativeRunV1)=>void;fail:(error:unknown)=>void}>;
 let pending:Entry[]=[],running=false,counter=0;
 const cancelled=()=>Object.assign(Error("cancelled"),{code:"cancelled"});
 const pump=async():Promise<void>=>{
  if(running)return;
  running=true;
  try{
   await sleep(limits.gate.fanout.native.coalesceMilliseconds);
   while(pending.length>0){
    const taken=pending;pending=[];
    const live=taken.filter(entry=>{if(entry.request.signal?.aborted){entry.fail(cancelled());return false;}return true;});
    for(const run of rustNativeBatchesV1(live.map(entry=>({workspace:entry.request.group.workspace,...entry.request.group.family===undefined?{}:{family:entry.request.group.family},phase:entry.request.phase,crates:entry.request.group.crates.length})),rustNativeBoundV1(ports.freeMegabytes?.(),limits))){
     const entries=run.map(at=>live[at]!),lead=entries[0]!,crates=entries.flatMap(entry=>entry.request.group.crates),batch={id:++counter,groups:entries.length,crates,workspace:lead.request.group.workspace};
     if(entries.every(entry=>entry.request.signal?.aborted)){for(const entry of entries)entry.fail(cancelled());continue;}
     const stop=new AbortController(),abandoned=():void=>{if(entries.every(entry=>entry.request.signal?.aborted))stop.abort();};
     for(const entry of entries)entry.request.signal?.addEventListener("abort",abandoned,{once:true});
     try{
      ports.report?.({...batch,lead:true});
      const answer=await inner({...lead.request,group:{...lead.request.group,crates},signal:stop.signal});
      entries.forEach((entry,at)=>entry.done({...answer,batch:{...batch,lead:at===0}}));
     }catch(error){for(const entry of entries)entry.fail(error);}
     finally{for(const entry of entries)entry.request.signal?.removeEventListener("abort",abandoned);}
    }
   }
  }finally{running=false;if(pending.length>0)void pump();}
 };
 return request=>new Promise<RustNativeRunV1>((done,fail)=>{pending.push({request,done,fail});void pump();});
}

/** 📜️ The lines of a fan-out: the summary, then every group with failing crates and the crates it lists (at most `gate.listedFailures` each). */
export function rustFanoutLinesV1(language:RustLanguageV1,rows:readonly RustFanoutRowV1[],limits:RustPolicyV1=rules):readonly string[]{
 const text=(key:Parameters<typeof rustTextV1>[1],values:Record<string,string|number>)=>rustTextV1(language,key,values),failing=rows.filter(row=>row.failed.length>0).sort((a,b)=>a.id-b.id);
 return [text("fanout.line",{groups:rows.length,fleet:rows.filter(row=>row.worker!=="local"&&row.worker!=="none").length,native:rows.filter(row=>row.worker==="local").length,failing:failing.length}),...failing.map(row=>text("fanout.group",{id:row.id,worker:row.worker,count:row.failed.length,crates:row.failed.slice(0,limits.gate.listedFailures).join(", ")+(row.failed.length>limits.gate.listedFailures?", ...":"")}))];
}
