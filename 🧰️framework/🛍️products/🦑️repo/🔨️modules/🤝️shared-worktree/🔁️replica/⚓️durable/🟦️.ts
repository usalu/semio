import{clippedTextV1,renderBoundedMessageV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {open,rename} from "node:fs/promises";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};
import resilienceSchema from "../../🛡️resilience/🧬️schema/🔣️.json" with {type:"json"};
const FINDING_TEXT_MAXIMUM:number=resilienceSchema.definitions.Finding.properties.en.maxLength;

/** 📐️ The numbers of crash durability, read from the schema that the Rust engine and the Python oracle read too. */
export type DurablePolicyV1=Readonly<{findingMilliseconds:number;sampleLimit:number;sentinel:string}>;
export const DURABLE_POLICY_V1:DurablePolicyV1=Object.freeze(schema.definitions.Policy.const);

/** ⚖️ What a local change of a recorded file is: `unchanged`, an ordinary `publish`, or a torn apply to `restore` from the store. */
export type TornVerdictV1="unchanged"|"publish"|"restore";
export type TornRecordedV1=Readonly<{operation:"put"|"delete"|"link";bytes?:number;sha256?:string}>;
export type TornObservedV1=Readonly<{bytes:number;sha256:string;zero:boolean}>;
export type TornV1=Readonly<{count:number;sinceMs:number;sample:readonly string[]}>;
export type TornFindingV1=Readonly<{version:1;kind:"torn-restored";origin:string;reason:"all-nul";count:number;sinceMs:number;sample:readonly string[];en:string;de:string}>;

/** ⚖️ Judges the file the publish found: a recorded non-empty put that now holds only NUL bytes (`zero`) at its recorded size is torn and is restored, never published; everything else that differs from the record is an ordinary local change.
 * @see ./🧪️tests/🔣️.json */
export function tornVerdictV1(recorded:TornRecordedV1|undefined,observed:TornObservedV1):TornVerdictV1{
 if(recorded?.operation!=="put")return "publish";
 if(recorded.sha256===observed.sha256&&recorded.bytes===observed.bytes)return "unchanged";
 return (recorded.bytes??0)>0&&observed.bytes===recorded.bytes&&observed.zero?"restore":"publish";
}

const zeroChunk=1<<20,zeros=Buffer.alloc(zeroChunk);

/** 🕳️ Tells whether the file holds at least one byte and nothing but NUL bytes; reads in 1 MiB chunks and stops at the first chunk that holds another byte, so an ordinary file costs one read. */
export async function zeroFileV1(file:string):Promise<boolean>{
 const handle=await open(file,"r");
 try{
  const chunk=Buffer.allocUnsafe(zeroChunk);
  let seen=0;
  for(;;){
   const {bytesRead}=await handle.read(chunk,0,zeroChunk,null);
   if(bytesRead===0)return seen>0;
   if(!chunk.subarray(0,bytesRead).equals(zeros.subarray(0,bytesRead)))return false;
   seen+=bytesRead;
  }
 }finally{await handle.close();}
}

/** 🧱️ The durability barrier of applied files: `note` names the directory of every rename, symbolic link or unlink an apply made in the worktree, `settle` makes all of them durable before the state rows that name them are persisted (on POSIX each noted directory, or its nearest existing ancestor, is fsynced; on Windows, where a directory cannot be opened for a flush, the sentinel below `directory` is replaced and fsynced, and the flush of the NTFS log this forces covers every earlier rename and unlink of the volume). The bytes themselves are fsynced before their rename by the apply. [fsync](https://pubs.opengroup.org/onlinepubs/9799919799/functions/fsync.html) [FlushFileBuffers](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers) */
export type DurabilityV1=Readonly<{note(directory:string):void;pending():number;settle(signal?:AbortSignal):Promise<void>}>;

const unsupported=new Set(["EINVAL","ENOTSUP","EOPNOTSUPP","EISDIR","EPERM","EACCES","EBADF"]),lanes=16;

async function flush(path:string,flags:string):Promise<void>{
 const handle=await open(path,flags);
 try{await handle.sync();}finally{await handle.close();}
}

async function flushDirectory(directory:string):Promise<void>{
 for(let current=directory;;){
  try{await flush(current,"r");return;}
  catch(error){
   const code=(error as {code?:string}).code??"";
   if(unsupported.has(code))return;
   if(code!=="ENOENT"&&code!=="ENOTDIR")throw error;
   const parent=dirname(current);
   if(parent===current)return;
   current=parent;
  }
 }
}

/** 🧱️ A barrier for the worktree whose local state directory (`.cache/f`) is `directory`; `platform` decides between directory fsync and the sentinel. */
export function createDurabilityV1(directory:string,platform:NodeJS.Platform=process.platform):DurabilityV1{
 const noted=new Set<string>(),sentinel=join(directory,DURABLE_POLICY_V1.sentinel);
 let generation=0;
 return {
  note:directory=>{noted.add(directory);},
  pending:()=>noted.size,
  settle:async signal=>{
   if(noted.size===0)return;
   const taken=[...noted];
   if(platform==="win32"){
    const next=`${sentinel}.next`,handle=await open(next,"w");
    try{await handle.writeFile(String(++generation));await handle.sync();}finally{await handle.close();}
    await rename(next,sentinel);
    await flush(sentinel,"r+");
   }else{
    let cursor=0;
    await Promise.all(Array.from({length:Math.min(lanes,taken.length)},async()=>{for(let index=cursor++;index<taken.length;index=cursor++){signal?.throwIfAborted();await flushDirectory(taken[index]!);}}));
   }
   for(const settled of taken)noted.delete(settled);
  }
 };
}

/** 📒️ Keeps the restores of torn files for the health record: `note` counts one, `current` gives them until `findingMilliseconds` after the last one. */
export type TornLedgerV1=Readonly<{note(path:string,ms:number):void;current(ms:number):TornV1|undefined}>;

export function createTornLedgerV1(policy:DurablePolicyV1=DURABLE_POLICY_V1):TornLedgerV1{
 let held:{count:number;sinceMs:number;lastMs:number;sample:string[]}|undefined;
 return {
  note:(path,ms)=>{
   if(held===undefined||ms-held.lastMs>=policy.findingMilliseconds)held={count:0,sinceMs:ms,lastMs:ms,sample:[]};
   held.count++;held.lastMs=ms;
   if(held.sample.length<policy.sampleLimit&&!held.sample.includes(path))held.sample.push(path);
  },
  current:ms=>held===undefined||ms-held.lastMs>=policy.findingMilliseconds?undefined:{count:held.count,sinceMs:held.sinceMs,sample:[...held.sample]}
 };
}

let findingValidator:ReturnType<typeof compileJsonSchemaSubset>|undefined;

/** 💬️ Renders one catalogue message in one language. */
export function durableTextV1(language:"en"|"de",key:string,variables:Readonly<Record<string,string|number>>):string{
 return renderBoundedMessageV1((texts.messages as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>),key,language,variables,FINDING_TEXT_MAXIMUM);
}

/** 🩺️ The bilingual finding of restored torn files, ready for the health record. */
export function tornFindingV1(origin:string,torn:TornV1):TornFindingV1{
 const variables={count:torn.count,paths:torn.sample.join(", ")};
 const finding:TornFindingV1={version:1,kind:"torn-restored",origin,reason:"all-nul",count:torn.count,sinceMs:torn.sinceMs,sample:torn.sample.map(path=>clippedTextV1(path,FINDING_TEXT_MAXIMUM)),en:durableTextV1("en","finding.torn-restored",variables),de:durableTextV1("de","finding.torn-restored",variables)};
 findingValidator??=compileJsonSchemaSubset({$ref:"#/definitions/Finding"},schema);
 const errors=findingValidator.validate(finding);
 if(errors.length>0)throw Error(`Closed torn finding required: ${errors[0]}`);
 return finding;
}
