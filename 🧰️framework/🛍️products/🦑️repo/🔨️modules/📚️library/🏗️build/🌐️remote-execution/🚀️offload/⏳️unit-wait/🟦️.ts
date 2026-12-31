import {randomBytes} from "node:crypto";
import {closeSync,mkdirSync,openSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {remoteExecutionPlatformMatchesV1} from "../../🟦️.ts";
import type {FleetWorkerV1} from "../🚦️admission/🟦️.ts";
import facts from "./🔣️.json" with {type:"json"};

/** ⏳️ The figures of the wait for a worker and the reason for each, as authored in `./🔣️.json`. */
export const UNIT_WAIT_FOR_WORKER_V1=Object.freeze({limit:facts.limit,small:facts.small,line:facts.line,record:facts.record});

/** ⏱️ The clock of a wait; tests bring their own. `every` calls back until its answer is called. */
export type UnitWaitClockV1=Readonly<{now:()=>number;every:(milliseconds:number,call:()=>void)=>()=>void}>;
export const unitWaitClockV1:UnitWaitClockV1=Object.freeze({now:Date.now,every:(milliseconds:number,call:()=>void)=>{const timer=setInterval(call,milliseconds);return()=>clearInterval(timer);}});

/** ⏳️ How long a unit waits for a worker before it compiles here: as long as it takes here by its last record, at least the floor, at most the cap; without a record the unknown value. Pure.
 * @see ./🧪️tests/🐍️.py */
export function unitWaitForWorkerMillisecondsV1(homeMilliseconds:number|undefined):number{
 const limit=facts.limit;
 return homeMilliseconds===undefined||!Number.isFinite(homeMilliseconds)||homeMilliseconds<0?limit.unknownMilliseconds:Math.min(limit.capMilliseconds,Math.max(limit.floorMilliseconds,Math.ceil(homeMilliseconds)));
}

/** 🐜️ Whether a unit is too small to send: its last record at home is below the bound. A unit without a record is not known to be small. Pure. */
export const unitTooSmallToSendV1=(homeMilliseconds:number|undefined):boolean=>homeMilliseconds!==undefined&&Number.isFinite(homeMilliseconds)&&homeMilliseconds>=0&&homeMilliseconds<facts.small.belowMilliseconds;

/** 🚪️ Whether an open worker that can take the unit has room: not this machine, not closed or leaving (`draining`), advertising every required property, and not refusing for lack of memory (`headroom` false). Pure. */
export function openWorkerHasRoomV1(fleet:Readonly<{own:string;workers:readonly FleetWorkerV1[]}>,required:readonly Readonly<{name:string;value:string}>[]):boolean{
 return fleet.workers.some(worker=>worker.origin!==fleet.own&&!worker.draining&&worker.headroom!==false&&remoteExecutionPlatformMatchesV1(required,worker.properties));
}

/** 🗣️ The detail of a unit that did not wait because no open worker had room. */
export const UNIT_WAIT_NO_ROOM_V1=facts.texts.en.noRoom;

type WaitingV1=Readonly<{sinceMs:number;untilMs:number}>;
const SAID=/^said-(\d+)$/u,safe=(lane:string|undefined):string=>(lane??"build").replace(/[^A-Za-z0-9_-]/gu,"_").slice(0,80)||"build";

/** 🗣️ The line about every unit that waits, in every language. Pure. */
export function unitWaitLineV1(waiting:readonly WaitingV1[],nowMs:number):Readonly<{en:string;de:string}>{
 const seconds=(milliseconds:number):number=>Math.max(0,Math.round(milliseconds/1000)),left=waiting.map(row=>row.untilMs-nowMs),values:Readonly<Record<string,number>>={count:waiting.length,longest:seconds(Math.max(...waiting.map(row=>nowMs-row.sinceMs))),first:seconds(Math.min(...left)),last:seconds(Math.max(...left))};
 const say=(language:"en"|"de"):string=>facts.texts[language][waiting.length===1?"one":"many"].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]));
 return{en:say("en"),de:say("de")};
}

/** 📣️ Puts one waiting unit on the board of its build (`<root>/x/waiting/<lane>`: one small file per waiting unit, shared by the processes of the build) until the answer is called. While it waits, the units of the build together say one line after the first wait and then at most one per interval: a turn file named after the last line lets exactly one process speak. Never throws and never delays the unit. */
export function announceUnitWaitV1(input:Readonly<{root:string;lane?:string;limitMilliseconds:number;say:(line:string)=>void;clock?:UnitWaitClockV1}>):()=>void{
 const clock=input.clock??unitWaitClockV1,line=facts.line,board=join(input.root,"x","waiting",safe(input.lane)),own=join(board,`unit-${process.pid}-${randomBytes(4).toString("hex")}`),since=clock.now();
 const last=(names:readonly string[]):number=>Math.max(0,...names.flatMap(name=>{const found=SAID.exec(name);return found===null?[]:[Number(found[1])];}));
 const look=():void=>{try{
  const now=clock.now();if(now-since<line.afterMilliseconds)return;
  const names=readdirSync(board),before=last(names);if(now-before<line.everyMilliseconds)return;
  try{closeSync(openSync(join(board,`turn-${before}`),"wx"));}catch{return;}
  if(last(readdirSync(board))!==before){rmSync(join(board,`turn-${before}`),{force:true});return;}
  writeFileSync(join(board,`said-${now}`),"");
  const waiting=names.filter(name=>name.startsWith("unit-")).flatMap((name):WaitingV1[]=>{try{const row=JSON.parse(readFileSync(join(board,name),"utf8")) as WaitingV1;if(now-row.untilMs>line.goneMilliseconds){rmSync(join(board,name),{force:true});return[];}return[row];}catch{return[];}});
  for(const name of names)if(name===`said-${before}`||name.startsWith("turn-"))rmSync(join(board,name),{force:true});
  rmSync(join(board,`turn-${before}`),{force:true});
  if(waiting.length>0){const text=unitWaitLineV1(waiting,now);input.say(`${text.en} / ${text.de}`);}
 }catch{}};
 try{mkdirSync(board,{recursive:true});writeFileSync(own,JSON.stringify({sinceMs:since,untilMs:since+input.limitMilliseconds} satisfies WaitingV1));}catch{return()=>{};}
 const stop=clock.every(line.lookMilliseconds,look);let ended=false;
 return()=>{if(ended)return;ended=true;stop();rmSync(own,{force:true});};
}
