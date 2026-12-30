/** 📅️ What a fleet worker publishes beside its serve verdict: the promotion its command entry runs and since when it is behind (`Promoted` of the schema), read by `repo fleet status` while it is fresh.
 * @see ./🧬️schema/🔣️.json `PromotedPolicy` `Promoted`
 * @see ../../🧬️schema/🔣️.json `ServingPolicy`
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {storeGateV1,type StoreGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import readiness from "../../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const READY_PROMOTED_POLICY_V1=schema.definitions.PromotedPolicy.const;
const policy=READY_PROMOTED_POLICY_V1,fresh=readiness.definitions.ServingPolicy.const.freshMilliseconds,latest=schema.definitions.Promoted.properties.promotedAtMs.maximum;

/** 📄️ The record `v1/origins/<origin>/promoted.json` (`Promoted` of the schema). */
export type ReadyPromotedRecordV1=Readonly<{version:1;origin:string;updatedMs:number;promotedAtMs:number;digest:string;behindSinceMs:number|null}>;
/** 🔏️ The promotion a command entry runs. */
export type ReadyPromotionV1=Readonly<{digest:string;promotedAtMs:number}>;

const whole=(value:unknown,maximum:number=Number.MAX_SAFE_INTEGER):value is number=>Number.isSafeInteger(value)&&(value as number)>=1&&(value as number)<=maximum;

/** 🧾️ The record of `promotion` for `origin` at `nowMs`; `behindSinceMs` is `null` while the newest version runs. Pure. */
export function readyPromotedRecordV1(origin:string,nowMs:number,promotion:ReadyPromotionV1,behindSinceMs:number|null):ReadyPromotedRecordV1{
 return Object.freeze({version:1,origin,updatedMs:nowMs,promotedAtMs:promotion.promotedAtMs,digest:promotion.digest,behindSinceMs});
}

/** 🔎️ A stored record when it is a valid `Promoted` of `origin` younger than the serving freshness; a clock ahead still counts. `null` otherwise. Pure.
 * @see ./🧪️vectors.json */
export function readyPromotedOfV1(record:unknown,origin:string,nowMs:number):ReadyPromotedRecordV1|null{
 if(typeof record!=="object"||record===null||Array.isArray(record))return null;
 const value=record as Record<string,unknown>,keys=schema.definitions.Promoted.required;
 if(Object.keys(value).length!==keys.length||!keys.every(key=>Object.hasOwn(value,key))||value.version!==1||value.origin!==origin)return null;
 if(!whole(value.updatedMs)||nowMs-value.updatedMs>=fresh||!whole(value.promotedAtMs,latest)||typeof value.digest!=="string"||!/^[0-9a-f]{64}$/u.test(value.digest)||!(value.behindSinceMs===null||whole(value.behindSinceMs,latest)))return null;
 return Object.freeze(value as ReadyPromotedRecordV1);
}

/** 📤️ Writes the record atomically to `<store>/v1/origins/<origin>/promoted.json` when the store answers and a promotion is known, and says whether it did; it never throws. */
export async function publishReadyPromotedV1(input:Readonly<{store:string|undefined;origin:string;promotion:ReadyPromotionV1|undefined;behindSinceMs:number|null;nowMs?:number;gate?:StoreGateV1}>):Promise<boolean>{
 const store=input.store;
 if(store===undefined||store===""||input.promotion===undefined||(await(input.gate??storeGateV1).settle(store))!=="ok")return false;
 const directory=join(store,"v1","origins",input.origin),file=join(directory,policy.name),stage=`${file}.${process.pid}.${Date.now()}.tmp`;
 const bytes=JSON.stringify(readyPromotedRecordV1(input.origin,input.nowMs??Date.now(),input.promotion,input.behindSinceMs));
 if(Buffer.byteLength(bytes)>policy.maximumBytes)return false;
 try{await mkdir(directory,{recursive:true});await writeFile(stage,bytes,{flag:"wx"});await rename(stage,file);return true;}
 catch{await rm(stage,{force:true}).catch(()=>undefined);return false;}
}
