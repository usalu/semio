import {mkdir,readFile,rename,stat,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {blobPathV1,copyVerifiedV1,listOriginsV1,readThroughReplacementV1,replaceOriginFileV1,storeBlobV1,storePathsV1} from "../../📒️journal/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📣️ One lost edit: the path, the origin that lost with the hash and size of the bytes it lost, the winning origin, event and content (`null` when the winner leaves no bytes), whether the lost bytes are stored by hash in the fleet store, and the wall time of the decision. */
export type ConflictRecordV1=Readonly<{path:string;loserOrigin:string;loserSha256:string;loserBytes:number;retrievable:boolean;winnerOrigin:string;winnerHlc:string;winnerOperation:"put"|"delete"|"link"|"structure";winnerSha256:string|null;baseSha256?:string|null;atMs:number}>;

/** 📒️ The ledger of one origin as the store holds it: `origins/<origin>/conflicts.json`, newest record last. */
export type ConflictLedgerFileV1=Readonly<{version:1;originId:string;conflicts:readonly ConflictRecordV1[]}>;

/** 🗂️ A record as the local ledger keeps it: `kept` is the local copy that is still to be stored by hash. */
export type LocalConflictV1=ConflictRecordV1&Readonly<{kept:string|null}>;

/** 🏠️ Where and for whom a replica keeps its ledger: the local state directory, the store, the origin and the clock. */
export type ConflictHomeV1=Readonly<{directory:string;storeRoot:string;originId:string;now:()=>number}>;

/** 🔢️ How many records a ledger keeps; the newest win. */
export const conflictLimitV1=1000;

const validators=new Map<string,CompiledJsonSchemaSubset>(),chains=new Map<string,Promise<unknown>>();

function validate(definition:"Ledger"|"Fixture"|"Record",value:unknown):boolean{
 let validator=validators.get(definition);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema);validators.set(definition,validator);}
 return validator.validate(value).length===0;
}

/** 🧾️ Tells whether a value is a closed conflict ledger (what a peer's `conflicts.json` must be before anyone reads it). */
export const isConflictLedgerV1=(value:unknown):value is ConflictLedgerFileV1=>validate("Ledger",value);

const keyOf=(record:ConflictRecordV1):string=>`${record.path}\0${record.winnerHlc}\0${record.loserSha256}`;

/** ➕️ Appends one record unless the same loss (path, winner event, lost content) is already in the ledger, keeps the newest `cap` records and returns the new list; a round that is repeated after a failure never records twice. */
export function appendConflictV1<T extends ConflictRecordV1>(records:readonly T[],record:T,cap:number=conflictLimitV1):readonly T[]{
 const key=keyOf(record);
 if(records.some(item=>keyOf(item)===key))return records;
 const next=[...records,record];
 return next.length>cap?next.slice(next.length-cap):next;
}

/** 🔔️ The records newer than the acknowledgement; they are what the notice counts. */
export const unacknowledgedV1=<T extends ConflictRecordV1>(records:readonly T[],ackMs:number):readonly T[]=>records.filter(item=>item.atMs>ackMs);

/** 🧪️ Replays the vectors of a fixture: per vector the indexes of the appended records that remain in the ledger, in order. */
export function replayConflictVectorsV1(fixture:unknown):readonly (readonly number[])[]{
 if(!validate("Fixture",fixture))throw Error("Closed conflict fixture required");
 return (fixture as {vectors:readonly {cap:number;appends:readonly ConflictRecordV1[]}[]}).vectors.map(vector=>{
  let kept:readonly {index:number;record:ConflictRecordV1}[]=[];
  vector.appends.forEach((record,index)=>{
   const current=kept.map(item=>item.record),next=appendConflictV1(current,record,vector.cap);
   if(next!==current)kept=next.map(item=>kept.find(held=>held.record===item)??{index,record:item});
  });
  return kept.map(item=>item.index);
 });
}

const localPath=(home:ConflictHomeV1):string=>join(home.directory,"conflicts.json");
const ackPath=(home:ConflictHomeV1):string=>join(home.directory,"conflicts-ack.json");

async function readJson(file:string):Promise<unknown>{
 try{return JSON.parse(await readFile(file,"utf8"));}catch(error){if((error as {code?:string}).code==="ENOENT"||error instanceof SyntaxError)return undefined;throw error;}
}

async function replaceLocal(file:string,text:string):Promise<void>{
 await mkdir(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.tmp`;
 await writeFile(temporary,text);
 await rename(temporary,file);
}

/** 📖️ Reads the local ledger of this origin (empty when there is none; a record that is not closed is left out). */
export async function readLocalConflictsV1(home:ConflictHomeV1):Promise<readonly LocalConflictV1[]>{
 const value=await readJson(localPath(home)) as {conflicts?:unknown}|undefined,list=value?.conflicts;
 if(!Array.isArray(list))return [];
 return (list as LocalConflictV1[]).filter(item=>validate("Record",publicConflictV1(item)));
}

async function serialised<T>(home:ConflictHomeV1,work:()=>Promise<T>):Promise<T>{
 const key=localPath(home),turn=(chains.get(key)??Promise.resolve()).then(work,work);
 chains.set(key,turn.catch(()=>undefined));
 return turn;
}

async function writeLocal(home:ConflictHomeV1,records:readonly LocalConflictV1[]):Promise<void>{
 await replaceLocal(localPath(home),JSON.stringify({version:1,originId:home.originId,conflicts:records}));
}

/** ✍️ Records one lost edit in the local ledger (and returns the record that was written, or `undefined` when the same loss was recorded before). It stays local until `publishConflictsV1` moves it and its lost bytes into the store. */
export function recordConflictV1(home:ConflictHomeV1,input:Readonly<{path:string;loserOrigin?:string;baseSha256?:string|null;winnerOrigin:string;winnerHlc:string;winnerOperation:ConflictRecordV1["winnerOperation"];winnerSha256:string|null;loserSha256:string;loserBytes:number;kept:string|null}>):Promise<LocalConflictV1|undefined>{
 return serialised(home,async()=>{
  const record:LocalConflictV1={path:input.path,loserOrigin:input.loserOrigin??home.originId,loserSha256:input.loserSha256,loserBytes:input.loserBytes,retrievable:false,winnerOrigin:input.winnerOrigin,winnerHlc:input.winnerHlc,winnerOperation:input.winnerOperation,winnerSha256:input.winnerSha256,...input.baseSha256===undefined?{}:{baseSha256:input.baseSha256},atMs:home.now(),kept:input.kept};
  const before=await readLocalConflictsV1(home),after=appendConflictV1(before,record);
  if(after===before)return undefined;
  await writeLocal(home,after);
  return record;
 });
}

/** 🧾️ The record without its local-only fields: what the store ledger and the listing hold. */
export function publicConflictV1(item:LocalConflictV1):ConflictRecordV1{
 return {path:item.path,loserOrigin:item.loserOrigin,loserSha256:item.loserSha256,loserBytes:item.loserBytes,retrievable:item.retrievable,winnerOrigin:item.winnerOrigin,winnerHlc:item.winnerHlc,winnerOperation:item.winnerOperation,winnerSha256:item.winnerSha256,...item.baseSha256===undefined?{}:{baseSha256:item.baseSha256},atMs:item.atMs};
}

const published=new Map<string,string>();

/** 📤️ Moves the local ledger into the store: first the lost bytes of every record that is not yet stored (an immutable blob named by its hash, so it survives the local `lost` retention), then the ledger file `origins/<origin>/conflicts.json` as a whole. A store that cannot be reached leaves the bytes pending (the ledger is still tried); a lost copy that is gone leaves its record listed as not retrievable. Returns how many records exist, how many are retrievable and how many bytes still wait. */
export function publishConflictsV1(home:ConflictHomeV1,signal?:AbortSignal):Promise<Readonly<{records:number;stored:number;pending:number}>>{
 return serialised(home,async()=>{
  const before=await readLocalConflictsV1(home),records=[...before];
  let pending=0;
  for(let index=0;index<records.length;index++){
   const item=records[index]!;
   if(item.retrievable||item.kept===null)continue;
   signal?.throwIfAborted();
   if(!await stat(item.kept).then(()=>true,()=>false)){records[index]={...item,kept:null};continue;}
   try{
    const stored=await storeBlobV1(home.storeRoot,home.originId,item.kept,{known:{sha256:item.loserSha256,bytes:item.loserBytes},signal});
    records[index]=stored.stable?{...item,retrievable:true,kept:null}:{...item,kept:null};
   }catch{pending++;}
  }
  if(JSON.stringify(records)!==JSON.stringify(before))await writeLocal(home,records);
  const text=JSON.stringify({version:1,originId:home.originId,conflicts:records.map(publicConflictV1)}),key=localPath(home);
  if(records.length>0&&published.get(key)!==text){await replaceOriginFileV1(home.storeRoot,home.originId,"conflicts.json",text);published.set(key,text);}
  return {records:records.length,stored:records.filter(item=>item.retrievable).length,pending};
 });
}

/** 📚️ Reads the ledger of one origin from the store; an absent, damaged or foreign ledger is an empty one. */
export async function readStoreConflictsV1(storeRoot:string,originId:string):Promise<readonly ConflictRecordV1[]>{
 const text=await readThroughReplacementV1(()=>readFile(join(storePathsV1(storeRoot).origins,originId,"conflicts.json"),"utf8")).catch(()=>undefined);
 if(text===undefined)return [];
 try{const value=JSON.parse(text) as unknown;return isConflictLedgerV1(value)&&value.originId===originId?value.conflicts:[];}catch{return [];}
}

/** 🔭️ Lists the conflicts of every origin (or of one) in the store, oldest first. */
export async function listConflictsV1(storeRoot:string,loser?:string):Promise<readonly ConflictRecordV1[]>{
 const origins=loser===undefined?await listOriginsV1(storeRoot):[loser];
 const all=(await Promise.all(origins.map(origin=>readStoreConflictsV1(storeRoot,origin)))).flat();
 return all.sort((left,right)=>left.atMs-right.atMs||(left.path<right.path?-1:left.path>right.path?1:0));
}

/** 🧷️ Every content hash a store ledger keeps retrievable; the blob reclaim treats them as referenced. */
export async function conflictHashesV1(storeRoot:string):Promise<ReadonlySet<string>>{
 const hashes=new Set<string>();
 for(const origin of await listOriginsV1(storeRoot))for(const item of await readStoreConflictsV1(storeRoot,origin))if(item.retrievable)hashes.add(item.loserSha256);
 return hashes;
}

/** 📥️ Writes the lost bytes of a recorded conflict, found by their hash, to a file; `missing` when no blob is stored, `corrupt` when the blob does not hash to its name (nothing is written then). */
export async function retrieveConflictV1(storeRoot:string,sha256:string,target:string,signal?:AbortSignal):Promise<"ok"|"missing"|"corrupt">{
 await mkdir(dirname(target),{recursive:true});
 try{return await copyVerifiedV1(blobPathV1(storeRoot,sha256),target,sha256,{signal});}
 catch(error){if((error as {code?:string}).code==="ENOENT")return "missing";throw error;}
}

/** ✅️ Marks every conflict recorded so far as seen, so the notice stops until the next loss. */
export async function acknowledgeConflictsV1(home:ConflictHomeV1):Promise<number>{
 const count=(await readLocalConflictsV1(home)).length;
 await replaceLocal(ackPath(home),JSON.stringify({version:1,ackMs:home.now()}));
 return count;
}

/** 🔔️ The conflicts this origin lost since it last acknowledged. */
export async function pendingNoticeV1(home:ConflictHomeV1):Promise<readonly LocalConflictV1[]>{
 const ack=await readJson(ackPath(home)) as {ackMs?:unknown}|undefined;
 return unacknowledgedV1(await readLocalConflictsV1(home),typeof ack?.ackMs==="number"?ack.ackMs:-1);
}
