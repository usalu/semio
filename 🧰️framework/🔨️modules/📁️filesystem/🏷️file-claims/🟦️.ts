import{randomBytes}from"node:crypto";
import{mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{readdir,readFile,stat}from"node:fs/promises";
import{join}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{storeGateV1,type StoreSkipV1}from"../🔌️store-gate/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🏷️ The policy of the declared file claims: where the events live, how long a claim lives, the limits of a path, an agent name and an output folder.
 * @see ./🧬️schema/🔣️.json */
export const FILE_CLAIMS_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual catalog of the claims. */
export const FILE_CLAIMS_TEXTS_V1=bindCatalogV1("file-claims",schema.definitions.Messages.const);
export type ClaimKindV1="claimed"|"released"|"fixed";
export type ClaimEventV1=Readonly<{version:1;id:string;kind:ClaimKindV1;agent:string;path:string;atMs:number;ticket?:string;note?:string}>;
export type ClaimV1=Readonly<{path:string;agent:string;sinceMs:number;atMs:number}>;
export type ClaimConflictV1=Readonly<{path:string;agent:string;atMs:number;heldBy:string;heldPath:string}>;
export type ClaimStateV1=Readonly<{claims:readonly ClaimV1[];conflicts:readonly ClaimConflictV1[]}>;
export type ClaimVerdictV1=Readonly<{agent:string;path:string;granted:boolean;reason:"granted"|"refreshed"|"held";holder?:string;heldPath?:string}>;
export type ClaimLanguageV1="en"|"de"|"both";

const codePoints=(text:string):number=>[...text].length;
const AGENT=new RegExp(FILE_CLAIMS_POLICY_V1.agentPattern,"u");

/** 🧭️ The claim form of a path: NFC, slashes, no `.` or empty segment, a trailing slash kept (a folder claim); `undefined` for an absolute path, a drive letter, a `..` segment, a NUL, nothing at all or more than the maximum characters. */
export function normalizeClaimPathV1(input:string):string|undefined{
 const text=input.normalize("NFC");
 if(text.includes("\0"))return undefined;
 const slashed=text.split("\\").join("/");
 if(slashed.startsWith("/")||/^[A-Za-z]:/u.test(slashed))return undefined;
 const parts=slashed.split("/").filter(part=>part!==""&&part!==".");
 if(parts.includes("..")||parts.length===0)return undefined;
 const out=parts.join("/")+(slashed.endsWith("/")?"/":"");
 return codePoints(out)<=FILE_CLAIMS_POLICY_V1.maximumPathLength?out:undefined;
}

/** 🪪️ Whether a text is an agent name (a lane id, a session id). */
export function validClaimAgentV1(agent:string):boolean{return AGENT.test(agent);}

/** 🗑️ The output folder of one agent below the `🗑️generated` folder of its ticket (`<ticket>/🗑️generated/<agent>`), so two agents of a ticket never write the same file and the close of the ticket removes both; `undefined` for an agent name that is none or a path above the limit of 256 characters. The ticket folder is checkout relative with slashes. */
export function agentOutputDirV1(ticketFolder:string,agent:string):string|undefined{
 if(!validClaimAgentV1(agent))return undefined;
 const path=`${ticketFolder.normalize("NFC").split("\\").join("/").replace(/\/+$/u,"")}/${FILE_CLAIMS_POLICY_V1.outputDirectoryName}/${agent}`;
 return codePoints(path)<=FILE_CLAIMS_POLICY_V1.maximumOutputPathLength?path:undefined;
}

/** 📁️ Creates the output folder of an agent below the checkout and returns its absolute path; `undefined` when the name or the length refuses it. */
export function ensureAgentOutputDirV1(root:string,ticketFolder:string,agent:string):string|undefined{
 const relative=agentOutputDirV1(ticketFolder,agent);
 if(relative===undefined)return undefined;
 const path=join(root,...relative.split("/"));
 mkdirSync(path,{recursive:true});
 return path;
}

/** 🔀️ Whether two claim paths touch the same files: equal, or one is a folder claim (trailing slash) that holds the other. */
export function claimPathsOverlapV1(left:string,right:string):boolean{return left===right||left.endsWith("/")&&right.startsWith(left)||right.endsWith("/")&&left.startsWith(right);}

const live=(claim:ClaimV1,at:number):boolean=>at-claim.atMs<FILE_CLAIMS_POLICY_V1.timeToLiveMilliseconds;
const earliest=(claims:readonly ClaimV1[]):ClaimV1|undefined=>claims.length===0?undefined:[...claims].sort((left,right)=>left.sinceMs-right.sinceMs||(left.path<right.path?-1:left.path>right.path?1:0)||(left.agent<right.agent?-1:left.agent>right.agent?1:0))[0];
const holderOf=(claims:readonly ClaimV1[],agent:string,path:string,at:number):ClaimV1|undefined=>earliest(claims.filter(claim=>claim.agent!==agent&&live(claim,at)&&claimPathsOverlapV1(claim.path,path)));
const order=(left:ClaimEventV1,right:ClaimEventV1):number=>left.atMs-right.atMs||(left.id<right.id?-1:left.id>right.id?1:0);

/** 🧮️ Folds the events in time order (ties by id) into the live claims and the conflicts: a claim by an agent whose path overlaps a live claim of another agent is a conflict and changes nothing (the first claimer wins), a claim of the same agent and path refreshes it and keeps its start, a release or a fix by the holder frees the path, a stranger's release is ignored, and a claim older than the time to live at the time of an event is dropped. Pure; the claims returned are those still live at `nowMs`, ordered by path and agent.
 * @see ./🧪️tests/🟦️.ts */
export function foldClaimEventsV1(events:readonly ClaimEventV1[],nowMs:number):ClaimStateV1{
 let claims:ClaimV1[]=[];
 const conflicts:ClaimConflictV1[]=[];
 for(const event of[...events].sort(order)){
  claims=claims.filter(claim=>live(claim,event.atMs));
  if(event.kind!=="claimed"){claims=claims.filter(claim=>!(claim.agent===event.agent&&claim.path===event.path));continue;}
  const held=holderOf(claims,event.agent,event.path,event.atMs);
  if(held!==undefined){conflicts.push({path:event.path,agent:event.agent,atMs:event.atMs,heldBy:held.agent,heldPath:held.path});continue;}
  const index=claims.findIndex(claim=>claim.agent===event.agent&&claim.path===event.path);
  if(index>=0)claims[index]={...claims[index]!,atMs:event.atMs};else claims.push({path:event.path,agent:event.agent,sinceMs:event.atMs,atMs:event.atMs});
 }
 const now=claims.filter(claim=>live(claim,nowMs)).sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:left.agent<right.agent?-1:left.agent>right.agent?1:0);
 return Object.freeze({claims:Object.freeze(now),conflicts:Object.freeze(conflicts)});
}

/** 🔍️ Who edits what: the verdict for an agent that wants `path` against the live claims, without writing anything. `held` names the earliest holder of an overlapping path of another agent. */
export function checkClaimV1(state:ClaimStateV1,agent:string,path:string):ClaimVerdictV1{
 const held=earliest(state.claims.filter(claim=>claim.agent!==agent&&claimPathsOverlapV1(claim.path,path)));
 if(held!==undefined)return{agent,path,granted:false,reason:"held",holder:held.agent,heldPath:held.path};
 return{agent,path,granted:true,reason:state.claims.some(claim=>claim.agent===agent&&claim.path===path)?"refreshed":"granted"};
}

/** 🧾️ The sentence of a verdict in one language or both joined by ` / `; a held claim names the holder, how long it holds, the ticket and the note of its newest event. */
export function claimVerdictTextV1(verdict:ClaimVerdictV1,facts:Readonly<{nowMs?:number;sinceMs?:number;ticket?:string;note?:string}>={},language:ClaimLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>{
  const text=(key:string,values:Record<string,string|number>)=>handleTextV1(FILE_CLAIMS_TEXTS_V1,key,lang,values);
  const ticket=facts.ticket===undefined?"":text("suffix.ticket",{ticket:facts.ticket}),note=facts.note===undefined?"":text("suffix.note",{note:facts.note});
  const minutes=Math.max(0,Math.floor(((facts.nowMs??0)-(facts.sinceMs??0))/60000));
  return text("reason."+verdict.reason,verdict.reason==="held"?{path:verdict.path,heldPath:verdict.heldPath??"",holder:verdict.holder??"",minutes,ticket,note}:{agent:verdict.agent,path:verdict.path});
 };
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

/** ❌️ The sentence of a refused input (a path or an agent name that is none). */
export function claimInputRefusalTextV1(kind:"invalid-path"|"invalid-agent",value:string,language:ClaimLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>handleTextV1(FILE_CLAIMS_TEXTS_V1,"reason."+kind,lang,kind==="invalid-path"?{path:value,maximum:FILE_CLAIMS_POLICY_V1.maximumPathLength}:{agent:value,maximum:40});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

export type ClaimDirectoriesV1=Readonly<{write:string;read:readonly string[];skipped?:StoreSkipV1}>;

/** 📍️ Where the events live: without a fleet store (`SEMIO_FLEET_STORE_ROOT`) one local folder `.cache/f/claims` (never replicated); with one, each origin writes only its own `origins/<origin>/claims` and everybody reads the folders of all origins, so agents on other machines see who edits what. The store is listed only while `storeGateV1` has a fresh `ok` for it (settle it first); otherwise the local folder is used and `skipped` says why in both languages.
 * @see ../🔌️store-gate/🟦️.ts */
export function claimDirectoriesV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;origin?:string}>):ClaimDirectoriesV1{
 const local=join(input.root,...FILE_CLAIMS_POLICY_V1.localDirectory),store=input.environment.SEMIO_FLEET_STORE_ROOT;
 if(store===undefined||store===""||input.origin===undefined||input.origin==="")return Object.freeze({write:local,read:Object.freeze([local])});
 if(!storeGateV1.open(store))return Object.freeze({write:local,read:Object.freeze([local]),skipped:storeGateV1.skip(store)});
 const origins=join(store,...FILE_CLAIMS_POLICY_V1.fleetOriginsDirectory),own=join(origins,input.origin,FILE_CLAIMS_POLICY_V1.fleetClaimsDirectory);
 let names:string[]=[];
 try{names=readdirSync(origins);}catch{}
 return Object.freeze({write:own,read:Object.freeze([...new Set([own,...names.sort().map(name=>join(origins,name,FILE_CLAIMS_POLICY_V1.fleetClaimsDirectory))])])});
}

const valid=(value:unknown):value is ClaimEventV1=>{
 if(typeof value!=="object"||value===null)return false;
 const row=value as Record<string,unknown>;
 return row.version===1&&typeof row.id==="string"&&/^[0-9a-f]{8}$/u.test(row.id)&&FILE_CLAIMS_POLICY_V1.kinds.includes(row.kind as string)&&typeof row.agent==="string"&&validClaimAgentV1(row.agent)&&typeof row.path==="string"&&normalizeClaimPathV1(row.path)===row.path&&Number.isInteger(row.atMs)&&(row.atMs as number)>=0&&(row.ticket===undefined||typeof row.ticket==="string")&&(row.note===undefined||typeof row.note==="string");
};

/** ✍️ Appends one event as its own file (`<atMs>-<agent>-<id>.json`, written to a temporary name and renamed, so a reader never sees half of it); an event is never edited. Returns the path, `undefined` when the folder cannot be written. */
export function appendClaimEventV1(directory:string,event:ClaimEventV1):string|undefined{
 const path=join(directory,`${String(event.atMs).padStart(13,"0")}-${event.agent}-${event.id}.json`);
 try{mkdirSync(directory,{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(event),{flag:"wx"});renameSync(temporary,path);return path;}catch{return undefined;}
}

const eventFile=(name:string):boolean=>name.endsWith(".json")&&!name.startsWith(".");

const stampOf=(name:string):number=>Number(/^(\d{13})-/u.exec(name)?.[1]??Number.POSITIVE_INFINITY);

type ClaimEventFileV1=Readonly<{name:string;path:string}>;
const byNewestFile=(left:ClaimEventFileV1,right:ClaimEventFileV1):number=>{
 const id=(name:string)=>name.slice(name.lastIndexOf("-")+1);
 const compare=(a:string,b:string)=>a<b?-1:a>b?1:0;
 return stampOf(right.name)-stampOf(left.name)||compare(id(right.name),id(left.name))||compare(left.path,right.path);
};

/** 📖️ Reads all folders in global newest-first order up to the policy maximum. Damaged files are skipped and counted. With sinceMs an earlier named file is never opened. */
export function readClaimEventsV1(directories:readonly string[],sinceMs=0):Readonly<{events:readonly ClaimEventV1[];damaged:number}>{
 const events:ClaimEventV1[]=[],files:ClaimEventFileV1[]=[];
 let damaged=0;
 for(const directory of new Set(directories)){
  let names:string[];
  try{names=readdirSync(directory);}catch{continue;}
  for(const name of names)if(eventFile(name)&&stampOf(name)>=sinceMs)files.push({name,path:join(directory,name)});
 }
 files.sort(byNewestFile);
 for(const {path} of files){
  if(events.length>=FILE_CLAIMS_POLICY_V1.maximumEvents)break;
  try{
   if(statSync(path).size>FILE_CLAIMS_POLICY_V1.maximumEventBytes){damaged++;continue;}
   const value:unknown=JSON.parse(readFileSync(path,"utf8"));
   if(valid(value))events.push(value);else damaged++;
  }catch{damaged++;}
 }
 return Object.freeze({events:Object.freeze(events),damaged});
}

/** 🧠️ Events already read, by file path: an event file is never edited, so a path is read once (`null` marks a damaged one). */
export type ClaimEventMemoV1=Map<string,ClaimEventV1|null>;

/** 📖️ The asynchronous form of `readClaimEventsV1` for a slow store (a network mount): it lists each folder without blocking the event loop, skips hidden names (the AppleDouble `._*` files a macOS client leaves on a network share), reads at most `concurrency` files at a time and, with a `known` memo, only the files it has not read before, so a refresh of a folder with thousands of events costs one listing. Same order, same cap, same result as the synchronous reader.
 * @see https://nodejs.org/api/fs.html#fspromisesreaddirpath-options */
export async function readClaimEventsAsyncV1(directories:readonly string[],options:Readonly<{signal?:AbortSignal;known?:ClaimEventMemoV1;concurrency?:number}>={}):Promise<Readonly<{events:readonly ClaimEventV1[];damaged:number}>>{
 const events:ClaimEventV1[]=[],known=options.known,width=Math.max(1,options.concurrency??FILE_CLAIMS_POLICY_V1.readConcurrency),seen=new Set<string>();
 let damaged=0;
 const load=async(path:string):Promise<ClaimEventV1|null>=>{
  const held=known?.get(path);
  if(held!==undefined)return held;
  let value:ClaimEventV1|null=null;
  try{
   if((await stat(path)).size<=FILE_CLAIMS_POLICY_V1.maximumEventBytes){const parsed:unknown=JSON.parse(await readFile(path,"utf8"));if(valid(parsed))value=parsed;}
  }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;}
  known?.set(path,value);
  return value;
 };
 const files:ClaimEventFileV1[]=[];
 for(const directory of new Set(directories)){
  options.signal?.throwIfAborted();
  let names:string[];try{names=await readdir(directory);}catch{continue;}
  for(const name of names)if(eventFile(name))files.push({name,path:join(directory,name)});
 }
 files.sort(byNewestFile);
 scan:for(let start=0;start<files.length;start+=width){
  if(events.length>=FILE_CLAIMS_POLICY_V1.maximumEvents)break;
  options.signal?.throwIfAborted();
  const batch=files.slice(start,start+width).map(({path})=>path);
  for(const path of batch)seen.add(path);
  for(const value of await Promise.all(batch.map(load))){
   if(events.length>=FILE_CLAIMS_POLICY_V1.maximumEvents)break scan;
   if(value===null)damaged++;else events.push(value);
  }
 }
 if(known!==undefined&&known.size>FILE_CLAIMS_POLICY_V1.maximumEvents*2)for(const path of known.keys())if(!seen.has(path))known.delete(path);
 return Object.freeze({events:Object.freeze(events),damaged});
}

/** 📍️ The asynchronous form of `claimDirectoriesV1`: the same folders, the listing of the origins without blocking the event loop. */
export async function claimDirectoriesAsyncV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;origin?:string}>):Promise<ClaimDirectoriesV1>{
 const local=join(input.root,...FILE_CLAIMS_POLICY_V1.localDirectory),store=input.environment.SEMIO_FLEET_STORE_ROOT;
 if(store===undefined||store===""||input.origin===undefined||input.origin==="")return Object.freeze({write:local,read:Object.freeze([local])});
 if(!storeGateV1.open(store))return Object.freeze({write:local,read:Object.freeze([local]),skipped:storeGateV1.skip(store)});
 const origins=join(store,...FILE_CLAIMS_POLICY_V1.fleetOriginsDirectory),own=join(origins,input.origin,FILE_CLAIMS_POLICY_V1.fleetClaimsDirectory);
 let names:string[]=[];
 try{names=await readdir(origins);}catch{}
 return Object.freeze({write:own,read:Object.freeze([...new Set([own,...names.sort().map(name=>join(origins,name,FILE_CLAIMS_POLICY_V1.fleetClaimsDirectory))])])});
}

/** 🧹️ Removes the event files older than the retention (a day, longer than any claim lives, so no live claim loses an event); returns how many. */
export function pruneClaimEventsV1(directory:string,nowMs:number):number{
 let names:string[];try{names=readdirSync(directory);}catch{return 0;}
 let removed=0;
 for(const name of names){
  if(nowMs-stampOf(name)>=FILE_CLAIMS_POLICY_V1.retentionMilliseconds&&name.endsWith(".json")){rmSync(join(directory,name),{force:true});removed++;}
 }
 return removed;
}

const stateAt=(directories:readonly string[],nowMs:number):ClaimStateV1=>foldClaimEventsV1(readClaimEventsV1(directories,nowMs-FILE_CLAIMS_POLICY_V1.retentionMilliseconds).events,nowMs);

export type ClaimWorldV1=Readonly<{now?:()=>number;id?:()=>string}>;

/** 🙋️ Declares that an agent is about to edit `paths`: every path is normalised, checked against the live claims of all folders and, when nobody else holds an overlapping path, claimed with one event (a claim the agent already holds is refreshed). Paths another agent holds are refused with the holder named and never written. The folders are read once before and once after all paths, however many paths there are, and the own events past the retention are removed. Concurrent events visible to the fold settle to one holder (earlier timestamp, then smaller id). An immediate verdict describes the events visible at that invocation and grants no exclusive lock.
 * @see ./🧪️tests/🟦️.ts */
export function claimFilesV1(directories:ClaimDirectoriesV1,input:Readonly<{agent:string;paths:readonly string[];ticket?:string;note?:string}>,world:ClaimWorldV1={}):readonly ClaimVerdictV1[]{
 const now=world.now??Date.now,make=world.id??(()=>randomBytes(4).toString("hex"));
 if(!validClaimAgentV1(input.agent))throw new RangeError(claimInputRefusalTextV1("invalid-agent",input.agent));
 const paths=input.paths.map(raw=>{const path=normalizeClaimPathV1(raw);if(path===undefined)throw new RangeError(claimInputRefusalTextV1("invalid-path",raw));return path;});
 pruneClaimEventsV1(directories.write,now());
 const state=stateAt(directories.read,now()),written=new Set<string>();
 const before=paths.map(path=>{
  const verdict=checkClaimV1(state,input.agent,path);
  if(!verdict.granted)return verdict;
  const known=written.has(path);written.add(path);
  if(appendClaimEventV1(directories.write,{version:1,id:make(),kind:"claimed",agent:input.agent,path,atMs:now(),...input.ticket===undefined?{}:{ticket:input.ticket},...input.note===undefined?{}:{note:input.note.slice(0,FILE_CLAIMS_POLICY_V1.maximumNoteLength)}})===undefined)throw new Error(`claims folder ${directories.write} cannot be written`);
  return known?{...verdict,reason:"refreshed" as const}:verdict;
 });
 if(written.size===0)return Object.freeze(before);
 const after=stateAt(directories.read,now()),mine=new Set(after.claims.filter(claim=>claim.agent===input.agent).map(claim=>claim.path));
 const answers=before.map(verdict=>!verdict.granted||mine.has(verdict.path)?verdict:checkClaimV1(after,input.agent,verdict.path));
 return Object.freeze(answers);
}

/** 🕊️ Declares that an agent is done with `paths` (`fixed` when the edit landed, `released` when it was dropped): one event per path the agent holds; paths it does not hold write nothing. Returns the paths released. */
export function releaseClaimsV1(directories:ClaimDirectoriesV1,input:Readonly<{agent:string;paths:readonly string[];kind?:"released"|"fixed"}>,world:ClaimWorldV1={}):readonly string[]{
 const now=world.now??Date.now,make=world.id??(()=>randomBytes(4).toString("hex")),state=stateAt(directories.read,now()),done:string[]=[];
 for(const raw of input.paths){
  const path=normalizeClaimPathV1(raw);
  if(path===undefined||!state.claims.some(claim=>claim.agent===input.agent&&claim.path===path))continue;
  if(appendClaimEventV1(directories.write,{version:1,id:make(),kind:input.kind??"released",agent:input.agent,path,atMs:now()})!==undefined)done.push(path);
 }
 return Object.freeze(done);
}

/** 🗺️ Everything the claims say right now, for a human or an agent that asks who edits what. */
export function listClaimsV1(directories:ClaimDirectoriesV1,nowMs:number=Date.now()):ClaimStateV1{return stateAt(directories.read,nowMs);}

