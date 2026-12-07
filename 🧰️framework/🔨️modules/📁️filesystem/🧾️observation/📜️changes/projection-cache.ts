import {createHash,randomBytes} from "node:crypto";
import {closeSync,mkdirSync,openSync,readSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import schema from "./🧬️schema/coverage.json" with {type:"json"};
import {validProjectionCursorV1,validProjectionFenceV1,type ChangeCoverageV1} from "./coverage.ts";
import type {ChangeCursorV1} from "./🟦️.ts";
import type {ChangeJournalClientV1} from "./🧭️client/🟦️.ts";

const maximum=schema.definitions.ProjectionPolicy.const.maximumRecordBytes;
const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
type RecordV1=Readonly<{version:1;identity:string;cursor:ChangeCursorV1;digest:string;payload:string}>;
type RetainedV1<Value>=Readonly<{value:Value;cursor:ChangeCursorV1}>;
/** 🧰️ A private machine-state record and an owning reader bound to the physical root and semantic policy. */
export type ProjectionCacheOptionsV1<Value>=Readonly<{
 client:ChangeJournalClientV1;file:string;policy:string;scopes:readonly string[];opaque:ChangeCoverageV1;
 physicalIdentity:()=>string|undefined;validate:(value:unknown)=>value is Value;scan:()=>Promise<Value>;signal?:AbortSignal;
}>;

function retained<Value>(file:string,identity:string,validate:(value:unknown)=>value is Value):RetainedV1<Value>|undefined{
 try{
  const descriptor=openSync(file,"r");
  let text:string;
  try{
   const pieces:Buffer[]=[];let total=0;
   for(;;){
    const piece=Buffer.allocUnsafe(Math.min(65536,maximum+1-total)),count=readSync(descriptor,piece,0,piece.length,null);
    if(count===0)break;
    total+=count;
    if(total>maximum)return;
    pieces.push(piece.subarray(0,count));
   }
   text=new TextDecoder("utf-8",{fatal:true}).decode(Buffer.concat(pieces,total));
  }finally{closeSync(descriptor);}
  const record=JSON.parse(text) as Partial<RecordV1>;
  if(!record||Object.keys(record).length!==5||record.version!==1||record.identity!==identity||!validProjectionCursorV1(record.cursor)
    ||typeof record.payload!=="string"||record.digest!==hash(record.payload))return;
  const value:unknown=JSON.parse(record.payload);
  if(validate(value))return {value,cursor:record.cursor};
 }catch{}
}

function publish<Value>(options:ProjectionCacheOptionsV1<Value>,identity:string,cursor:ChangeCursorV1,value:Value):void{
 const temporary=options.file+"."+randomBytes(8).toString("hex")+".tmp";
 try{
  const kept=retained(options.file,identity,options.validate);
  if(kept?.cursor.epoch===cursor.epoch&&kept.cursor.seq>=cursor.seq)return;
  const payload=JSON.stringify(value);
  if(typeof payload!=="string")return;
  const record=JSON.stringify({version:1,identity,cursor,digest:hash(payload),payload} satisfies RecordV1);
  if(Buffer.byteLength(record)>maximum)return;
  mkdirSync(dirname(options.file),{recursive:true,mode:0o700});
  writeFileSync(temporary,record,{flag:"wx",mode:0o600});
  renameSync(temporary,options.file);
 }catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 📂️ Reads or freshly scans one projection. A clean coverage fence is required both to reuse and to publish a sealed result. */
export async function readCoveredProjectionV1<Value>(options:ProjectionCacheOptionsV1<Value>):Promise<Readonly<{value:Value;reused:boolean}>>{
 const {client,file,policy,validate,physicalIdentity,scan,signal}=options;
 const scopes=[...options.scopes],opaque={rooted:[...options.opaque.rooted],names:[...options.opaque.names]};
 const identity=()=>{
  try{const physical=physicalIdentity();return physical&&policy?hash(JSON.stringify([policy,physical,scopes,opaque])):undefined;}catch{return undefined;}
 };
 const unchanged=async(prior:string,before:ChangeCursorV1)=> {
  try{
   const after=await client.sinceCovered?.(before,scopes,opaque,signal);
   return after?.exact&&validProjectionFenceV1(prior,identity()??"",before,after.cursor,after.rows.length>0)?after.cursor:undefined;
  }catch{signal?.throwIfAborted();return undefined;}
 };
 signal?.throwIfAborted();
 const observed=identity(),record=observed===undefined?undefined:retained(file,observed,validate);
 if(observed!==undefined&&record!==undefined&&await unchanged(observed,record.cursor))return {value:record.value,reused:true};

 let before:ChangeCursorV1|undefined;
 const start=identity();
 if(start!==undefined&&client.cursorCovered!==undefined&&client.sinceCovered!==undefined){
  try{const candidate=await client.cursorCovered(scopes,opaque,signal);if(validProjectionCursorV1(candidate))before=candidate;}catch{signal?.throwIfAborted();}
 }
 signal?.throwIfAborted();
 const value=await scan();
 signal?.throwIfAborted();
 if(start!==undefined&&before!==undefined){
  const after=await unchanged(start,before);
  if(after!==undefined&&validate(value))publish(options,start,after,value);
 }
 return {value,reused:false};
}
