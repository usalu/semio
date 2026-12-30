import type {RemoteExecutionAdmissionV1} from "../../🌡️load/🟦️.ts";
import type {RemoteExecutionWorkerWhyV1} from "../../🌡️load/🔎️why/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 🚧️ Since when and until when this machine holds itself back from the cache of its worker. */
export type RemoteExecutionCacheHoldV1=Readonly<{sinceMs:number;untilMs:number}>;

/** 🗣️ Why a worker that is held back from its cache takes no jobs, in English and German with both moments in UTC.
 * @see ./🧪️tests/🐍️.py */
export function remoteExecutionCacheHoldWhyV1(hold:RemoteExecutionCacheHoldV1):RemoteExecutionWorkerWhyV1{
 const moment=(milliseconds:number):string=>new Date(milliseconds).toISOString().replace(/\.\d{3}Z$/u,"Z"),fill=(text:string):string=>text.replace("{since}",moment(hold.sinceMs)).replace("{until}",moment(hold.untilMs));
 return Object.freeze({code:"no-headroom",en:fill(texts.en),de:fill(texts.de)});
}

/** 🚫️ The admission of a worker that is held back from its cache: `not-ready`, with the sentence of {@link remoteExecutionCacheHoldWhyV1}. */
export function remoteExecutionCacheHoldRefusalV1(hold:RemoteExecutionCacheHoldV1):Extract<RemoteExecutionAdmissionV1,{admit:false}>{
 const why=remoteExecutionCacheHoldWhyV1(hold);
 return Object.freeze({admit:false,reason:"not-ready",why:`${why.en} / ${why.de}`});
}
