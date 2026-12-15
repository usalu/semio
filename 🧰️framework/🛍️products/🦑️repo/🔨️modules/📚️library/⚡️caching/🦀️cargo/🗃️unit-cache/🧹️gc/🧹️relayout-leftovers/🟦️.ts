import {readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {lanePathsV1} from "../../🧵️lane/🟦️.ts";
import {temporariesHoldersV1} from "../🗑️temporaries/🟦️.ts";
import {UNIT_POLICY_V1} from "../🧱️units/🟦️.ts";
import {allocatedCargoBytesV1,removeCargoGcTreeV1,type CargoGcControlV1} from "../📏️tree/🟦️.ts";

const cache=UNIT_CACHE_POLICY_V1,policy=cache.relayoutLeftovers,laneName=/^[a-z0-9]{1,12}$/u,byText=(left:string,right:string)=>left<right?-1:left>right?1:0;
/** 📐️ The authored bound of the aside directories an interrupted re-layout leaves.
 * @see ../../🧬️schema/🔣️.json */
export const RELAYOUT_LEFTOVERS_POLICY_V1=policy;
/** 🧹️ One aside directory of an interrupted re-layout: its lane, when anything below it last changed, and whether a live holder or a holder of unknown state records itself in it. */
export type RelayoutLeftoverV1=Readonly<{path:string;lane:string;touchedMs:number;held:boolean}>;
/** 🧮️ Plans which aside directories go: those untouched for `staleMilliseconds` without a holder, oldest first. Pure and deterministic.
 * @see ./🧪️tests/🟦️.ts */
export function planRelayoutLeftoversV1(input:Readonly<{nowMs:number;leftovers:readonly RelayoutLeftoverV1[]}>,override:Partial<typeof policy>={}):string[]{
 const stale=input.nowMs-{...policy,...override}.staleMilliseconds;
 return input.leftovers.filter(row=>!row.held&&row.touchedMs<=stale).sort((left,right)=>left.touchedMs-right.touchedMs||byText(left.path,right.path)).map(row=>row.path);
}
const newestDirectoryMs=(root:string):number=>{
 let newest=0;const stack=[root];
 while(stack.length){
  const directory=stack.pop()!;
  try{newest=Math.max(newest,Math.floor(statSync(directory).mtimeMs));for(const entry of readdirSync(directory,{withFileTypes:true}))if(entry.isDirectory())stack.push(join(directory,entry.name));}catch{}
 }
 return newest;
};
/** 🔭️ Reads the aside directories below the lanes of a cache root `root` (`<root>/<lanes>/.relayout-<lane>`), read-only. A holder marker of the moved lane that names a running process, or cannot be read, holds it. */
export function measureRelayoutLeftoversV1(root:string,alive?:Parameters<typeof temporariesHoldersV1>[1]):RelayoutLeftoverV1[]{
 const base=join(root,cache.layout.lanes);let names:string[];try{names=readdirSync(base);}catch{return[];}
 return names.filter(name=>name.startsWith(policy.prefix)&&laneName.test(name.slice(policy.prefix.length))).sort(byText).map(name=>{
  const lane=name.slice(policy.prefix.length),path=join(base,name),live=lanePathsV1(root,lane).live;
  return{path,lane,touchedMs:newestDirectoryMs(path),held:temporariesHoldersV1(join(path,cache.layout.live),alive).length>0||temporariesHoldersV1(live,alive).length>0};
 });
}
/** 📊️ What a collection did or, in a dry run, would do. */
export type RelayoutLeftoversResultV1=Readonly<{dryRun:boolean;leftovers:number;removed:number;freedBytes:number}>;
/** 🧹️ Removes the stale aside directories of an interrupted re-layout below the cache root `root`, in the collector order right after the compiler temporaries (garbage no build reads). Liveness is read again right before each removal; removal stops as soon as `satisfied()` says the need is met. */
export async function collectRelayoutLeftoversV1(root:string,options:CargoGcControlV1&Readonly<{dryRun:boolean;nowMs?:number;satisfied?:()=>boolean;alive?:Parameters<typeof temporariesHoldersV1>[1];maximumEntries?:number}>):Promise<RelayoutLeftoversResultV1>{
 const nowMs=options.nowMs??Date.now(),measured=measureRelayoutLeftoversV1(root,options.alive),planned=planRelayoutLeftoversV1({nowMs,leftovers:measured});
 let removed=0,freedBytes=0,done=0;
 for(const path of planned){
  options.signal?.throwIfAborted();
  if(options.satisfied?.()===true&&options.dryRun!==true)break;
  const bytes=await allocatedCargoBytesV1(path,options.maximumEntries??UNIT_POLICY_V1.maximumEntriesPerUnit,options);
  if(options.dryRun!==true){
   const again=measureRelayoutLeftoversV1(root,options.alive).find(row=>row.path===path);
   if(again===undefined||planRelayoutLeftoversV1({nowMs,leftovers:[again]}).length===0)continue;
   await removeCargoGcTreeV1(path,options,root);
  }
  removed++;freedBytes+=Number.isSafeInteger(bytes)?bytes:0;await options.progress?.(++done,planned.length,"remove",path);
 }
 return Object.freeze({dryRun:options.dryRun,leftovers:measured.length,removed,freedBytes});
}
