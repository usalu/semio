import {createHash} from "node:crypto";
import {readFileSync,readdirSync} from "node:fs";
import {cpus,loadavg} from "node:os";
import {createRequire} from "node:module";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import type {BrokenPolicyV1} from "../🟦️.ts";

const rules=policy as BrokenPolicyV1;

/** 🌡️ The sampling module loads on the first read of this machine, so a light command that only imports the sweep never loads the host capacity group. */
const availableBytes=():number=>(createRequire(import.meta.url)("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts") as {hostAvailableOrFreeBytesV1:()=>number}).hostAvailableOrFreeBytesV1();

/** 🛰️ One machine as the sweep sees it: ready (fresh beat of its ready role), and idle (ready, calm warden, enough free memory and, for this machine, a low load). */
export type BrokenPeerV1=Readonly<{origin:string;ready:boolean;idle:boolean;availableMegabytes?:number;why?:string}>;
/** 🔌️ What is known about this machine itself. */
export type BrokenSelfV1=Readonly<{origin:string;load:number;cores:number;freeMegabytes:number}>;

const readJson=(file:string):Record<string,any>|undefined=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};

/** 🧑‍🤝‍🧑️ This machine as the sweep sees it: load per core of the last minute and free memory from the operating system. */
export const brokenSelfV1=(origin:string):BrokenSelfV1=>({origin,load:loadavg()[0]??0,cores:Math.max(1,cpus().length),freeMegabytes:Math.floor(availableBytes()/1048576)});

/** 🛰️ Reads the machines of the fleet store (`origins/<origin>/ready.json` and `memory.json`): a machine is idle when its ready role beat inside the declared window, its warden is calm without hold at normal pressure with fresh numbers and enough free memory; this machine is also idle only below the declared load per core. A folder with neither file (a machine that only publishes a board) is no machine; nothing readable means no peers (the caller then sweeps alone). */
export function brokenPeersV1(store:string,nowMs:number,self:BrokenSelfV1,limits:BrokenPolicyV1=rules):readonly BrokenPeerV1[]{
 const directory=join(store,...limits.store.directory),rows:BrokenPeerV1[]=[],shard=limits.shard;let names:string[]=[];
 try{names=readdirSync(directory);}catch{}
 for(const origin of names.sort()){
  const state=readJson(join(directory,origin,shard.readyFile)),memory=readJson(join(directory,origin,shard.memoryFile));
  if(state===undefined&&memory===undefined)continue;
  const ready=state?.state==="ready"&&state.ready===true&&nowMs-Number(state.updatedMs??0)<=Number(state.beatMilliseconds??120000)*shard.beatFactor;
  const fresh=memory!==undefined&&nowMs-Number(memory.atMs??0)<=shard.staleMemorySeconds*1000,calm=fresh&&memory!.level==="calm"&&memory!.hold!==true&&memory!.host?.pressure==="normal";
  const available=fresh&&typeof memory!.host?.availableMegabytes==="number"?Number(memory!.host.availableMegabytes):undefined;
  const loaded=origin===self.origin&&self.load/self.cores>shard.loadPerCore;
  const why=!ready?"not-ready":!fresh?"memory-stale":!calm?"not-calm":available===undefined||available<shard.minimumFreeMegabytes?"low-memory":loaded?"loaded":undefined;
  rows.push({origin,ready,idle:why===undefined,...available===undefined?{}:{availableMegabytes:available},...why===undefined?{}:{why}});
 }
 if(rows.length&&!rows.some(row=>row.origin===self.origin)){
  const loaded=self.load/self.cores>shard.loadPerCore;
  rows.push({origin:self.origin,ready:false,idle:false,availableMegabytes:self.freeMegabytes,why:loaded?"loaded":"not-ready"});
 }
 return rows;
}

/** 🎲️ The machine that owns a unit: highest-random-weight over the idle machines (the same answer on every machine, and only the units of a leaving machine move). */
export function brokenOwnerV1(unit:string,origins:readonly string[]):string|undefined{
 let best:string|undefined,top="";
 for(const origin of origins){const weight=createHash("sha256").update(unit+"\0"+origin).digest("hex");if(weight>top){best=origin;top=weight;}}
 return best;
}

/** ✂️ Splits the units that are ready to check into the ones this machine takes and the ones it leaves: with no peers known it takes all; otherwise it takes the units it owns among the idle machines, and any unit nobody checked for the declared takeover time after its quiet period (so a fully busy fleet still gets answers, at the lowest priority). */
export function brokenShareV1(keys:readonly string[],stamps:Readonly<Record<string,number>>,self:string,peers:readonly BrokenPeerV1[],nowMs:number,limits:BrokenPolicyV1=rules):Readonly<{mine:readonly string[];left:readonly string[]}>{
 const idle=peers.filter(peer=>peer.idle).map(peer=>peer.origin),mine:string[]=[],left:string[]=[],wait=(limits.sweep.quietSeconds+limits.shard.takeoverSeconds)*1000;
 for(const key of keys){
  if(peers.length===0||brokenOwnerV1(key,idle)===self||nowMs-(stamps[key]??nowMs)>=wait)mine.push(key);else left.push(key);
 }
 return {mine,left};
}

/** 🧮️ How many compiler jobs a check may run at once: the declared memory cap (at most the free memory minus the reserve) divided by the per-unit memory ceiling, at least one; unknown free memory means one. */
export function brokenJobsV1(availableMegabytes:number|undefined,limits:BrokenPolicyV1=rules):number{
 const memory=limits.check.memory;
 if(availableMegabytes===undefined)return 1;
 return Math.max(1,Math.min(memory.jobsMaximum,Math.floor(Math.min(memory.capMegabytes,availableMegabytes-memory.reserveMegabytes)/memory.ceilingMegabytes)));
}
