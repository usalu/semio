import{createHash}from"node:crypto";
import{mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{join,relative}from"node:path";
import{ownProcessIdentityV1,parseProcessIdentityV1,processIdentityDeadV1,type ProcessIdentityV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{LOCAL_OUTPUT_POLICY_V1}from"./m170.ts";

/** ✍️ One writer a ticket has declared: the process (pid and start time, so a reused pid is no writer), what it does and when it registered. */
export type TicketWriterV1=Readonly<{version:1;pid:number;startMs:number;ticket:string;purpose:string;atMs:number}>;
const P=LOCAL_OUTPUT_POLICY_V1;
const key=(root:string,ticketFolder:string):string=>createHash("sha256").update(relative(root,ticketFolder).split("\\").join("/").normalize("NFC")).digest("hex").slice(0,24);

/** 📍️ The local folder that holds the writers of one ticket (`.cache/f/ticket-writers/<key>`): beside the audit log of the local outputs, never replicated, outside the ticket so no cleanup of the ticket reaches it. */
export function ticketWriterFolderV1(root:string,ticketFolder:string):string{return join(root,...P.writersDirectory,key(root,ticketFolder));}

/** ✍️ Declares the calling process (or the given identity) a live writer of a ticket until `release`: long-running drivers that live in the ticket root register once at start, so no collector clears the folders of a ticket they work in even while they write nothing for hours. The record is written atomically and best effort: a registry that cannot be written never stops the driver. */
export function registerTicketWriterV1(root:string,ticketFolder:string,purpose:string,world:Readonly<{identity?:ProcessIdentityV1;now?:()=>number}>={}):Readonly<{path:string;release():void}>{
 const identity=world.identity??ownProcessIdentityV1(),folder=ticketWriterFolderV1(root,ticketFolder),path=join(folder,`${identity.pid}-${identity.startMs}.json`),record:TicketWriterV1={version:1,pid:identity.pid,startMs:identity.startMs,ticket:relative(root,ticketFolder).split("\\").join("/"),purpose:purpose.slice(0,200),atMs:(world.now??Date.now)()};
 try{mkdirSync(folder,{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,path);}catch{}
 return Object.freeze({path,release(){rmSync(path,{force:true});}});
}

/** 🔎️ The live writers of a ticket: every record whose process (pid and start time) is alive; the records of dead or reused processes are removed on the way, a damaged or oversize record counts as no writer. `dead` is injectable. */
export function liveTicketWritersV1(root:string,ticketFolder:string,world:Readonly<{dead?:(identity:ProcessIdentityV1)=>boolean}>={}):readonly TicketWriterV1[]{
 const folder=ticketWriterFolderV1(root,ticketFolder),dead=world.dead??((identity:ProcessIdentityV1)=>processIdentityDeadV1(identity)),live:TicketWriterV1[]=[];
 let names:string[];try{names=readdirSync(folder);}catch{return[];}
 for(const name of names){
  if(!name.endsWith(".json"))continue;
  const path=join(folder,name);
  try{
   if(statSync(path).size>P.maximumWriterRecordBytes)continue;
   const record=JSON.parse(readFileSync(path,"utf8")) as TicketWriterV1,identity=parseProcessIdentityV1(record);
   if(identity===undefined||record.version!==1)continue;
   if(dead(identity)){rmSync(path,{force:true});continue;}
   live.push(record);
  }catch{}
 }
 return Object.freeze(live.sort((left,right)=>left.pid-right.pid));
}
