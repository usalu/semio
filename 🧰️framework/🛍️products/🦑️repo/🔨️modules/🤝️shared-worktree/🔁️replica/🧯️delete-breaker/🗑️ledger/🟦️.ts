import {appendFile,mkdir,open,readdir,readFile,rename,rm,stat} from "node:fs/promises";
import {hostname} from "node:os";
import {join} from "node:path";
import {randomBytes} from "node:crypto";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {ensureStoreDirectoryV1,storePathsV1} from "../../../📒️journal/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {DELETE_TRASH_RETENTION_MILLISECONDS_V1,type DeleteIntentV1} from "../🟦️.ts";
export {DELETE_TRASH_RETENTION_MILLISECONDS_V1};

/** 🧾️ The audit record of one published delete batch: who, when, how many, which process or agent when known, which intent covered it. */
export type DeleteBatchV1=Readonly<{version:1;id:string;origin:string;machine:string;pid:number;reason:DeleteAdmissionV1;wallMs:number;count:number;sample:readonly string[];process?:string;intent?:string;note?:string}>;
/** 🧾️ Why a published delete batch was let through: within the limits, covered by a declared intent, or confirmed by the operator. */
export type DeleteAdmissionV1="within-limits"|"intent"|"confirmed";
/** 🧾️ What the daemon did with a delete batch it did not simply publish. */
export type DeleteDecisionKindV1="paused"|"vacant"|"quarantined"|"released"|"confirmed"|"discarded";
/** 🧾️ One line of the audit log of the daemon: which decision, for which origin, on which machine and daemon process, how many deletes and why. */
export type DeleteDecisionV1=Readonly<{version:1;wallMs:number;kind:DeleteDecisionKindV1;origin:string;machine:string;pid:number;count:number;reason:string;sample:readonly string[]}>;
const AUDIT_LOG_V1:Readonly<{fileName:string;rotationBytes:number}>=schema.definitions.AuditLog.const;
/** 🗑️ One deleted path of a batch with what a restore needs. */
export type DeleteRowV1=Readonly<{path:string;base:string|null;kind:"file"|"link"|"none";executable?:boolean;target?:string}>;

const validators=new Map<string,ReturnType<typeof compileJsonSchemaSubset>>();
function check(definition:string,value:unknown,message:string):void{
 let validator=validators.get(definition);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema);validators.set(definition,validator);}
 const errors=validator.validate(value);
 if(errors.length>0)throw Error(`${message}: ${errors[0]}`);
}

/** ☑️ Validates one row of a batch as strictly as the Rust ledger: a closed object, a relative path without empty, `.` or `..` segments, a content hash only on a file, and an `executable` flag on every file. */
function checkRow(value:unknown,message:string):void{
 check("Row",value,message);
 const row=value as DeleteRowV1;
 if(row.path.split("/").some(part=>part===""||part==="."||part===".."))throw Error(`${message}: path`);
 if(row.base!==null&&row.kind!=="file")throw Error(`${message}: base`);
 if(row.kind==="file"&&row.executable===undefined)throw Error(`${message}: executable`);
 if(row.kind==="link"&&row.target===undefined)throw Error(`${message}: target`);
 if(row.kind!=="file"&&row.executable!==undefined||row.kind!=="link"&&row.target!==undefined)throw Error(`${message}: extra`);
}

/** 📂️ Where the batches of an origin live in the store. */
export const deleteBatchDirectoryV1=(storeRoot:string,origin:string):string=>join(storePathsV1(storeRoot).root,"deletes",origin);
/** 📂️ Where the declared intents of an origin live in the store. */
export const deleteIntentDirectoryV1=(storeRoot:string,origin:string):string=>join(storePathsV1(storeRoot).root,"intents",origin);

const missing=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT";
const names=async(directory:string):Promise<string[]>=>readdir(directory).catch(error=>{if(missing(error))return [];throw error;});

async function writeAtomic(directory:string,name:string,text:string):Promise<void>{
 const temporary=join(directory,`${name}.${randomBytes(4).toString("hex")}.tmp`),handle=await open(temporary,"w");
 try{await handle.writeFile(text);await handle.sync();}finally{await handle.close();}
 try{await rename(temporary,join(directory,name));}catch(error){await rm(temporary,{force:true});throw error;}
}

/** 🧾️ The identifier of a batch: thirteen digits of the wall clock, then a random suffix, so the names sort by time. */
export const newDeleteBatchIdV1=(wallMs:number):string=>`${String(wallMs).padStart(13,"0")}-${randomBytes(3).toString("hex")}`;

/** ✍️ Publishes the audit record of a delete batch with one row per path, before its delete events are appended, so the blobs stay reachable for the retention even if the daemon dies in between. */
export async function writeDeleteBatchV1(storeRoot:string,batch:DeleteBatchV1,rows:readonly DeleteRowV1[]):Promise<void>{
 check("Batch",batch,"Closed delete batch required");
 for(const row of rows)checkRow(row,"Closed delete row required");
 const directory=deleteBatchDirectoryV1(storeRoot,batch.origin);
 await ensureStoreDirectoryV1(storeRoot,directory);
 await writeAtomic(directory,`${batch.id}.jsonl`,[batch,...rows].map(line=>`${JSON.stringify(line)}\n`).join(""));
}

/** 📖️ Reads the header of every batch of the retention window, newest first. */
export async function listDeleteBatchesV1(storeRoot:string,sinceMs:number,origin?:string):Promise<readonly DeleteBatchV1[]>{
 const root=join(storePathsV1(storeRoot).root,"deletes"),found:DeleteBatchV1[]=[];
 for(const name of origin===undefined?await names(root):[origin]){
  for(const file of await names(join(root,name))){
   if(!file.endsWith(".jsonl")||Number(file.slice(0,13))<sinceMs)continue;
   const handle=await open(join(root,name,file),"r").catch(error=>{if(missing(error))return undefined;throw error;});
   if(handle===undefined)continue;
   try{
    const buffer=Buffer.alloc(8192),{bytesRead}=await handle.read(buffer,0,buffer.length,0),line=buffer.subarray(0,bytesRead).toString("utf8").split("\n")[0]!;
    const header=JSON.parse(line) as DeleteBatchV1;check("Batch",header,"Closed delete batch required");found.push(header);
   }catch{}finally{await handle.close();}
  }
 }
 return found.sort((left,right)=>left.id<right.id?1:left.id>right.id?-1:0);
}

/** 📖️ Reads the rows of one batch; a damaged row ends the batch, or fails the read when `strict` (the reclaim of blobs must not go on with a trash it cannot read). */
export async function readDeleteBatchV1(storeRoot:string,origin:string,id:string,strict:boolean=false):Promise<Readonly<{batch:DeleteBatchV1;rows:readonly DeleteRowV1[]}>|undefined>{
 const text=await readFile(join(deleteBatchDirectoryV1(storeRoot,origin),`${id}.jsonl`),"utf8").catch(error=>{if(missing(error))return undefined;throw error;});
 if(text===undefined)return undefined;
 const lines=text.split("\n").filter(line=>line!==""),rows:DeleteRowV1[]=[];
 let batch:DeleteBatchV1;
 try{batch=JSON.parse(lines[0]!) as DeleteBatchV1;check("Batch",batch,"Closed delete batch required");}catch{return undefined;}
 for(const line of lines.slice(1)){try{const row=JSON.parse(line) as DeleteRowV1;checkRow(row,"Closed delete row required");rows.push(row);}catch(error){if(strict)throw Error(`Closed delete batch required: ${id}: ${(error as Error).message}`);break;}}
 return {batch,rows};
}

/** 🛟️ Hands every content hash that a batch of the retention window names to `add`: the reclaim of blobs keeps these blobs, which is the 24 h trash. */
export async function trashHashesV1(storeRoot:string,nowMs:number,add:(sha256:string)=>void,retentionMs:number=DELETE_TRASH_RETENTION_MILLISECONDS_V1):Promise<number>{
 let batches=0;
 for(const batch of await listDeleteBatchesV1(storeRoot,nowMs-retentionMs)){
  const read=await readDeleteBatchV1(storeRoot,batch.origin,batch.id,true);
  if(read===undefined)continue;
  batches++;
  for(const row of read.rows)if(row.base!==null)add(row.base);
 }
 return batches;
}

/** 🧹️ Removes the batch records older than the retention. */
export async function pruneDeleteBatchesV1(storeRoot:string,nowMs:number,retentionMs:number=DELETE_TRASH_RETENTION_MILLISECONDS_V1):Promise<number>{
 const root=join(storePathsV1(storeRoot).root,"deletes");
 let removed=0;
 for(const origin of await names(root))for(const file of await names(join(root,origin))){
  if(!file.endsWith(".jsonl")||!/^[0-9]{13}-/u.test(file)||Number(file.slice(0,13))>=nowMs-retentionMs)continue;
  await rm(join(root,origin,file),{force:true});removed++;
 }
 return removed;
}

/** ✍️ Declares an intent in the store. */
export async function writeDeleteIntentV1(storeRoot:string,intent:DeleteIntentV1):Promise<void>{
 check("Intent",intent,"Closed delete intent required");
 if(intent.prefix.split("/").some(part=>part===""||part==="."||part===".."))throw Error(`Declared intent prefix required: ${intent.prefix}`);
 const directory=deleteIntentDirectoryV1(storeRoot,intent.origin);
 await ensureStoreDirectoryV1(storeRoot,directory);
 await writeAtomic(directory,`${intent.id}.json`,JSON.stringify(intent));
}

/** 📖️ Reads the intents of an origin that are not expired at `nowMs`; a damaged file is skipped. */
export async function readDeleteIntentsV1(storeRoot:string,origin:string,nowMs:number):Promise<readonly DeleteIntentV1[]>{
 const directory=deleteIntentDirectoryV1(storeRoot,origin),found:DeleteIntentV1[]=[];
 for(const file of await names(directory)){
  if(!file.endsWith(".json"))continue;
  try{const intent=JSON.parse(await readFile(join(directory,file),"utf8")) as DeleteIntentV1;check("Intent",intent,"Closed delete intent required");if(intent.untilMs>nowMs)found.push(intent);}catch{}
 }
 return found;
}

/** 🖥️ The machine a record names: the host name of the process that writes it. */
export const deleteMachineV1=():string=>hostname();

/** 📂️ Where the audit log of the decisions of the daemon lives, below its state directory. */
export const deleteAuditPathV1=(directory:string):string=>join(directory,AUDIT_LOG_V1.fileName);

/** ✍️ Appends one decision to the audit log of the daemon; the log rotates to `.1` at its size limit, so it never grows without bound. */
export async function appendDeleteDecisionV1(directory:string,decision:DeleteDecisionV1):Promise<void>{
 check("Decision",decision,"Closed delete decision required");
 const file=deleteAuditPathV1(directory);
 await mkdir(directory,{recursive:true});
 if(((await stat(file).catch(()=>undefined))?.size??0)>=AUDIT_LOG_V1.rotationBytes)await rename(file,`${file}.1`);
 await appendFile(file,`${JSON.stringify(decision)}\n`);
}

/** 📖️ The newest `limit` decisions of the audit log, oldest first; a damaged line is skipped. */
export async function readDeleteDecisionsV1(directory:string,limit:number):Promise<readonly DeleteDecisionV1[]>{
 const found:DeleteDecisionV1[]=[];
 for(const file of [`${deleteAuditPathV1(directory)}.1`,deleteAuditPathV1(directory)]){
  for(const line of (await readFile(file,"utf8").catch(()=>"")).split("\n")){
   if(line==="")continue;
   try{const decision=JSON.parse(line) as DeleteDecisionV1;check("Decision",decision,"Closed delete decision required");found.push(decision);}catch{}
  }
 }
 return found.slice(-limit);
}
