import {mkdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {hostWardenDirectoryV1} from "../📖️process/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const POLICY=schema.definitions.Policy.const;
const holds=new Map<string,{count:number;timer?:ReturnType<typeof setInterval>}>();

/** 🪪️ Tells the warden that this process is a queued or waiting command driver (a front door that has not yet been granted its memory, or that waits for its scheduler ticket) and must not be ended as a heavy command without a grant: it writes the claim of the process (`claims/<pid>.json`, schema `Claim`, no grant), refreshes it while any hold is open (a quarter of `claimMaximumMilliseconds`; the timer never keeps the process alive) and removes it with the last release. Holds are counted per process and directory, so a door and its tickets share one claim. Only Node built-ins and the process module are imported, so the door may take it before any heavy work. The returned release is idempotent and never throws; a failed write is no hold (the warden then judges the process as before).
 * @see ../🧬️schema/🔣️.json (`Claim`, `claimMaximumMilliseconds`) */
export function holdWardenClaimV1(owner:string,options:Readonly<{pid?:number;directory?:string;now?:()=>number}>={}):()=>void{
 const pid=options.pid??process.pid,now=options.now??Date.now,key=`${pid}\u0000${options.directory??""}`;
 const path=():string=>join(hostWardenDirectoryV1(options.directory),POLICY.claimsDirectory,`${pid}.json`);
 const write=():void=>{try{const target=path(),folder=join(target,"..");mkdirSync(folder,{recursive:true});const temporary=`${target}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify({version:1,pid,atMs:now(),stopped:false,owner}));renameSync(temporary,target);}catch{}};
 let entry=holds.get(key);
 if(entry===undefined){entry={count:0};holds.set(key,entry);}
 entry.count++;
 if(entry.count===1){write();entry.timer=setInterval(write,Math.floor(POLICY.claimMaximumMilliseconds/4));entry.timer.unref?.();}
 let released=false;
 return()=>{
  if(released)return;released=true;
  const held=holds.get(key);if(held===undefined)return;
  held.count--;
  if(held.count>0)return;
  if(held.timer!==undefined)clearInterval(held.timer);
  holds.delete(key);
  try{rmSync(path(),{force:true});}catch{}
 };
}

/** 🪪️ The hold of a front door that has started a command which needs the build: it ends with the door, or after `preTicketHoldSeconds` when no ticket took over by then (a ticket holds its own claim, and the counted claim stays while one is open), so a door that never queues is judged by the warden as before. A light command never takes it (the light law of the door loads no host-capacity module). */
export function holdPreTicketWardenClaimV1(owner:string,options:Readonly<{pid?:number;directory?:string;now?:()=>number}>={}):()=>void{
 const release=holdWardenClaimV1(owner,options),timer=setTimeout(release,POLICY.preTicketHoldSeconds*1000);timer.unref?.();
 return()=>{clearTimeout(timer);release();};
}

/** 🧮️ How many holds this process has open for a pid and directory (tests, status). */
export function openWardenClaimHoldsV1(options:Readonly<{pid?:number;directory?:string}>={}):number{
 return holds.get(`${options.pid??process.pid}\u0000${options.directory??""}`)?.count??0;
}
