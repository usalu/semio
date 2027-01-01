/** 🚶️ Waiting outside: a command whose request is not admitted within the declared time ends its programs, and a small program that loads only the gate keeps its place in the queue, so a waiting command holds a tenth of the memory. The gate still sees every request with its real size, so a small one can pass a large one as before.
 * @see ./🧬️schema/🔣️.json
 * @see ../🟦️.ts the gate that asks, ../🤝️handover/🟦️.ts how the grant comes back */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import type {HostRequestV1} from "../../📏️decision/🟦️.ts";

/** 📜️ The closed times, variable names and texts. */
export const HOST_OUTSIDE_POLICY_V1=policy;
/** 🎟️ What the small program needs to stand in the same place under the same rules: the ledger, the request as it was made, when it arrived, for which session, and whether it asks the memory warden, so that a request the warden holds back is held outside too. */
export type HostOutsideTicketV1=Readonly<{version:2;directory:string;request:HostRequestV1;arrivedAtMs:number;session?:Readonly<{address:string;weight:number}>;warden?:true}>;
type EnvironmentV1=Readonly<Record<string,string|undefined>>;
/** 🔌️ What a command that may wait outside hangs up for the gate, the restart wrapper and the preparations to ask. They look for it by its name on the process and import nothing of this folder, because they run live on every start: without the port, or while this folder has not arrived on a machine, they do exactly what they did before. */
export type HostQueuePortV1=Readonly<{
 enter:()=>()=>void;
 place:(environment:EnvironmentV1,request:HostRequestV1)=>HostRequestV1;
 later:(environment:EnvironmentV1,offered:unknown,request:Readonly<{operation:string;label?:string}>)=>boolean;
 spend:(asked:HostRequestV1,request:HostRequestV1,adopted:boolean)=>boolean;
 leave:(facts:Readonly<{plain:boolean;waitedMilliseconds:number;operation:string;persistent:readonly string[]|undefined}>)=>boolean;
 left:(ticket:HostOutsideTicketV1,language:"en"|"de",seconds:number)=>Readonly<{line:string;error:Error}>;
 ticket:(error:unknown)=>Readonly<Record<string,string>>|undefined;
 offer:(environment:EnvironmentV1,directory:string,request:Readonly<{operation:string;label?:string}>)=>"mine"|"later"|undefined;
}>;
const holder=globalThis as unknown as Record<symbol,HostQueuePortV1|undefined>;

/** 📣️ Hangs the port up for this process; `again` answers, read anew each time, whether its front door may start the command again. Returns the function that takes it down. Only a request that is alone in its process may leave, because another one would lose its grant or its place. The place a command brought back is for one request: the one that took its grant over, or the one that came too late for it, and a late one does not leave again, because a start that takes longer than an offer lives would lose the next one too and hold memory for nobody each time.
 * @see ../🟦️.ts
 * @see ../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🔄️restart/🟦️.ts who hangs it up */
export function installHostQueuePortV1(again:()=>boolean=()=>true):()=>void{
 let asks=0,spent=false;const name=Symbol.for(policy.registry);
 const port:HostQueuePortV1=Object.freeze({
  enter:()=>{asks++;return()=>{asks--;};},
  place:(environment,request)=>spent?request:hostRequestAtItsPlaceV1(environment,request),
  later:hostOfferForLaterV1,
  spend:(asked,request,adopted)=>{const late=!adopted&&asked!==request;if(adopted||late)spent=true;return late;},
  leave:facts=>leavesHostQueueV1({offered:again(),waitedMilliseconds:facts.waitedMilliseconds,asks,plain:facts.plain&&hostOutsideRequestV1(facts,facts.persistent)}),
  left:(ticket,language,seconds)=>({line:hostOutsideTextV1(language,"leaving",{operation:ticket.request.operation,seconds}),error:new HostQueueLeftErrorV1(ticket)}),
  ticket:error=>{const ticket=hostQueueTicketOfV1(error);return ticket===undefined?undefined:{[policy.ticketEnvironment]:JSON.stringify(ticket)};},
  offer:(environment,directory,request)=>{
   const offered=environment[policy.handoverEnvironment];if(offered===undefined||hostOutsideRoundV1(environment)===0)return undefined;
   let row:unknown;try{row=JSON.parse(readFileSync(join(directory,"grants",offered.slice(0,offered.indexOf(".")).replace(/[^A-Za-z0-9_-]/gu,"")+".json"),"utf8"));}catch{return undefined;}
   return hostOfferForLaterV1(environment,row,request)?"later":"mine";
  },
 });
 holder[name]=port;return()=>{if(holder[name]===port)delete holder[name];};
}
/** 🔁️ How often this command has already waited outside (`<rounds>.<process that waited>`): each of its requests may, the reading of its inputs and the command itself, but not without end. */
export function hostOutsideRoundV1(environment:Readonly<Record<string,string|undefined>>):number{const round=Number((environment[policy.roundEnvironment]??"0").split(".")[0]||Number.NaN);return Number.isSafeInteger(round)&&round>=0?round:policy.maximumRounds;}
/** 🎚️ Whether this command may leave the queue at all: not switched off, and fewer rounds than the policy allows. */
export const hostOutsideAllowedV1=(environment:Readonly<Record<string,string|undefined>>):boolean=>environment[policy.switchEnvironment]!=="off"&&hostOutsideRoundV1(environment)<policy.maximumRounds;
/** 🤲️ Whether a grant brought from outside is meant for a later request of this command: the small program waited for one request, and a request of another operation or label before it leaves the offer alone. */
export const hostOfferForLaterV1=(environment:Readonly<Record<string,string|undefined>>,offered:unknown,request:Readonly<{operation:string;label?:string}>):boolean=>{const row=offered as Partial<HostRequestV1>|null|undefined;return hostOutsideRoundV1(environment)>0&&typeof row?.operation==="string"&&(row.operation!==request.operation||row.label!==request.label);};
/** 🗝️ Whether a command line may be started again from the beginning: only the declared commands, because they read nothing from their input before they ask, so nothing is lost; a server that talks over its input is none of them. With an empty list no command goes outside: that is the switch for every machine. */
export function hostOutsideCommandV1(argv:readonly string[],commands:readonly (readonly string[])[]=policy.commands):boolean{const typed=argv.filter(word=>!word.startsWith("--")),words=typed[0]==="repo"?typed.slice(1):typed;return commands.some(row=>row.every((word,index)=>words[index]===word));}
/** ⏮️ What a command brings back from outside beside its grant: which request had waited and since when. */
export const hostSinceTextV1=(ticket:HostOutsideTicketV1):string=>JSON.stringify({operation:ticket.request.operation,...ticket.request.label===undefined?{}:{label:ticket.request.label},arrivedAtMs:ticket.arrivedAtMs});
/** 🎫️ The request at the place it had reached outside: when the command was too slow to take its grant over and the grant went back, the same request queues again since its first arrival, not behind everybody who came meanwhile. Another request, and one that names its own time, stay as they are. */
export function hostRequestAtItsPlaceV1(environment:Readonly<Record<string,string|undefined>>,request:HostRequestV1):HostRequestV1{
 if(request.queuedSinceMs!==undefined||hostOutsideRoundV1(environment)===0)return request;
 try{const row=JSON.parse(environment[policy.sinceEnvironment]??"null") as {operation?:unknown;label?:unknown;arrivedAtMs?:unknown}|null;return row!==null&&row.operation===request.operation&&row.label===request.label&&Number.isSafeInteger(row.arrivedAtMs)&&(row.arrivedAtMs as number)>=0?{...request,queuedSinceMs:row.arrivedAtMs as number}:request;}catch{return request;}
}
/** 🧱️ Whether a request can take its grant over from the small program: a service that stays takes over none, so it waits in place. */
export const hostOutsideRequestV1=(request:Readonly<{operation:string}>,persistent:readonly string[]|undefined):boolean=>persistent?.includes(request.operation)!==true;
/** ⚖️ Whether a waiting request leaves the queue to the small program now. */
export const leavesHostQueueV1=(facts:Readonly<{offered:boolean;waitedMilliseconds:number;asks:number;plain:boolean}>):boolean=>facts.offered&&facts.plain&&facts.asks===1&&facts.waitedMilliseconds>=policy.leaveAfterMilliseconds;
/** 🗣️ One text of the policy in the chosen language. */
export const hostOutsideTextV1=(language:"en"|"de",key:keyof typeof policy.texts.en,values:Readonly<Record<string,string|number>>):string=>policy.texts[language][key].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]));

/** 🚪️ Ends the command that waits; the restart wrapper of the outermost command turns it into a ticket for the front door, and it is no failure. */
export class HostQueueLeftErrorV1 extends Error{
 readonly code=policy.errorCode;
 readonly ticket:HostOutsideTicketV1;
 constructor(ticket:HostOutsideTicketV1){super(`${hostOutsideTextV1("en","leaving",{operation:ticket.request.operation,seconds:Math.round(policy.leaveAfterMilliseconds/1000)})} / ${hostOutsideTextV1("de","leaving",{operation:ticket.request.operation,seconds:Math.round(policy.leaveAfterMilliseconds/1000)})}`);this.name="HostQueueLeft";this.ticket=ticket;}
}
/** 🔎️ The ticket an error carries, itself or as the cause of another one. */
export function hostQueueTicketOfV1(error:unknown):HostOutsideTicketV1|undefined{
 for(let value=error,depth=0;value!==null&&typeof value==="object"&&depth<8;value=(value as {cause?:unknown}).cause,depth++)if((value as {code?:unknown}).code===policy.errorCode)return (value as HostQueueLeftErrorV1).ticket;
 return undefined;
}
/** 📥️ Reads a ticket from the variable the front door got; anything else than the declared shape is no ticket, one of a later version included: what this text does not know, it must not leave out. */
export function hostQueueTicketFromTextV1(text:string|undefined):HostOutsideTicketV1|undefined{
 try{
  const row=JSON.parse(text??"null") as HostOutsideTicketV1|null;
  return row?.version===2&&(row.warden===undefined||row.warden===true)&&typeof row.directory==="string"&&row.directory!==""&&Number.isSafeInteger(row.arrivedAtMs)&&row.arrivedAtMs>=0&&typeof row.request?.id==="string"&&typeof row.request.operation==="string"?row:undefined;
 }catch{return undefined;}
}
/** 🪦️ Whether a command waits for nobody any more: its caller lived when the watch began, has been gone for the declared time, and its output can no longer be written. A caller that is gone is no proof by itself: a command detached on purpose looks the same, and an output into a file is still wanted. */
export const hostCallerGoneV1=(facts:Readonly<{livedAtStart:boolean;goneMilliseconds:number|null;outputLost:boolean}>):boolean=>facts.livedAtStart&&facts.goneMilliseconds!==null&&facts.goneMilliseconds>=policy.callerGoneMilliseconds&&facts.outputLost;
