import {readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {ownersOfAdmissionMemoV1,readAdmissionMemoV1,type StoredAdmissionMemoV1} from "../🧠️admission-memo/🟦️.ts";
import {readForgottenPathsV1,rowsForgottenV1} from "../🪦️forgotten-paths/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const limits=schema.$defs.Limits.const;
const FILE_V1=/^([0-9a-f]{64})\.(admission|partial\.\d{6})\.json$/u;

export type SiblingReseedV1={
 look(force?:boolean):Promise<{files:number;owners:number;pending:number;skipped:number}>;
 maybe():Promise<void>;
 close():Promise<void>;
};

/** 🔄️ Looks again at the memos and partial segments other selections publish while this read still discovers owners, so a concurrent wider scope that publishes later still lends its owners to the owners not yet discovered here. The first look comes one interval after creation (the start seed just read what exists). The directory listing is the index: a file whose size and time are the consumed ones is skipped without being opened, partial segments (small, append-only) come before whole memos, and a memo is consumed in slices (`maximumOwnersPerLook`, `maximumFilesPerLook`) through one resumable cursor, so a memo of hundreds of megabytes costs a slice per look and never one whole read. Own scope, foreign formats, oversized files and owners the caller already knows are skipped, and a seeded owner still revalidates its own rows before it answers.
 * @see ../🌱️sibling-seed/🟦️.ts
 * @see ./🧪️tests/🟦️.ts */
export function createSiblingReseedV1(input:{readonly directory:string;readonly scope:string;readonly format:string;readonly known:()=>Iterable<string>;readonly seed:(suffix:string,facts:unknown,rows:readonly unknown[])=>void;readonly signal?:AbortSignal;readonly now?:()=>number;readonly intervalMilliseconds?:number;readonly maximumOwnersPerLook?:number;readonly maximumFilesPerLook?:number}):SiblingReseedV1{
 const consumed=new Map<string,string>(),known=new Set<string>(),now=input.now??Date.now,interval=input.intervalMilliseconds??limits.intervalMilliseconds,ownerLimit=input.maximumOwnersPerLook??limits.maximumOwnersPerLook,fileLimit=input.maximumFilesPerLook??limits.maximumFilesPerLook;
 let cursor:{name:string;stamp:string;at:number;scope:string;lent:StoredAdmissionMemoV1;owners:AsyncGenerator<{suffix:string;facts:unknown;rows:readonly unknown[]}>}|undefined,last=now(),busy=false;
 const stampOf=(size:number,at:number)=>size+":"+at;
 const drop=async()=>{const open=cursor;cursor=undefined;if(open!==undefined){try{await open.owners.return(undefined);}catch{}await open.lent.close().catch(()=>undefined);}};
 const index=()=>{
  const found:{name:string;scope:string;partial:boolean;size:number;at:number;stamp:string}[]=[];let skipped=0;
  try{
   for(const name of readdirSync(input.directory)){
    const match=FILE_V1.exec(name);
    if(match===null||match[1]===input.scope)continue;
    try{
     const status=statSync(join(input.directory,name));
     if(!status.isFile()||status.size>limits.maximumMemoBytes)continue;
     const stamp=stampOf(status.size,status.mtimeMs);
     if(consumed.get(name)===stamp)continue;
     found.push({name,scope:match[1]!,partial:match[2]!.startsWith("partial"),size:status.size,at:status.mtimeMs,stamp});
    }catch{skipped++;}
   }
  }catch{return{found,skipped:skipped+1};}
  found.sort((a,b)=>Number(b.partial)-Number(a.partial)||b.at-a.at||(a.name<b.name?-1:1));
  return{found,skipped};
 };
 const look=async(force=false):Promise<{files:number;owners:number;pending:number;skipped:number}>=>{
  if(busy)return{files:0,owners:0,pending:0,skipped:0};
  if(!force&&now()-last<interval)return{files:0,owners:0,pending:0,skipped:0};
  busy=true;last=now();
  try{
   input.signal?.throwIfAborted();
   for(const suffix of input.known())known.add(suffix);
   const{found,skipped}=index();let files=0,owners=0;
   if(cursor!==undefined&&!found.some(entry=>entry.name===cursor!.name&&entry.stamp===cursor!.stamp))await drop();
   const queue=cursor===undefined?found:[...found.filter(entry=>entry.name===cursor!.name&&entry.stamp===cursor!.stamp),...found.filter(entry=>entry.name!==cursor!.name)];
   for(const entry of queue){
    if(owners>=ownerLimit||files>=fileLimit)break;
    input.signal?.throwIfAborted();
    if(cursor===undefined||cursor.name!==entry.name){
     await drop();
     const lent=await readAdmissionMemoV1(join(input.directory,entry.name),entry.scope,value=>value.format===input.format);
     if(lent===undefined){consumed.set(entry.name,entry.stamp);continue;}
     cursor={name:entry.name,stamp:entry.stamp,at:entry.at,scope:entry.scope,lent,owners:ownersOfAdmissionMemoV1(lent,known)};
    }
    files++;
    const forgotten=readForgottenPathsV1(join(input.directory,cursor.scope+".forgotten.json"));
    for(;;){
     if(owners>=ownerLimit)break;
     const next=await cursor.owners.next();
     if(next.done===true){consumed.set(cursor.name,cursor.stamp);await drop();break;}
     const owner=next.value;
     if(rowsForgottenV1(forgotten,owner.rows,cursor.at))continue;
     input.seed(owner.suffix,owner.facts,owner.rows);known.add(owner.suffix);owners++;
    }
   }
   return{files,owners,pending:found.filter(entry=>consumed.get(entry.name)!==entry.stamp).length,skipped};
  }finally{busy=false;}
 };
 return Object.freeze({
  look,
  async maybe(){try{await look();}catch(error){if(input.signal?.aborted===true)throw error;}},
  async close(){await drop();}
 });
}
