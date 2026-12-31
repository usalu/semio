/** 🍽️ The serve verdict a fleet worker publishes for itself in the store (`Serving` of the readiness schema): written at every refresh of its placement properties, read by `repo fleet status` and `repo fleet why-not-ready` only while it is fresh.
 * @see ../🧬️schema/🔣️.json `ServingPolicy` `Serving`
 * @see ./🐍️.py
 * @see ../📐️observation/🦀️.rs `serving_of`
 * @see ./🧪️failure-vectors.json
 * @see ../../../🚀️offload/🔬️checkout-test/🍽️serves/🟦️.ts */
import {mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {storeGateV1,type StoreGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import loadSchema from "../../../🌡️load/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const READY_SERVING_POLICY_V1=schema.definitions.ServingPolicy.const;
const policy=READY_SERVING_POLICY_V1,reasons:readonly string[]=schema.definitions.ServingReason.enum;

export type ReadyServingReasonV1="sealed"|"previous"|"not-ready"|"promoting"|"waiting-memory"|"promotion-failed"|"recovery";
/** ⚖️ The verdict of a worker as a whole (`Serving.verdict` of the schema). */
export type ReadyServingVerdictV1=Readonly<{serves:boolean;reason:ReadyServingReasonV1;detail:string;en:string;de:string}>;
/** 📄️ The record `v1/origins/<origin>/serving.json` (`Serving` of the schema). */
export type ReadyServingRecordV1=Readonly<{version:1;origin:string;updatedMs:number;verdict:ReadyServingVerdictV1}>;

const keysAre=(value:object,keys:readonly string[]):boolean=>{const own=Object.keys(value);return own.length===keys.length&&keys.every(key=>Object.hasOwn(value,key));};
const object=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
const text=(value:unknown,minimum:number):value is string=>typeof value==="string"&&value.length>=minimum;

/** 🧾️ The record of `verdict` for `origin` at `nowMs`. Pure. */
export function readyServingRecordV1(origin:string,nowMs:number,verdict:ReadyServingVerdictV1):ReadyServingRecordV1{
 return Object.freeze({version:1,origin,updatedMs:nowMs,verdict:Object.freeze({serves:verdict.serves,reason:verdict.reason,detail:verdict.detail,en:verdict.en,de:verdict.de})});
}

/** 🔎️ The verdict of a stored record when it is a valid `Serving` of `origin` written no later than `nowMs` and younger than `freshMilliseconds`; `null` otherwise. Pure.
 * @see ./🧪️vectors.json */
export function readyServingOfV1(record:unknown,origin:string,nowMs:number):ReadyServingVerdictV1|null{
 if(!object(record)||!keysAre(record,["version","origin","updatedMs","verdict"])||record.version!==1||record.origin!==origin)return null;
 const updated=record.updatedMs,verdict=record.verdict;
 if(typeof updated!=="number"||!Number.isSafeInteger(updated)||updated<1||updated>nowMs||nowMs-updated>=policy.freshMilliseconds)return null;
 if(!object(verdict)||!keysAre(verdict,["serves","reason","detail","en","de"])||typeof verdict.serves!=="boolean"||typeof verdict.reason!=="string"||!reasons.includes(verdict.reason)||!text(verdict.detail,0)||!text(verdict.en,1)||!text(verdict.de,1))return null;
 return Object.freeze({serves:verdict.serves,reason:verdict.reason as ReadyServingReasonV1,detail:verdict.detail,en:verdict.en,de:verdict.de});
}

/** 🔭️ Whether one of `origins` published, freshly, that it serves a proven implementation; `false` when the store does not answer. A coordinator does not count: it publishes what its own tools are and takes no work of others. Never throws. */
export async function readyServingSealedV1(input:Readonly<{store:string|undefined;origins:readonly string[];nowMs:number;gate?:StoreGateV1}>):Promise<boolean>{
 const store=input.store;
 if(store===undefined||store===""||(await(input.gate??storeGateV1).settle(store))!=="ok")return false;
 const records=await Promise.all(input.origins.filter(origin=>!origin.endsWith(loadSchema.definitions.Policy.const.coordinatorOriginSuffix)).map(async origin=>{try{return readyServingOfV1(JSON.parse(await readFile(join(store,"v1","origins",origin,policy.name),"utf8")),origin,input.nowMs);}catch{return null;}}));
 return records.some(verdict=>verdict?.serves===true&&verdict.reason==="sealed");
}

/** 📤️ Writes the verdict of this worker atomically to `<store>/v1/origins/<origin>/serving.json` when the store answers (`🔌️store-gate`), and says whether it did; it never throws, so the property refresh that calls it never stops. */
export async function publishReadyServingV1(input:Readonly<{store:string|undefined;origin:string;verdict:ReadyServingVerdictV1;nowMs?:number;gate?:StoreGateV1}>):Promise<boolean>{
 const store=input.store;
 if(store===undefined||store===""||(await(input.gate??storeGateV1).settle(store))!=="ok")return false;
 const directory=join(store,"v1","origins",input.origin),file=join(directory,policy.name),stage=`${file}.${process.pid}.${Date.now()}.tmp`;
 const bytes=JSON.stringify(readyServingRecordV1(input.origin,input.nowMs??Date.now(),input.verdict));
 if(Buffer.byteLength(bytes)>policy.maximumBytes)return false;
 try{await mkdir(directory,{recursive:true});await writeFile(stage,bytes,{flag:"wx"});await rename(stage,file);return true;}
 catch{await rm(stage,{force:true}).catch(()=>undefined);return false;}
}

export const PROMOTION_FAILURE_POLICY_V1=schema.definitions.PromotionFailurePolicy.const;
const failurePolicy=PROMOTION_FAILURE_POLICY_V1;

/** 🧾️ The record `v1/origins/<origin>/promotion-failure.json` (`PromotionFailure` of the schema). */
export type PromotionFailureRecordV1=Readonly<{version:1;origin:string;updatedMs:number;code:number|null;lines:readonly string[]}>;
/** 🔚️ How one promotion ended, as far as the failure record needs it; the lines of `cause.tail` are already redacted. */
export type PromotionFailureEndV1=Readonly<{ready:boolean;cause?:Readonly<{code?:number|null;tail?:readonly string[]}>}>;

/** ✂️ The record of a failed promotion within its line and byte limits: the oldest lines go first. Pure.
 * @see ./🧪️failure-vectors.json */
export function promotionFailureRecordV1(origin:string,nowMs:number,code:number|null,lines:readonly string[]):PromotionFailureRecordV1{
 const kept=lines.slice(-failurePolicy.maximumLines),record=()=>({version:1 as const,origin,updatedMs:nowMs,code,lines:kept});
 while(kept.length>0&&Buffer.byteLength(JSON.stringify(record()))>failurePolicy.maximumBytes)kept.shift();
 return Object.freeze(record());
}

/** 📮️ The listener of the implementation port that keeps the failure record of this worker: a failed run with output lines writes it atomically, a success removes it, anything else leaves it. Writes happen one after another, apart from the serve verdict; it says whether the store holds what the end asks for and never throws. */
export function createPromotionFailurePublisherV1(input:Readonly<{store:()=>string|undefined;origin:string;now?:()=>number;gate?:StoreGateV1}>):(end:PromotionFailureEndV1)=>Promise<boolean>{
 let turn:Promise<boolean>=Promise.resolve(true);
 const apply=async(end:PromotionFailureEndV1):Promise<boolean>=>{
  const lines=end.cause?.tail;
  if(!end.ready&&lines===undefined)return false;
  const store=input.store();
  if(store===undefined||store===""||(await(input.gate??storeGateV1).settle(store))!=="ok")return false;
  const directory=join(store,"v1","origins",input.origin),file=join(directory,failurePolicy.name),stage=`${file}.${process.pid}.${Date.now()}.tmp`;
  if(end.ready){await rm(file,{force:true});return true;}
  try{await mkdir(directory,{recursive:true});await writeFile(stage,JSON.stringify(promotionFailureRecordV1(input.origin,(input.now??Date.now)(),end.cause?.code??null,lines!)),{flag:"wx"});await rename(stage,file);return true;}
  catch(error){await rm(stage,{force:true});throw error;}
 };
 return end=>turn=turn.then(()=>apply(end)).catch(()=>false);
}
