import{readFileSync}from"node:fs";
import{join}from"node:path";
import{fleetCollectRefusalV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import{compileIgnoreV1,sharedV1}from"../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import meshSchema from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json"with{type:"json"};
import{buildOutputsCollectV1,buildOutputsListV1,buildOutputsPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs";
import type{BuildOutputsPolicyV1,BuildOutputsPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs";
import pressure from"../🧯️pressure/🔣️.json"with{type:"json"};

/** 🏗️ The declared rule of the build-output class: the output names, the age, the log size and the bounds, read from the mesh schema (`Policy.disk.buildOutputs`) that the disk collector of the fleet gate reads too, so one declaration drives both.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json */
export const BUILD_OUTPUTS_POLICY_V1:BuildOutputsPolicyV1=meshSchema.definitions.Policy.const.disk.buildOutputs;

/** ⏳️ The rule of one run: a run a person asked for takes the declared age, a run the machine started itself waits the longer age of the pressure rule, so an output somebody still reads is not built anew.
 * @see ../🧯️pressure/🔣️.json */
export const buildOutputsPolicyV1=(unattended:boolean):BuildOutputsPolicyV1=>unattended?{...BUILD_OUTPUTS_POLICY_V1,ageMilliseconds:Math.max(BUILD_OUTPUTS_POLICY_V1.ageMilliseconds,pressure.buildOutputsAgeMilliseconds)}:BUILD_OUTPUTS_POLICY_V1;

/** 🏗️ The ports of this machine for the class: the replica boundary decides what is shared (`sharedV1` of the compiled root `.gitignore`, the very matcher the replica scanner uses), git says what is tracked, `lsof` or `/proc` what a process holds, `remove` deletes a tree. */
export function realBuildOutputsPortsV1(root:string):BuildOutputsPortsV1{
 const base=buildOutputsPortsV1(root);
 let ignore:ReturnType<typeof compileIgnoreV1>|undefined;
 try{ignore=compileIgnoreV1(readFileSync(join(root,".gitignore"),"utf8"));}catch{ignore=undefined;}
 return{...base,ignored:rows=>ignore===undefined?null:new Set(rows.filter(row=>!sharedV1(row.rel,row.kind==="directory",ignore!)).map(row=>row.rel))};
}

const group=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectKeptV1[]=>{
 const kept=new Map<string,{count:number;bytes:number}>();
 for(const row of rows){const old=kept.get(row.reason)??{count:0,bytes:0};kept.set(row.reason,{count:old.count+1,bytes:old.bytes+row.bytes});}
 return[...kept].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));
};
const biggest=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectItemV1[]=>[...rows].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1));

/** 🏗️ The `build-outputs` class: removes the build outputs the replica does not share (`dist`, `cargo-artifacts-*`, `pkg` beside a `Cargo.toml`, `.lake/build`) and the oversized logs in ignored or ticket output places that nothing wrote for the declared age, and that no process holds; never a tracked or replicated path. A dry run lists what it would remove and removes nothing; every row of the walk advances the progress and the signal ends it between rows. What stays is reported with its bytes and its reason (`young`, `held`, `replicated`, `tracked`, ...). Without git's answer nothing is removed and the class refuses with `build-outputs-unverified`.
 * @see ./🧪️tests/🟦️.ts */
export async function collectBuildOutputsV1(root:string,ports:BuildOutputsPortsV1,options:Readonly<{dryRun:boolean;signal:AbortSignal;advance():void;nowMs?:number;policy?:BuildOutputsPolicyV1}>):Promise<FleetCollectClassOutcomeV1>{
 const policy=options.policy??BUILD_OUTPUTS_POLICY_V1;
 options.signal.throwIfAborted();
 const listed=buildOutputsListV1(root,policy,ports,{cancelled:()=>options.signal.aborted});
 options.signal.throwIfAborted();
 if(listed.unverified)return{bytes:0,refusal:fleetCollectRefusalV1("build-outputs-unverified")};
 const done=buildOutputsCollectV1(root,policy,options.nowMs??Date.now(),ports,{eligible:listed.rows,dryRun:options.dryRun,cancelled:()=>options.signal.aborted,progress:()=>options.advance()});
 options.signal.throwIfAborted();
 const taken=done.rows.filter(row=>row.state==="removed"||row.state==="would-remove").map(row=>({path:row.rel,bytes:row.bytes,reason:row.kind==="log"?"build-log":"build-output"}));
 const kept=[...done.rows.filter(row=>row.state==="kept"||row.state==="failed").map(row=>({path:row.rel,bytes:row.bytes,reason:row.reason??"remove-failed"})),...listed.excluded.map(row=>({path:row.rel,bytes:0,reason:row.reason}))];
 return{bytes:done.bytes,kept:group(kept),keptItems:biggest(kept),items:biggest(taken)};
}
