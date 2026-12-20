import {createHash,randomBytes} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,mkdirSync,openSync,readSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tryClaimV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📒️ Bounded first request time for a compiler unit within its authenticated parent grant. */
export type FirstAsksV1=Readonly<{take:(key:string)=>number;release:(key:string)=>void}>;
const policy=schema.definitions.Policy.const;

/** 🔖️ Reuses recent requests from the same grant and falls back to bounded process-local memory when shared storage is unavailable. */
export function firstAsksV1(directory:string|undefined,now:()=>number,keepMilliseconds:number,scope?:string):FirstAsksV1{
 const storage=directory&&scope?join(directory,policy.directory):undefined,rows=new Map<string,number>();
 const recent=(at:unknown,current:number):at is number=>typeof at==="number"&&Number.isSafeInteger(at)&&at>=0&&at<=current&&current-at<keepMilliseconds;
 const shared=<T>(key:string,body:(path:string)=>T):T|undefined=>{
  if(!storage)return undefined;
  const digest=createHash("sha256").update(JSON.stringify([scope,key])).digest("hex").slice(0,32);
  try{
   mkdirSync(storage,{recursive:true});
   const claim=tryClaimV1(storage,digest);
   if(!claim)return undefined;
   try{return body(join(storage,digest+".json"));}finally{claim.release();}
  }catch{return undefined;}
 };
 const read=(path:string):unknown=>{
  let descriptor:number;
  try{descriptor=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));}
  catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
  try{
   const facts=fstatSync(descriptor);
   const current=lstatSync(path);
   if(!facts.isFile()||!current.isFile()||facts.dev!==current.dev||facts.ino!==current.ino||facts.size>policy.maximumBytes)return undefined;
   const bytes=Buffer.alloc(policy.maximumBytes+1),count=readSync(descriptor,bytes,0,bytes.length,0);
   if(count>policy.maximumBytes)return undefined;
   try{const row=JSON.parse(bytes.subarray(0,count).toString("utf8"));return row&&Object.keys(row).length===2&&row.version===policy.version?row.atMs:undefined;}catch{return undefined;}
  }finally{closeSync(descriptor);}
 };
 const remember=(key:string,at:number):number=>{
  rows.delete(key);rows.set(key,at);
  if(rows.size>policy.maximumMemoryEntries)rows.delete(rows.keys().next().value!);
  return at;
 };
 return Object.freeze({
  take:(key:string):number=>{
   const at=now(),local=rows.get(key);
   const persisted=shared(key,path=>{
    const previous=read(path);
    if(recent(previous,at))return previous;
    const temporary=path+"."+randomBytes(4).toString("hex");
    try{writeFileSync(temporary,JSON.stringify({version:policy.version,atMs:at}),{flag:"wx"});renameSync(temporary,path);}
    finally{rmSync(temporary,{force:true});}
    return at;
   });
   return remember(key,persisted??(recent(local,at)?local:at));
  },
  release:(key:string):void=>{rows.delete(key);shared(key,path=>rmSync(path,{force:true}));}
 });
}
