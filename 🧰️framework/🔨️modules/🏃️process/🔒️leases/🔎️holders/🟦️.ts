import{spawnSync}from"node:child_process";
import{readFileSync,readdirSync}from"node:fs";
import{join}from"node:path";
import{processPidExistsV1}from"../../🔖️identity/🟦️.ts";
import ticketSchema from"../🧬️schema/📜️ticket.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const policy=schema.definitions.Policy.const,protocol=ticketSchema.definitions.Protocol.const;

/** 🕵️ A holder that publishes nothing to the lease registry: `queue` is the process of an earlier conflicting queue ticket (named by the ticket itself, whoever wrote it), `open-file` a process that has the lease database open (a native tool or older code). `heldSeconds` is known only for a ticket. */
export type LeaseUnpublishedHolderV1=Readonly<{pid:number;via:"queue"|"open-file";heldSeconds?:number;command?:string}>;
/** 🔌️ The effects of the search, so the decision is testable without processes: the ticket names of a queue directory, the mode a ticket file records, whether a pid lives, the pids with a file open, the command line of a pid and the clock. */
export type LeaseHolderProbesV1=Readonly<{ticketNames:(queue:string)=>readonly string[];ticketMode:(queue:string,name:string)=>"shared"|"exclusive"|undefined;alive:(pid:number)=>boolean;openers:(database:string)=>readonly number[]|undefined;command:(pid:number)=>string|undefined;now:()=>number;ownPid:number}>;

/** 🎫️ Reads the arrival and the pid out of a canonical queue ticket name (`<arrival base 36>-<pid base 36>-<owner>`); anything else is no ticket. */
export function parseLeaseTicketNameV1(name:string):Readonly<{arrivedAtMs:number;pid:number}>|undefined{
 if(!new RegExp(protocol.ticketPattern,"u").test(name))return undefined;
 const parts=name.split("-");
 return Object.freeze({arrivedAtMs:Number.parseInt(parts[0]!,protocol.arrivalBase),pid:Number.parseInt(parts[1]!,protocol.pidBase)});
}

/** 🎟️ The process a request is queued behind: the earliest ticket of another live process whose mode conflicts (an exclusive ticket blocks every request, a shared one only an exclusive request), with the seconds since it arrived. Pure.
 * @see ./🧪️tests/🔣️.json */
export function leaseQueueHolderV1(tickets:readonly Readonly<{name:string;mode:"shared"|"exclusive"}>[],requested:"shared"|"exclusive",ownPid:number,alive:(pid:number)=>boolean,now:number):Readonly<{pid:number;heldSeconds:number}>|undefined{
 const rows:{name:string;arrivedAtMs:number;pid:number}[]=[];
 for(const ticket of tickets){
  const parsed=parseLeaseTicketNameV1(ticket.name);
  if(parsed===undefined||parsed.pid===ownPid||requested==="shared"&&ticket.mode==="shared"||!alive(parsed.pid))continue;
  rows.push({name:ticket.name,...parsed});
 }
 rows.sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs||(left.name<right.name?-1:left.name>right.name?1:0));
 const first=rows[0];
 return first===undefined?undefined:Object.freeze({pid:first.pid,heldSeconds:Math.max(0,Math.floor((now-first.arrivedAtMs)/1000))});
}

const realProbes:LeaseHolderProbesV1=Object.freeze({
 ticketNames:queue=>{try{return readdirSync(queue);}catch{return [];}},
 ticketMode:(queue,name)=>{try{const mode=(JSON.parse(readFileSync(join(queue,name),"utf8")) as{mode?:unknown}).mode;return mode==="shared"||mode==="exclusive"?mode:undefined;}catch{return undefined;}},
 alive:processPidExistsV1,
 openers:database=>{
  if(process.platform==="win32")return undefined;
  const result=spawnSync("lsof",["-F","p","--",database],{encoding:"utf8",timeout:policy.openFileTimeoutMilliseconds});
  if(result.error||result.signal||result.status!==0&&result.status!==1)return undefined;
  return result.stdout.split("\n").flatMap(line=>/^p(\d+)$/u.test(line)?[Number(line.slice(1))]:[]);
 },
 command:pid=>{
  if(process.platform==="win32")return undefined;
  const result=spawnSync("ps",["-p",String(pid),"-o","command="],{encoding:"utf8",timeout:policy.commandTimeoutMilliseconds});
  const text=result.error||result.status!==0?"":result.stdout.trim();
  return text.length===0?undefined:text.slice(0,policy.maximumCommandCharacters);
 },
 now:Date.now,
 ownPid:process.pid
});

/** 🔭️ Names the holder of a lease database that the lease registry does not know: first the process of an earlier conflicting queue ticket (the `.queue` directory beside the database names its pid whoever wrote it, older code and native tools included), then a process that has the database file open. Best effort: nothing found, no `lsof` or a failing probe names nobody, and it never throws.
 * @see ./🧬️schema/🔣️.json */
export function leaseUnpublishedHolderV1(database:string,requested:"shared"|"exclusive",probes:LeaseHolderProbesV1=realProbes):LeaseUnpublishedHolderV1|undefined{
 try{
  const queue=database.replace(/\.sqlite$/u,".queue"),tickets=probes.ticketNames(queue).slice(0,policy.maximumTickets).map(name=>Object.freeze({name,mode:probes.ticketMode(queue,name)??"exclusive"})),queued=leaseQueueHolderV1(tickets,requested,probes.ownPid,probes.alive,probes.now());
  if(queued!==undefined){const command=probes.command(queued.pid);return Object.freeze({pid:queued.pid,via:"queue" as const,heldSeconds:queued.heldSeconds,...command===undefined?{}:{command}});}
  const pid=(probes.openers(database)??[]).find(candidate=>candidate!==probes.ownPid&&probes.alive(candidate));
  if(pid===undefined)return undefined;
  const command=probes.command(pid);
  return Object.freeze({pid,via:"open-file" as const,...command===undefined?{}:{command}});
 }catch{return undefined;}
}
