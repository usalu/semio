import {lstatSync,mkdirSync,readdirSync,readFileSync,realpathSync,renameSync} from "node:fs";
import {basename,dirname,join,sep} from "node:path";
import {holderListingCommandV1,holderNameV1,listHoldersSyncV1,readProcPathsV1,type ProcTableV1} from "../../../🔎️holder-census/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const R=schema.definitions.Records.const,L=schema.definitions.Lock.const,Q=schema.definitions.Probe.const,T=schema.definitions.Texts.const;

/** 🚧️ Why a directory must stay where it is. */
export type DirectoryHoldReasonV1="repair-running"|"open-file"|"live-lease"|"live-grant"|"cannot-tell";
/** 🧾️ What a repair knows of a directory before it moves its content: `openers` is `null` when the machine cannot list open files; `tickets` and `records` are the processes named by lease queue tickets and by records. */
export type DirectoryMoveFactsV1=Readonly<{entries:number;locked:boolean;openers:readonly number[]|null;tickets:readonly number[];records:readonly number[]}>;
export type DirectoryMoveVerdictV1=Readonly<{verdict:"empty"|"move"}|{verdict:"held";reason:DirectoryHoldReasonV1;pid?:number}>;

/** 🧮️ The pure decision, shared with every implementation by `../🧪️tests/🩹️repair/🔣️.json`: only content nobody holds moves. */
export function decideDirectoryMoveV1(facts:DirectoryMoveFactsV1,alive:(pid:number)=>boolean):DirectoryMoveVerdictV1{
 const held=(reason:DirectoryHoldReasonV1,pid?:number):DirectoryMoveVerdictV1=>Object.freeze({verdict:"held",reason,...pid===undefined?{}:{pid}});
 if(facts.entries===0)return Object.freeze({verdict:"empty"});
 if(facts.locked)return held("repair-running");
 if(facts.openers===null)return held("cannot-tell");
 if(facts.openers.length)return held("open-file",facts.openers[0]);
 const ticket=facts.tickets.find(alive);if(ticket!==undefined)return held("live-lease",ticket);
 const record=facts.records.find(alive);if(record!==undefined)return held("live-grant",record);
 return Object.freeze({verdict:"move"});
}

/** 🚫️ The named bilingual refusal of a repair: the directory holds something live and stays where it is. */
export class DirectoryHeldErrorV1 extends Error{
 readonly code="directory-held" as const;readonly partition:string;readonly en:string;readonly de:string;
 readonly directory:string;readonly reason:DirectoryHoldReasonV1;readonly pid?:number;
 constructor(directory:string,reason:DirectoryHoldReasonV1,pid?:number){
  const text=(language:"en"|"de")=>T[language].held.replace("{directory}",directory).replace("{reason}",T[language][reason].replace("{pid}",String(pid??"?"))),en=text("en"),de=text("de");
  super(en+" | "+de);this.directory=directory;this.reason=reason;this.pid=pid;this.name="DirectoryHeldErrorV1";this.partition=basename(dirname(directory));this.en=en;this.de=de;
 }
}

const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 📂️ The processes with a file or their working directory below `directory`, `null` when they cannot be listed. Windows refuses the rename of an open file itself, so it lists none. On Linux a process of this user that cannot be read makes the answer `null`; processes of other users that cannot be read are left out, so no holder means free only as far as this user can see.
 * @see ../../../🔎️holder-census/🟦️.ts */
export function directoryOpenersV1(directory:string,platform:string=process.platform,table?:ProcTableV1):readonly number[]|null{
 if(platform==="win32")return [];
 const below=(path:string)=>path===directory||path.startsWith(directory+sep),found=new Set<number>();
 if(platform==="linux"){
  const listed=readProcPathsV1(table);
  if(listed.kind!=="listed")return null;
  for(const entry of listed.paths)if(below(entry.path))found.add(entry.pid);
  return [...found];
 }
 const listed=listHoldersSyncV1("open",{},{...holderListingCommandV1("open")!,milliseconds:Q.timeoutMilliseconds});
 if(listed.kind!=="listed"||listed.stdout===""||!listed.covers([directory]))return null;
 let pid=0;for(const line of listed.stdout.split("\n")){if(line[0]==="p")pid=Number(line.slice(1));else if(line[0]==="n"&&below(holderNameV1(line.slice(1))))found.add(pid);}
 return [...found];
}

/** 🎫️ The processes that lease queue tickets and records below `directory` name; links are not followed. */
export function directoryClaimsV1(directory:string):Readonly<{tickets:readonly number[];records:readonly number[]}>{
 const tickets:number[]=[],records:number[]=[],ticket=new RegExp(R.ticket,"u");
 const walk=(path:string)=>{for(const entry of readdirSync(path,{withFileTypes:true})){
  const child=join(path,entry.name),found=path.endsWith(R.ticketDirectorySuffix)?ticket.exec(entry.name):null;
  if(found)tickets.push(parseInt(found[1]!,36));
  if(entry.isDirectory())walk(child);
  else if(entry.isFile()&&entry.name.endsWith(R.recordSuffix)&&lstatSync(child).size<=R.maximumRecordBytes){try{const pid=(JSON.parse(readFileSync(child,"utf8")) as {pid?:unknown}).pid;if(typeof pid==="number"&&Number.isInteger(pid)&&pid>0)records.push(pid);}catch{}}
 }};
 walk(directory);
 return {tickets,records};
}

/** 🔐️ Runs `work` under the exclusive repair lock at `path`, which the system releases when its holder dies; `undefined` when another process holds it. */
function underRepairLockV1<T>(path:string,work:()=>T):Readonly<{value:T}>|undefined{
 const {Database}=require("bun:sqlite") as typeof import("bun:sqlite"),database=new Database(path,{create:true});
 try{
  try{database.exec("PRAGMA busy_timeout=0;BEGIN EXCLUSIVE");}catch{return undefined;}
  try{return {value:work()};}finally{database.exec("ROLLBACK");}
 }finally{database.close();}
}

export type DirectoryRepairPortsV1=Readonly<{openers(directory:string):readonly number[]|null;alive(pid:number):boolean;platform?:string;notice?(text:string):void}>;

/** 🩹️ The one explicit repair that moves content: every entry of `source` moves into the new directory `quarantine`, under the exclusive lock beside the partition and only while nothing live holds it; nothing is deleted. Returns the quarantine, or `undefined` for an empty `source`, and refuses with `DirectoryHeldErrorV1` otherwise. A path lookup never calls it.
 * @see ../🧪️tests/🩹️repair/🟦️.ts */
export function moveStrayContentV1(source:string,quarantine:string,ports:DirectoryRepairPortsV1={openers:directoryOpenersV1,alive:aliveV1}):string|undefined{
 if(readdirSync(source).length===0)return undefined;
 const partition=dirname(source),lock=join(dirname(partition),"."+basename(partition)+L.suffix);
 const moved=underRepairLockV1(lock,()=>{
  const real=realpathSync(source),names=readdirSync(source),verdict=decideDirectoryMoveV1({entries:names.length,locked:false,openers:ports.openers(real),...directoryClaimsV1(real)},ports.alive);
  if(verdict.verdict==="held")throw new DirectoryHeldErrorV1(source,verdict.reason,verdict.pid);
  if(verdict.verdict==="empty")return undefined;
  mkdirSync(quarantine);for(const name of names)renameSync(join(source,name),join(quarantine,name));
  if((ports.platform??process.platform)==="linux")(ports.notice??(text=>{console.warn(text);}))(T.en["own-user-only"]+" | "+T.de["own-user-only"]);
  return quarantine;
 });
 if(moved===undefined)throw new DirectoryHeldErrorV1(source,"repair-running");
 return moved.value;
}
