import {createHash} from "node:crypto";
import {mkdir,open,readFile,rename,rm,stat} from "node:fs/promises";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {blobPathV1,copyVerifiedV1,listOriginsV1,readThroughReplacementV1,replaceOriginFileV1,storeBlobV1,storePathsV1} from "../../📒️journal/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 🧭️ Why an edit lost: a `clash` of two edits, a `stale-file` that was older than the head, a `replayed-history` of content the fleet had replaced. */
export type ConflictReasonLedgerV1="clash"|"stale-file"|"replayed-history";

/** 📣️ One lost edit: the path, the origin that lost with the hash and size of the bytes it lost, the winning origin, event and content (`null` when the winner leaves no bytes), whether the lost bytes are stored by hash in the fleet store, and the wall time of the decision. */
export type ConflictRecordV1=Readonly<{path:string;loserOrigin:string;loserSha256:string;loserBytes:number;retrievable:boolean;winnerOrigin:string;winnerHlc:string;winnerOperation:"put"|"delete"|"link"|"structure";winnerSha256:string|null;baseSha256?:string|null;atMs:number;reason?:ConflictReasonLedgerV1}>;

/** 📒️ The ledger of one origin as the store holds it: `origins/<origin>/conflicts.json`, newest record last. */
export type ConflictLedgerFileV1=Readonly<{version:1;originId:string;conflicts:readonly ConflictRecordV1[];ackedMs?:number;pressure?:ConflictPressureV1}>;

/** 🌡️ What a ledger says while its unacknowledged records pass the soft limit: how many, both limits, and whether the hard limit refuses new records. */
export type ConflictPressureV1=Readonly<{unacknowledged:number;soft:number;hard:number;full:boolean}>;

/** 🗂️ A record as the local ledger keeps it: `kept` is the local copy that is still to be stored by hash. */
export type LocalConflictV1=ConflictRecordV1&Readonly<{kept:string|null}>;

/** 🏠️ Where and for whom a replica keeps its ledger: the local state directory, the store, the origin and the clock. */
export type ConflictHomeV1=Readonly<{directory:string;storeRoot:string;originId:string;now:()=>number}>;

/** 🔢️ How many records a ledger keeps before acknowledged ones leave (`Limits` of the schema). */
export const conflictLimitV1:number=schema.definitions.Limits.const.soft;

/** 🛑️ How many unacknowledged records a ledger holds at most; the next one is refused and nothing is replaced (`Limits` of the schema). */
export const conflictHardLimitV1:number=schema.definitions.Limits.const.hard;

const validators=new Map<string,CompiledJsonSchemaSubset>(),chains=new Map<string,Promise<unknown>>();

function validate(definition:"Ledger"|"Fixture"|"Record",value:unknown):boolean{
 let validator=validators.get(definition);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema);validators.set(definition,validator);}
 return validator.validate(value).length===0;
}

/** 🧾️ Tells whether a value is a closed conflict ledger (what a peer's `conflicts.json` must be before anyone reads it). */
export const isConflictLedgerV1=(value:unknown):value is ConflictLedgerFileV1=>validate("Ledger",value);

const keyOf=(record:ConflictRecordV1):string=>`${record.path}\0${record.winnerHlc}\0${record.loserSha256}`;

/** 🧮️ What appending one record does: it was recorded before, the ledger is full, or the new list. */
export type ConflictAppendedV1<T extends ConflictRecordV1>=Readonly<{kind:"duplicate"}|{kind:"full";unacknowledged:number}|{kind:"added";records:readonly T[]}>;

/** ➕️ Appends one record: a loss that is in the ledger is a `duplicate`; at `hard` unacknowledged records the ledger is `full` and stays as it is; otherwise the record is added and, while the ledger holds more than `soft` records, the oldest acknowledged one (`atMs<=ackedMs`) leaves. An unacknowledged record never leaves: the ledger grows past `soft` instead. */
export function appendConflictV1<T extends ConflictRecordV1>(records:readonly T[],record:T,ackedMs:number=-1,soft:number=conflictLimitV1,hard:number=conflictHardLimitV1):ConflictAppendedV1<T>{
 const key=keyOf(record);
 if(records.some(item=>keyOf(item)===key))return {kind:"duplicate"};
 const unacknowledged=records.filter(item=>item.atMs>ackedMs).length;
 if(unacknowledged>=hard)return {kind:"full",unacknowledged};
 const next=[...records,record];
 while(next.length>soft){const position=next.findIndex(item=>item.atMs<=ackedMs);if(position<0)break;next.splice(position,1);}
 return {kind:"added",records:next};
}

/** 🔔️ The records newer than the acknowledgement; they are what the notice counts. */
export const unacknowledgedV1=<T extends ConflictRecordV1>(records:readonly T[],ackMs:number):readonly T[]=>records.filter(item=>item.atMs>ackMs);

/** 🧪️ Replays the vectors of a fixture: per vector the indexes of the appended records that remain in the ledger, in order, and the indexes that were refused. */
export function replayConflictVectorsV1(fixture:unknown):readonly Readonly<{kept:readonly number[];refused:readonly number[]}>[]{
 if(!validate("Fixture",fixture))throw Error("Closed conflict fixture required");
 return (fixture as {vectors:readonly {soft:number;hard:number;ackedMs:number;appends:readonly ConflictRecordV1[]}[]}).vectors.map(vector=>{
  let kept:readonly {index:number;record:ConflictRecordV1}[]=[];
  const refused:number[]=[];
  vector.appends.forEach((record,index)=>{
   const current=kept.map(item=>item.record),next=appendConflictV1(current,record,vector.ackedMs,vector.soft,vector.hard);
   if(next.kind==="full")refused.push(index);
   else if(next.kind==="added")kept=next.records.map(item=>kept.find(held=>held.record===item)??{index,record:item});
  });
  return {kept:kept.map(item=>item.index),refused};
 });
}

/** 🗣️ A message of the texts file with its `{name}` placeholders filled, in English or German. */
export function conflictMessageV1(key:string,language:"en"|"de",variables:Readonly<Record<string,string|number>>={}):string{
 const message=(texts.messages as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>)[key]?.[language]??key;
 return Object.entries(variables).reduce((text,[name,value])=>text.replaceAll(`{${name}}`,String(value)),message);
}

/** 🚫️ Why a lost edit was not recorded (`full`: the hard limit of unacknowledged records, `mismatch`: the bytes are not the named content, `store`, `local`, `cancelled`); the caller replaces nothing, and the same call again completes a record that is already in the local ledger. */
export class ConflictLedgerErrorV1 extends Error{
 declare readonly code:"full"|"mismatch"|"store"|"local"|"cancelled";
 declare readonly details:Readonly<Record<string,string|number>>;
 constructor(code:ConflictLedgerErrorV1["code"],details:ConflictLedgerErrorV1["details"]={}){super(conflictMessageV1(`conflicts.${code}`,"en",details));this.code=code;this.details=details;}
 messageIn(language:"en"|"de"):string{return conflictMessageV1(`conflicts.${this.code}`,language,this.details);}
}

const localPath=(home:ConflictHomeV1):string=>join(home.directory,"conflicts.json");
const ackPath=(home:ConflictHomeV1):string=>join(home.directory,"conflicts-ack.json");

async function readJson(file:string):Promise<unknown>{
 try{return JSON.parse(await readFile(file,"utf8"));}catch(error){if((error as {code?:string}).code==="ENOENT"||error instanceof SyntaxError)return undefined;throw error;}
}

let serial=0;

async function replaceLocal(file:string,text:string):Promise<void>{
 await mkdir(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.${serial++}.tmp`;
 try{
  const handle=await open(temporary,"w");
  try{await handle.writeFile(text);await handle.sync();}finally{await handle.close();}
  await rename(temporary,file);
 }catch(error){await rm(temporary,{force:true});throw error;}
 try{const directory=await open(dirname(file),"r");try{await directory.sync();}finally{await directory.close();}}catch{}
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

/** ✍️ Records one lost edit in the local ledger (and returns the record that was written, or `undefined` when the same loss was recorded before; at the hard limit of unacknowledged records it throws `ConflictLedgerErrorV1` `full`). It stays local until `publishConflictsV1` moves it and its lost bytes into the store. */
export function recordConflictV1(home:ConflictHomeV1,input:Readonly<{path:string;loserOrigin?:string;baseSha256?:string|null;winnerOrigin:string;winnerHlc:string;winnerOperation:ConflictRecordV1["winnerOperation"];winnerSha256:string|null;loserSha256:string;loserBytes:number;kept:string|null}>):Promise<LocalConflictV1|undefined>{
 return serialised(home,async()=>{
  const record:LocalConflictV1={path:input.path,loserOrigin:input.loserOrigin??home.originId,loserSha256:input.loserSha256,loserBytes:input.loserBytes,retrievable:false,winnerOrigin:input.winnerOrigin,winnerHlc:input.winnerHlc,winnerOperation:input.winnerOperation,winnerSha256:input.winnerSha256,...input.baseSha256===undefined?{}:{baseSha256:input.baseSha256},atMs:home.now(),kept:input.kept};
  const before=await readLocalConflictsV1(home),appended=appendConflictV1(before,record,await readAckMs(home));
  if(appended.kind==="duplicate")return undefined;
  if(appended.kind==="full")throw new ConflictLedgerErrorV1("full",{origin:home.originId,count:appended.unacknowledged,limit:conflictHardLimitV1});
  await writeLocal(home,appended.records);
  return record;
 });
}

/** 🧾️ The record without its local-only fields: what the store ledger and the listing hold. */
export function publicConflictV1(item:LocalConflictV1):ConflictRecordV1{
 return {path:item.path,loserOrigin:item.loserOrigin,loserSha256:item.loserSha256,loserBytes:item.loserBytes,retrievable:item.retrievable,winnerOrigin:item.winnerOrigin,winnerHlc:item.winnerHlc,winnerOperation:item.winnerOperation,winnerSha256:item.winnerSha256,...item.baseSha256===undefined?{}:{baseSha256:item.baseSha256},atMs:item.atMs,...item.reason===undefined?{}:{reason:item.reason}};
}

async function readAckMs(home:ConflictHomeV1):Promise<number>{
 const value=await readJson(ackPath(home)) as {ackMs?:unknown}|undefined;
 return typeof value?.ackMs==="number"?value.ackMs:-1;
}

/** 🧾️ The text of the ledger file the store holds, in the key order of the Rust writer: the records, then `ackedMs` from the first acknowledgement on and, while the unacknowledged records pass the soft limit, the `pressure` object. */
export function ledgerTextV1(originId:string,records:readonly ConflictRecordV1[],ackedMs:number,unacknowledged:number=records.filter(item=>item.atMs>ackedMs).length):string{
 return JSON.stringify({version:1,originId,conflicts:records,...ackedMs>=0?{ackedMs}:{},...unacknowledged>conflictLimitV1?{pressure:{unacknowledged,soft:conflictLimitV1,hard:conflictHardLimitV1,full:unacknowledged>=conflictHardLimitV1}}:{}});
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
  const text=ledgerTextV1(home.originId,records.map(publicConflictV1),await readAckMs(home)),key=localPath(home);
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

/** ✅️ Marks every conflict recorded so far as seen, so the notice stops until the next loss, and publishes the acknowledgement as `ackedMs` of the ledger (the fleet then knows which records may leave first); a store that cannot be reached leaves it local until the next publish. The lost bytes stay stored until a record leaves the ledger. */
export async function acknowledgeConflictsV1(home:ConflictHomeV1):Promise<number>{
 const count=(await readLocalConflictsV1(home)).length;
 await replaceLocal(ackPath(home),JSON.stringify({version:1,ackMs:home.now()}));
 await publishConflictsV1(home).catch(()=>undefined);
 return count;
}

/** 🔔️ The conflicts this origin lost since it last acknowledged. */
export async function pendingNoticeV1(home:ConflictHomeV1):Promise<readonly LocalConflictV1[]>{
 const ack=await readJson(ackPath(home)) as {ackMs?:unknown}|undefined;
 return unacknowledgedV1(await readLocalConflictsV1(home),typeof ack?.ackMs==="number"?ack.ackMs:-1);
}

const sha256Of=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const originPattern=/^[a-z0-9][a-z0-9-]{0,39}$/u,shaPattern=/^[0-9a-f]{64}$/u,hlcPattern=/^[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}$/u;

/** 📝️ One lost edit to record durably (`recordConflictStoredV1`): the losing bytes come in memory or as a file and are verified against `loserSha256` before anything is recorded. */
export type StoredConflictInputV1=Readonly<{path:string;loserOrigin:string;loserSha256:string;loserBytes:number;winnerOrigin:string;winnerHlc:string;winnerOperation:ConflictRecordV1["winnerOperation"];winnerSha256:string|null;baseSha256?:string|null;reason:ConflictReasonLedgerV1;losing:Readonly<{bytes:Uint8Array}|{file:string}>}>;

async function loadStrict(home:ConflictHomeV1):Promise<Readonly<{records:readonly LocalConflictV1[];recovered:boolean}>>{
 const file=localPath(home),fromStore=async():Promise<readonly LocalConflictV1[]>=>(await readStoreConflictsV1(home.storeRoot,home.originId)).map(item=>({...item,kept:null}));
 let text:string;
 try{text=await readFile(file,"utf8");}catch(error){
  if((error as {code?:string}).code==="ENOENT"){const records=await fromStore();return {records,recovered:records.length>0};}
  throw new ConflictLedgerErrorV1("local",{reason:String((error as Error).message)});
 }
 try{
  const value=JSON.parse(text) as {version?:unknown;originId?:unknown;conflicts?:unknown};
  if(value.version===1&&value.originId===home.originId&&Array.isArray(value.conflicts)&&(value.conflicts as LocalConflictV1[]).every(item=>validate("Record",publicConflictV1(item))&&(item.kept===null||typeof item.kept==="string")))return {records:value.conflicts as LocalConflictV1[],recovered:false};
 }catch{}
 await rename(file,`${file}.torn-${home.now()}`);
 return {records:await fromStore(),recovered:true};
}

async function storeLosing(home:ConflictHomeV1,input:StoredConflictInputV1,signal?:AbortSignal):Promise<void>{
 const mismatch=():ConflictLedgerErrorV1=>new ConflictLedgerErrorV1("mismatch",{path:input.path,sha:input.loserSha256.slice(0,12)});
 let source:string,temporary:string|undefined;
 if("bytes" in input.losing){
  if(input.losing.bytes.length!==input.loserBytes||sha256Of(input.losing.bytes)!==input.loserSha256)throw mismatch();
  temporary=join(home.directory,`conflicts.${process.pid}.${serial++}.lost`);
  await mkdir(home.directory,{recursive:true});
  const handle=await open(temporary,"w");
  try{await handle.writeFile(input.losing.bytes);await handle.sync();}finally{await handle.close();}
  source=temporary;
 }else source=input.losing.file;
 try{
  const stored=await storeBlobV1(home.storeRoot,home.originId,source,{known:{sha256:input.loserSha256,bytes:input.loserBytes},signal});
  if(!stored.stable||stored.sha256!==input.loserSha256)throw mismatch();
 }catch(error){
  if(error instanceof ConflictLedgerErrorV1)throw error;
  throw signal?.aborted===true?new ConflictLedgerErrorV1("cancelled"):new ConflictLedgerErrorV1("store",{reason:String((error as Error).message)});
 }finally{if(temporary!==undefined)await rm(temporary,{force:true});}
}

async function publishLedger(home:ConflictHomeV1,records:readonly LocalConflictV1[],ackedMs:number):Promise<void>{
 try{await replaceOriginFileV1(home.storeRoot,home.originId,"conflicts.json",ledgerTextV1(home.originId,records.map(publicConflictV1),ackedMs));}
 catch(error){throw new ConflictLedgerErrorV1("store",{reason:String((error as Error).message)});}
}

/** ✍️ Records one lost edit and returns only when all of it is done, exactly like `record_conflict` of the Rust replica: the losing bytes are a verified blob in the store, the record (retrievable) is in the local ledger (temporary file, fsync, rename, directory sync) and the ledger is published atomically. The same loss again is a `duplicate`. A throw means the caller must replace nothing; the record may already be in the local ledger and the same call again completes it. `full` (the hard limit of unacknowledged records) also publishes the ledger with its `pressure`, so the refusal is visible in the fleet. A torn or foreign local ledger is moved aside (`conflicts.json.torn-<ms>`, never deleted) and rebuilt from the published copy. */
export function recordConflictStoredV1(home:ConflictHomeV1,input:StoredConflictInputV1,signal?:AbortSignal):Promise<Readonly<{duplicate:boolean;unacknowledged:number;overSoftLimit:boolean;recovered:boolean}>>{
 return serialised(home,async()=>{
  const closed=input.path.length>0&&originPattern.test(input.loserOrigin)&&originPattern.test(input.winnerOrigin)&&originPattern.test(home.originId)&&shaPattern.test(input.loserSha256)&&hlcPattern.test(input.winnerHlc)&&(input.winnerSha256===null||shaPattern.test(input.winnerSha256))&&(input.baseSha256===undefined||input.baseSha256===null||shaPattern.test(input.baseSha256));
  if(!closed)throw new ConflictLedgerErrorV1("mismatch",{path:input.path,sha:input.loserSha256.slice(0,12)});
  signal?.throwIfAborted();
  const {records,recovered}=await loadStrict(home),ackedMs=await readAckMs(home);
  const record:LocalConflictV1={path:input.path,loserOrigin:input.loserOrigin,loserSha256:input.loserSha256,loserBytes:input.loserBytes,retrievable:true,winnerOrigin:input.winnerOrigin,winnerHlc:input.winnerHlc,winnerOperation:input.winnerOperation,winnerSha256:input.winnerSha256,...input.baseSha256===undefined?{}:{baseSha256:input.baseSha256},atMs:home.now(),reason:input.reason,kept:null};
  const appended=appendConflictV1(records,record,ackedMs);
  if(appended.kind==="full"){
   await publishLedger(home,records,ackedMs).catch(()=>undefined);
   throw new ConflictLedgerErrorV1("full",{origin:home.originId,count:appended.unacknowledged,limit:conflictHardLimitV1});
  }
  await storeLosing(home,input,signal);
  const next=appended.kind==="added"?appended.records:records;
  if(appended.kind==="added"||recovered)await replaceLocal(localPath(home),JSON.stringify({version:1,originId:home.originId,conflicts:next}));
  await publishLedger(home,next,ackedMs);
  const unacknowledged=next.filter(item=>item.atMs>ackedMs).length;
  return {duplicate:appended.kind==="duplicate",unacknowledged,overSoftLimit:unacknowledged>conflictLimitV1,recovered};
 });
}

/** 🌡️ The origins whose published ledger says its unacknowledged records pass the soft limit (the fleet finding and the notice of `repo replica conflicts` read this; `full` means new losses are refused there). */
export async function conflictPressureV1(storeRoot:string):Promise<readonly Readonly<{originId:string;pressure:ConflictPressureV1}>[]>{
 const found:{originId:string;pressure:ConflictPressureV1}[]=[];
 for(const originId of await listOriginsV1(storeRoot)){
  const text=await readThroughReplacementV1(()=>readFile(join(storePathsV1(storeRoot).origins,originId,"conflicts.json"),"utf8")).catch(()=>undefined);
  if(text===undefined)continue;
  try{const value=JSON.parse(text) as unknown;if(isConflictLedgerV1(value)&&value.originId===originId&&value.pressure!==undefined)found.push({originId,pressure:value.pressure});}catch{}
 }
 return found;
}
