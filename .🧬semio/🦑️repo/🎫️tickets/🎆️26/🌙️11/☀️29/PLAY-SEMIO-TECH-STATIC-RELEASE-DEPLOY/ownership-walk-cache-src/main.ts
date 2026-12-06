import {closeSync,fsyncSync,lstatSync,mkdirSync,openSync,readFileSync,renameSync,rmSync,writeSync} from "node:fs";
import {randomBytes} from "node:crypto";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {generationCanonicalJsonV1 as canonical,generationSha256V1 as sha256} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.$defs.Protocol.const,validator=compileJsonSchemaSubset(schema.$defs.Record,schema);

/** 🗝️ The authored protocol of the verified walk record.
 * @see ./🧬️schema/🔣️.json */
export const VERIFIED_WALK_PROTOCOL_V1=protocol;
/** 🗣️ The report lines in both languages. */
export const VERIFIED_WALK_TEXTS_V1=schema.$defs.Texts.const;

/** 🔑️ Everything one completed walk read that the lane digest does not pin. */
export type VerifiedWalkKeyV1=Readonly<{laneDigest:string;laneGeneration:string;laneRoot:string;scope:string;verifier:Readonly<{protocol:string;walkStamp:string;runtimeSha256:string}>;dependencyGeneration:string;boundGeneration:string;producerSha256:string}>;
/** 🧾️ One scope of the walk: its generation and the fingerprint of its ready receipt. */
export type VerifiedWalkReceiptV1=Readonly<{scope:string;generation:string;fingerprint:string}>;
/** 🪝️ The lane links of one scope as the walk observed them: the source and target of each link and the digest of the observation. */
export type VerifiedWalkBindingV1=Readonly<{scope:string;pairs:readonly Readonly<{source:string;target:string}>[];observationSha256:string}>;
/** 📊️ The result of one confirmed walk: its digest, scopes, receipts and counts. */
export type VerifiedWalkResultV1=Readonly<{sha256:string;required:readonly string[];receipts:readonly VerifiedWalkReceiptV1[];bindings:readonly VerifiedWalkBindingV1[];counts:Readonly<{scopes:number;receipts:number;paths:number;texts:number}>}>;
/** 📼️ The sealed record. */
export type VerifiedWalkRecordV1=Readonly<{version:1;purpose:"verified-dependency-walk";key:VerifiedWalkKeyV1;result:VerifiedWalkResultV1;sha256:string}>;
/** 🧭️ Why a record was not reused, or how a report line is named. */
export type VerifiedWalkReasonV1=keyof typeof schema.$defs.Texts.const.en;
/** ⚖️ The verdict of one reuse check. */
export type VerifiedWalkVerdictV1=Readonly<{status:"hit";record:VerifiedWalkRecordV1}>|Readonly<{status:"miss";reason:VerifiedWalkReasonV1;detail?:string}>;
/** 🌐️ What the live process observes: the key without the producer digest, the producer digest of a scope set, the ready fingerprint of one scope and the observation digest of the lane links of one scope. */
export type VerifiedWalkLiveV1=Readonly<{key:Omit<VerifiedWalkKeyV1,"producerSha256">;producer:(required:readonly string[])=>string;ready:(row:VerifiedWalkReceiptV1)=>Promise<string|undefined>;bindings:(row:VerifiedWalkBindingV1)=>string|undefined}>;
/** 🗺️ The paths the lane digest pins: the captured root folders and the folder names it never copies. */
export type VerifiedWalkCoverageV1=Readonly<{roots:readonly string[];excluded:readonly string[]}>;

const miss=(reason:VerifiedWalkReasonV1,detail?:string):VerifiedWalkVerdictV1=>Object.freeze({status:"miss",reason,...detail===undefined?{}:{detail}});

/** 🔏️ Seals a record body with the digest of its canonical JSON. */
export const verifiedWalkSealV1=(body:Omit<VerifiedWalkRecordV1,"sha256">):VerifiedWalkRecordV1=>Object.freeze({...body,sha256:sha256(canonical(body))});

/** 🔬️ Parses a record: bounded, closed by the schema and sealed; anything else throws. */
export function verifiedWalkParseV1(bytes:Uint8Array):VerifiedWalkRecordV1{
 if(bytes.length>protocol.maximumBytes)throw Error("Bounded verified walk record required");
 const value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes))as VerifiedWalkRecordV1&Record<string,unknown>,errors=validator.validate(value);
 if(errors.length)throw Error("Closed verified walk record required",{cause:errors.slice(0,4)});
 const {sha256:seal,...body}=value;
 if(sha256(canonical(body))!==seal)throw Error("Sealed verified walk record required");
 if(!value.result.required.every(scope=>value.result.receipts.some(row=>row.scope===scope)&&value.result.bindings.some(row=>row.scope===scope))||!value.result.required.includes(value.key.scope))throw Error("Complete verified walk receipts required");
 return Object.freeze(value);
}

/** 📂️ The file of one lane folder: one record per lane, replaced atomically. */
export const verifiedWalkFileV1=(directory:string,laneRoot:string):string=>join(directory,sha256(laneRoot).slice(0,protocol.nameCharacters)+protocol.suffix);

/** 📥️ Reads the record file of a lane: nothing when absent, empty bytes (so the parse refuses them) when it is not a bounded regular file. */
export function verifiedWalkReadV1(file:string):Uint8Array|undefined{
 const facts=lstatSync(file,{throwIfNoEntry:false});
 if(facts===undefined)return undefined;
 return facts.isFile()&&facts.size<=protocol.maximumBytes?readFileSync(file):new Uint8Array();
}

/** 🧮️ Judges the stored bytes against the live key: absent, corrupt, or the first key field that differs (in the declared order). The producer, ready receipts and lane links are judged by `verifiedWalkReuseV1`. */
export function verifiedWalkJudgeV1(bytes:Uint8Array|undefined,key:VerifiedWalkLiveV1["key"]):VerifiedWalkVerdictV1{
 if(bytes===undefined)return miss("absent");
 let record:VerifiedWalkRecordV1;
 try{record=verifiedWalkParseV1(bytes);}catch{return miss("corrupt");}
 for(const field of protocol.keyOrder as readonly (keyof VerifiedWalkLiveV1["key"])[])if(canonical(record.key[field])!==canonical(key[field]))return miss(field);
 return Object.freeze({status:"hit",record});
}

/** 🔁️ Decides reuse without a walk: the stored bytes, then the producer digest of the recorded scopes, the ready fingerprint of each recorded scope and one bounded observation (lstat and realpath, no directory listing) of each recorded lane link.
 * @see ./🧪️tests/🔣️.json */
export async function verifiedWalkReuseV1(read:()=>Uint8Array|undefined,live:VerifiedWalkLiveV1):Promise<VerifiedWalkVerdictV1>{
 const verdict=verifiedWalkJudgeV1(read(),live.key);
 if(verdict.status!=="hit")return verdict;
 const {record}=verdict;
 if(live.producer(record.result.required)!==record.key.producerSha256)return miss("producer");
 for(const row of record.result.receipts)if(await live.ready(row)!==row.fingerprint)return miss("ready",row.scope);
 for(const row of record.result.bindings)if(live.bindings(row)!==row.observationSha256)return miss("bindings",row.scope);
 return verdict;
}

/** 🛡️ Counts the observed rows (path, is a directory) the lane digest does not pin: a path that leaves the root, a path below a folder the capture never copies, and a root folder the capture does not take. Root files and the root itself are pinned. Cancellable through `step`.
 * @see ../../../../../../🏗️build/📸️snapshot/🔣️.json */
export async function verifiedWalkUncoveredV1(rows:Iterable<readonly [string,boolean]>,coverage:VerifiedWalkCoverageV1,step:(seen:number)=>Promise<void>):Promise<number>{
 const roots=new Set(coverage.roots),excluded=new Set(coverage.excluded.map(name=>name.toLowerCase()));let count=0,seen=0;
 for(const [path,directory] of rows){
  if(++seen%protocol.checkEvery===0)await step(seen);
  const parts=path.split(/[\\/]+/u).filter(part=>part!==""&&part!==".");
  if(parts.includes("..")||parts.some(part=>excluded.has(part.toLowerCase()))||parts.length>0&&!roots.has(parts[0]!)&&(parts.length>1||directory))count++;
 }
 return count;
}

/** 🧱️ Builds the record of one confirmed walk, or the number of paths that keep it from being recorded (`null`: the walk did not retain what it read). */
export async function verifiedWalkRecordOfV1(key:VerifiedWalkKeyV1,walk:Readonly<{sha256:string;receipts:readonly VerifiedWalkReceiptV1[];observed?:()=>Readonly<{paths:readonly Readonly<{path:string;list?:unknown}>[];texts:readonly Readonly<{path:string}>[]}>}>,bindings:readonly VerifiedWalkBindingV1[],coverage:VerifiedWalkCoverageV1,step:(seen:number)=>Promise<void>):Promise<Readonly<{record:VerifiedWalkRecordV1}>|Readonly<{uncovered:number|null}>>{
 const observed=walk.observed?.();
 if(observed===undefined)return {uncovered:null};
 const uncovered=await verifiedWalkUncoveredV1([...observed.paths.map(row=>[row.path,row.list!==undefined]as const),...observed.texts.map(row=>[row.path,false]as const)],coverage,step);
 if(uncovered>0)return {uncovered};
 const required=walk.receipts.map(row=>row.scope);
 return {record:verifiedWalkSealV1({version:1,purpose:"verified-dependency-walk",key,result:{sha256:walk.sha256,required,receipts:walk.receipts,bindings,counts:{scopes:required.length,receipts:walk.receipts.length,paths:observed.paths.length,texts:observed.texts.length}}})};
}

/** 💾️ Writes the record atomically: a unique temporary file in the same folder, flushed, then renamed over the old record, so a reader sees the old or the new record and never a torn one. */
export function verifiedWalkWriteV1(file:string,record:VerifiedWalkRecordV1):void{
 mkdirSync(dirname(file),{recursive:true});
 const temporary=file+"."+process.pid+"."+randomBytes(4).toString("hex")+".tmp",bytes=Buffer.from(canonical(record)+"\n");
 let descriptor=-1;
 try{
  descriptor=openSync(temporary,"wx");
  for(let offset=0;offset<bytes.length;)offset+=writeSync(descriptor,bytes,offset);
  fsyncSync(descriptor);closeSync(descriptor);descriptor=-1;
  renameSync(temporary,file);
 }catch(error){
  if(descriptor>=0)closeSync(descriptor);
  rmSync(temporary,{force:true});throw error;
 }
}

/** 💬️ The report line of a reason in the language of the user. */
export const verifiedWalkLineV1=(reason:VerifiedWalkReasonV1,language:"en"|"de",value:string=""):string=>VERIFIED_WALK_TEXTS_V1[language][reason].replace("{value}",value);
