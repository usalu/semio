/** 🍽️ The serve verdict a fleet worker publishes for itself in the store (`Serving` of the readiness schema): written at every refresh of its placement properties, read by `repo fleet status` and `repo fleet why-not-ready` only while it is fresh.
 * @see ../🧬️schema/🔣️.json `ServingPolicy` `Serving`
 * @see ./🐍️.py
 * @see ../📐️observation/🦀️.rs `serving_of`
 * @see ../../../🚀️offload/🔬️checkout-test/🍽️serves/🟦️.ts */
import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {storeGateV1,type StoreGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const READY_SERVING_POLICY_V1=schema.definitions.ServingPolicy.const;
const policy=READY_SERVING_POLICY_V1,reasons:readonly string[]=schema.definitions.ServingReason.enum;

export type ReadyServingReasonV1="sealed"|"previous"|"not-ready"|"promoting"|"promotion-failed"|"recovery";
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
