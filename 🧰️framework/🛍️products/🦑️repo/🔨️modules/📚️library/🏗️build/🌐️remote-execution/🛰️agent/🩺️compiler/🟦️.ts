import {existsSync} from "node:fs";
import type {OffloadWorkerOfferV1} from "../../🚀️offload/🧰️toolchain/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};

/** 🧰️ What the compiler watch needs from the machine: whether a path exists, a fresh detection of the offer, the clock and what to do when a changed offer is found. */
export type CompilerWatchPortsV1=Readonly<{exists?:(path:string)=>boolean;detect:()=>OffloadWorkerOfferV1|undefined;now?:()=>number;recheckMilliseconds?:number;changed:()=>void}>;

const usable=(offer:OffloadWorkerOfferV1|undefined,exists:(path:string)=>boolean):boolean=>offer!==undefined&&offer.toolchain.targets.length>0&&Object.values(offer.tools).every(tool=>exists(tool.path));

/** 🩺️ The readiness of a worker's compiler, judged on every probe: ready while the offer it registered with is whole; when it is not (a toolchain updated or moved away) the machine is detected again at most every `recheckMilliseconds`, and a whole offer found then makes `changed` run (the agent joins again with the new identity) instead of leaving the worker not ready until somebody restarts it.
 * @see ./🔣️.json */
export function createCompilerWatchV1(offer:OffloadWorkerOfferV1|undefined,ports:CompilerWatchPortsV1):()=>boolean{
 const exists=ports.exists??existsSync,now=ports.now??Date.now,every=ports.recheckMilliseconds??policy.recheckMilliseconds;
 let checkedAt=-Infinity;
 return ()=>{
  if(usable(offer,exists))return true;
  if(now()-checkedAt<every)return false;
  checkedAt=now();
  if(usable(ports.detect(),exists))ports.changed();
  return false;
 };
}
