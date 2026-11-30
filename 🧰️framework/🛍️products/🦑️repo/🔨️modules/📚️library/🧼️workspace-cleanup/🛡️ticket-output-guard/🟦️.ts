import{execFile}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,join,relative}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{ownProcessIdentityV1,parseProcessIdentityV1,processIdentityDeadV1,type ProcessIdentityV1}from"../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🛡️ The ownership table of a ticket's `🗑️generated` folder and the limits of its guards.
 * @see ./🧬️schema/🔣️.json */
export const TICKET_OUTPUT_GUARD_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual catalog of the guard. */
export const TICKET_OUTPUT_GUARD_TEXTS_V1=bindCatalogV1("ticket-output-guard",schema.definitions.Messages.const);
export type TicketOutputActorV1=(typeof TICKET_OUTPUT_GUARD_POLICY_V1.owners)[number]["actor"];
export type TicketOutputReasonV1=(typeof schema.definitions.Reasons.enum)[number];
export type TicketOutputStatusV1="open"|"closed"|"unknown";
export type TicketOutputGuardInputV1=Readonly<{actor:string;status:TicketOutputStatusV1;pressure:boolean;tracked:readonly string[]|null;writers:readonly number[]|null}>;
export type TicketOutputVerdictV1=Readonly<{allow:boolean;reason:TicketOutputReasonV1}>;
export type TicketOutputLanguageV1="en"|"de"|"both";

/** ⚖️ The whole ownership decision, pure: a ticket nobody can read is nobody's to clear; an actor outside the table, or one that may not clear a ticket in that state, is refused; the open ticket of an actor that needs pressure waits for it; files that version control tracks (or that it could not list) stop every actor that removes the whole folder; a live registered writer, or writers that could not be read, stop everyone. Age, size and open processes are the business of the local output policy, which runs after this table.
 * @see ./🧪️tests/🟦️.ts */
export function decideTicketOutputOwnershipV1(input:TicketOutputGuardInputV1,policy:typeof TICKET_OUTPUT_GUARD_POLICY_V1=TICKET_OUTPUT_GUARD_POLICY_V1):TicketOutputVerdictV1{
 if(input.status==="unknown")return{allow:false,reason:"unknown-ticket"};
 const row=policy.owners.find(owner=>owner.actor===input.actor);
 if(row===undefined||row[input.status]==="refuse")return{allow:false,reason:"not-owner"};
 if(row[input.status]==="pressure"&&!input.pressure)return{allow:false,reason:"needs-pressure"};
 if(input.tracked===null)return{allow:false,reason:"tracked-unknown"};
 if(input.tracked.length>0&&row.wholeFolder)return{allow:false,reason:"tracked"};
 if(input.writers===null)return{allow:false,reason:"writers-unknown"};
 return input.writers.length>0?{allow:false,reason:"writers-live"}:{allow:true,reason:"permitted"};
}

/** 🧾️ The bilingual sentence of a verdict, naming the first tracked files and the live writers. */
export function ticketOutputVerdictTextV1(actor:string,path:string,status:TicketOutputStatusV1,verdict:TicketOutputVerdictV1,facts:Readonly<{tracked?:readonly string[]|null;writers?:readonly number[]|null}>={},language:TicketOutputLanguageV1="both"):string{
 const tracked=facts.tracked??[],first=tracked.slice(0,TICKET_OUTPUT_GUARD_POLICY_V1.listedTrackedFiles).join(", ");
 const say=(key:string,values:Record<string,string|number>)=>language==="both"?handleTextV1(TICKET_OUTPUT_GUARD_TEXTS_V1,key,"en",values)+" / "+handleTextV1(TICKET_OUTPUT_GUARD_TEXTS_V1,key,"de",values):handleTextV1(TICKET_OUTPUT_GUARD_TEXTS_V1,key,language,values);
 const values:Record<string,Record<string,string|number>>={"not-owner":{actor,status},"needs-pressure":{actor},tracked:{count:tracked.length,first},"writers-live":{pids:(facts.writers??[]).join(", ")}};
 const reason=say("reason."+verdict.reason,values[verdict.reason]??{});
 return say(verdict.allow?"verdict.allow":"verdict.refuse",{actor,path,reason});
}

export type TrackedPortV1=(root:string,folder:string,signal?:AbortSignal)=>Promise<readonly string[]|null>;

/** 🌿️ The files below `folder` that version control tracks, from a read-only `git ls-files` that cannot climb above `root`, pathspecs taken literally and no `GIT_` redirection honoured. A checkout without a `.git` entry has nothing tracked (`[]`); a repository whose answer fails, times out or is oversize is `null`, which the table treats as tracked.
 * @see https://git-scm.com/docs/git-ls-files */
export const gitTrackedBelowV1:TrackedPortV1=(root,folder,signal)=>new Promise(resolve=>{
 if(!existsSync(join(root,".git")))return resolve([]);
 const environment:NodeJS.ProcessEnv={};
 for(const[name,value]of Object.entries(process.env))if(!name.toUpperCase().startsWith("GIT_"))environment[name]=value;
 environment.GIT_OPTIONAL_LOCKS="0";environment.GIT_CEILING_DIRECTORIES=dirname(root);
 const relativeFolder=relative(root,folder).split("\\").join("/");
 execFile("git",["--literal-pathspecs","-c","core.quotepath=off","ls-files","-z","--cached","--",relativeFolder],{cwd:root,env:environment,encoding:"utf8",timeout:TICKET_OUTPUT_GUARD_POLICY_V1.gitTimeoutMilliseconds,maxBuffer:TICKET_OUTPUT_GUARD_POLICY_V1.maximumTrackedListBytes,signal,windowsHide:true},(error,stdout)=>resolve(error===null?stdout.split("\0").filter(entry=>entry!==""):null));
});

const key=(root:string,ticketFolder:string):string=>createHash("sha256").update(relative(root,ticketFolder).split("\\").join("/").normalize("NFC")).digest("hex").slice(0,24);

/** ✍️ One writer a ticket has declared: the process (pid and start time, so a reused pid is no writer), what it does and when it registered. */
export type TicketWriterV1=Readonly<{version:1;pid:number;startMs:number;ticket:string;purpose:string;atMs:number}>;

/** 📍️ The local folder that holds the writers of one ticket (`.cache/f/ticket-writers/<key>`): never replicated and outside the ticket, so no cleanup of the ticket reaches it. The Go purge of `ticket_close` reads the same folder by the same key.
 * @see ../../../🎫️tickets/📦️packages/🐹️go/🔓️finish-reopen/🐹️.go */
export function ticketWriterFolderV1(root:string,ticketFolder:string):string{return join(root,...TICKET_OUTPUT_GUARD_POLICY_V1.writersDirectory,key(root,ticketFolder));}

/** ✍️ Declares the calling process (or the given identity) a live writer of a ticket until `release`: a long-running driver that lives in the ticket root registers once at start, so no collector or purge clears the folders of a ticket it works in while it writes nothing for hours. The record is written atomically; a registry that cannot be written never stops the driver. */
export function registerTicketWriterV1(root:string,ticketFolder:string,purpose:string,world:Readonly<{identity?:ProcessIdentityV1;now?:()=>number}>={}):Readonly<{path:string;release():void}>{
 const identity=world.identity??ownProcessIdentityV1(),folder=ticketWriterFolderV1(root,ticketFolder),path=join(folder,`${identity.pid}-${identity.startMs}.json`);
 const record:TicketWriterV1={version:1,pid:identity.pid,startMs:identity.startMs,ticket:relative(root,ticketFolder).split("\\").join("/"),purpose:purpose.slice(0,200),atMs:(world.now??Date.now)()};
 try{mkdirSync(folder,{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,path);}catch{}
 return Object.freeze({path,release(){rmSync(path,{force:true});}});
}

/** 🔎️ The pids of the live writers of a ticket: every record whose process (pid and start time) is alive; the records of dead or reused processes are removed on the way, a damaged or oversize record counts as no writer, a folder that cannot be listed is `null` (unknown) unless it does not exist. `dead` is injectable. */
export function liveTicketWritersV1(root:string,ticketFolder:string,world:Readonly<{dead?:(identity:ProcessIdentityV1)=>boolean}>={}):readonly number[]|null{
 const folder=ticketWriterFolderV1(root,ticketFolder),dead=world.dead??((identity:ProcessIdentityV1)=>processIdentityDeadV1(identity)),live:number[]=[];
 let names:string[];
 try{names=readdirSync(folder);}catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT"?[]:null;}
 for(const name of names){
  if(!name.endsWith(".json"))continue;
  const path=join(folder,name);
  try{
   if(statSync(path).size>TICKET_OUTPUT_GUARD_POLICY_V1.maximumWriterRecordBytes)continue;
   const record=JSON.parse(readFileSync(path,"utf8")) as TicketWriterV1,identity=parseProcessIdentityV1(record);
   if(identity===undefined||record.version!==1)continue;
   if(dead(identity)){rmSync(path,{force:true});continue;}
   live.push(identity.pid);
  }catch{}
 }
 return Object.freeze(live.sort((left,right)=>left-right));
}

/** 🛡️ Judges one removal of a ticket's generated output end to end: reads the tracked files and the live writers through the ports (only when the table has not refused already, so a refused folder costs no git call), then decides. Returns the verdict with the facts it used. */
export async function guardTicketOutputV1(input:Readonly<{root:string;ticketFolder:string;folder:string;actor:string;status:TicketOutputStatusV1;pressure:boolean;signal?:AbortSignal;tracked?:TrackedPortV1;writers?:(root:string,ticketFolder:string)=>readonly number[]|null}>):Promise<Readonly<{verdict:TicketOutputVerdictV1;tracked:readonly string[]|null;writers:readonly number[]|null}>>{
 const early=decideTicketOutputOwnershipV1({actor:input.actor,status:input.status,pressure:input.pressure,tracked:[],writers:[]});
 if(!early.allow)return Object.freeze({verdict:early,tracked:[],writers:[]});
 const tracked=await(input.tracked??gitTrackedBelowV1)(input.root,input.folder,input.signal),writers=(input.writers??liveTicketWritersV1)(input.root,input.ticketFolder);
 return Object.freeze({verdict:decideTicketOutputOwnershipV1({actor:input.actor,status:input.status,pressure:input.pressure,tracked,writers}),tracked,writers});
}
